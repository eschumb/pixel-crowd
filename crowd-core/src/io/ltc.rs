//! Timecode LTC por una entrada de audio: dispara los cues que tengan esa hora.

use crate::core::{InputStatus, Shared};
use serde_json::Value;
use std::collections::VecDeque;
use std::time::Duration;

/// Palabra de sincronía (bits 64..79 en el orden en que llegan).
const SYNC: [u8; 16] = [0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1];

/// Decodificador de LTC (biphase mark) que se adapta a la velocidad de la señal.
pub struct Decoder {
    sign: bool,
    count: f64,
    bit_len: f64,
    half_pending: bool,
    bits: VecDeque<u8>,
    level: f32,
}

impl Decoder {
    pub fn new(sample_rate: u32, fps: u32) -> Self {
        Decoder {
            sign: false,
            count: 0.0,
            bit_len: sample_rate as f64 / (fps.max(1) as f64 * 80.0),
            half_pending: false,
            bits: VecDeque::with_capacity(96),
            level: 0.0,
        }
    }

    fn push_bit(&mut self, b: u8) -> Option<String> {
        self.bits.push_back(b);
        if self.bits.len() > 80 {
            self.bits.pop_front();
        }
        if self.bits.len() == 80 && self.bits.iter().skip(64).copied().eq(SYNC) {
            let f = |start: usize, n: usize| -> u32 { (0..n).map(|i| u32::from(self.bits[start + i]) << i).sum() };
            let frames = f(0, 4) + 10 * f(8, 2);
            let secs = f(16, 4) + 10 * f(24, 3);
            let mins = f(32, 4) + 10 * f(40, 3);
            let hours = f(48, 4) + 10 * f(56, 2);
            if frames < 60 && secs < 60 && mins < 60 && hours < 24 {
                return Some(format!("{hours:02}:{mins:02}:{secs:02}:{frames:02}"));
            }
        }
        None
    }

    /// Procesa muestras; devuelve el último timecode completo que encontró.
    pub fn feed(&mut self, samples: &[f32]) -> Option<String> {
        let mut out = None;
        for &s in samples {
            self.level = self.level * 0.999 + s.abs() * 0.001;
            let th = (self.level * 0.3).max(0.002);
            let pos = if self.sign { s > -th } else { s > th };
            self.count += 1.0;
            if pos != self.sign {
                self.sign = pos;
                let d = self.count;
                self.count = 0.0;
                if d < self.bit_len * 0.25 || d > self.bit_len * 2.0 {
                    // ruido o señal que se cortó
                    self.half_pending = false;
                    if d > self.bit_len * 2.0 {
                        self.bit_len = self.bit_len * 0.9 + d.min(self.bit_len * 3.0) * 0.1 / 2.0;
                    }
                    continue;
                }
                if d > self.bit_len * 0.75 {
                    self.bit_len = self.bit_len * 0.95 + d * 0.05;
                    self.half_pending = false;
                    if let Some(tc) = self.push_bit(0) {
                        out = Some(tc);
                    }
                } else {
                    self.bit_len = self.bit_len * 0.95 + d * 2.0 * 0.05;
                    if self.half_pending {
                        self.half_pending = false;
                        if let Some(tc) = self.push_bit(1) {
                            out = Some(tc);
                        }
                    } else {
                        self.half_pending = true;
                    }
                }
            }
        }
        out
    }
}

#[cfg(feature = "hardware")]
pub fn devices() -> Vec<Value> {
    use cpal::traits::{DeviceTrait, HostTrait};
    cpal::default_host().input_devices().map(|d| d.filter_map(|x| x.name().ok()).map(Value::String).collect()).unwrap_or_default()
}

#[cfg(not(feature = "hardware"))]
pub fn devices() -> Vec<Value> {
    vec![]
}

pub fn start(core: Shared) {
    std::thread::Builder::new().name("ltc".into()).spawn(move || run(core)).ok();
}

#[cfg(not(feature = "hardware"))]
fn run(core: Shared) {
    loop {
        let on = core.show.lock().unwrap().io.ltc.enabled;
        core.io.lock().unwrap().ltc = InputStatus { error: if on { "LTC no está incluido en esta compilación".into() } else { String::new() }, ..Default::default() };
        std::thread::sleep(Duration::from_secs(1));
    }
}

#[cfg(feature = "hardware")]
fn run(core: Shared) {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::sync::{Arc, Mutex};
    loop {
        let cfg = core.show.lock().unwrap().io.ltc.clone();
        if !cfg.enabled {
            core.io.lock().unwrap().ltc = InputStatus::default();
            std::thread::sleep(Duration::from_millis(400));
            continue;
        }
        let host = cpal::default_host();
        let dev = if cfg.device.is_empty() {
            host.default_input_device()
        } else {
            host.input_devices().ok().and_then(|mut d| d.find(|x| x.name().map(|n| n == cfg.device).unwrap_or(false)))
        };
        let Some(dev) = dev else {
            core.io.lock().unwrap().ltc = InputStatus { error: "No se encontró la entrada de audio".into(), ..Default::default() };
            std::thread::sleep(Duration::from_secs(2));
            continue;
        };
        let Ok(conf) = dev.default_input_config() else {
            core.io.lock().unwrap().ltc.error = "La entrada de audio no responde".into();
            std::thread::sleep(Duration::from_secs(2));
            continue;
        };
        let rate = conf.sample_rate().0;
        let chans = conf.channels() as usize;
        let dec = Arc::new(Mutex::new(Decoder::new(rate, cfg.fps)));
        let rt = tokio::runtime::Handle::try_current().ok();
        let c2 = core.clone();
        let mut mono = Vec::<f32>::new();
        let mut handle = move |data: &[f32]| {
            mono.clear();
            mono.extend(data.chunks(chans.max(1)).map(|c| c[0]));
            let tc = dec.lock().unwrap().feed(&mono);
            if let Some(tc) = tc {
                let _g = rt.as_ref().map(|r| r.enter());
                let t = c2.now();
                {
                    let mut io = c2.io.lock().unwrap();
                    io.ltc.packets += 1;
                    io.ltc.last_ms = t;
                }
                c2.timecode(&tc);
            }
        };
        let err = |e: cpal::StreamError| eprintln!("LTC: {e}");
        let stream = match conf.sample_format() {
            cpal::SampleFormat::F32 => dev.build_input_stream(&conf.config(), move |d: &[f32], _| handle(d), err, None),
            cpal::SampleFormat::I16 => {
                let mut buf = Vec::new();
                dev.build_input_stream(
                    &conf.config(),
                    move |d: &[i16], _| {
                        buf.clear();
                        buf.extend(d.iter().map(|s| *s as f32 / 32768.0));
                        handle(&buf)
                    },
                    err,
                    None,
                )
            }
            cpal::SampleFormat::I32 => {
                let mut buf = Vec::new();
                dev.build_input_stream(
                    &conf.config(),
                    move |d: &[i32], _| {
                        buf.clear();
                        buf.extend(d.iter().map(|s| *s as f32 / 2147483648.0));
                        handle(&buf)
                    },
                    err,
                    None,
                )
            }
            f => {
                core.io.lock().unwrap().ltc.error = format!("Formato de audio no soportado: {f:?}");
                std::thread::sleep(Duration::from_secs(3));
                continue;
            }
        };
        match stream {
            Ok(s) => {
                let _ = s.play();
                {
                    let mut io = core.io.lock().unwrap();
                    io.ltc.running = true;
                    io.ltc.error.clear();
                    io.ltc.detail = format!("{} · {} fps", dev.name().unwrap_or_default(), cfg.fps);
                }
                loop {
                    std::thread::sleep(Duration::from_millis(300));
                    let now = core.show.lock().unwrap().io.ltc.clone();
                    if now.enabled != cfg.enabled || now.device != cfg.device || now.fps != cfg.fps {
                        break;
                    }
                }
                drop(s);
            }
            Err(e) => {
                core.io.lock().unwrap().ltc.error = format!("No se pudo abrir el audio: {e}");
                std::thread::sleep(Duration::from_secs(2));
            }
        }
        core.io.lock().unwrap().ltc.running = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Genera audio LTC de prueba (biphase mark) para unos frames seguidos.
    fn synth(start: (u32, u32, u32, u32), frames: u32, rate: u32, fps: u32) -> Vec<f32> {
        let (h, mut m, mut s, mut f) = start;
        let bit = rate as f64 / (fps as f64 * 80.0);
        let mut out = vec![];
        let mut level = 1.0f32;
        let mut pos = 0.0f64;
        for _ in 0..frames {
            let mut bits = [0u8; 80];
            let mut put = |start: usize, n: usize, v: u32| {
                for i in 0..n {
                    bits[start + i] = ((v >> i) & 1) as u8;
                }
            };
            put(0, 4, f % 10);
            put(8, 2, f / 10);
            put(16, 4, s % 10);
            put(24, 3, s / 10);
            put(32, 4, m % 10);
            put(40, 3, m / 10);
            put(48, 4, h % 10);
            put(56, 2, h / 10);
            bits[64..80].copy_from_slice(&SYNC);
            for b in bits {
                // transición al inicio de cada bit; a la mitad si es 1
                level = -level;
                let end = pos + bit;
                let mid = pos + bit / 2.0;
                while (out.len() as f64) < end {
                    if b == 1 && (out.len() as f64) >= mid && (out.len() as f64) < mid + 1.0 {
                        level = -level;
                    }
                    out.push(level * 0.5);
                }
                pos = end;
            }
            f += 1;
            if f == fps {
                f = 0;
                s += 1;
                if s == 60 {
                    s = 0;
                    m += 1;
                }
            }
        }
        out
    }

    #[test]
    fn decodifica_ltc_sintetico() {
        for (rate, fps) in [(48000, 30), (44100, 25), (48000, 24)] {
            let audio = synth((1, 2, 3, 4), 12, rate, fps);
            let mut d = Decoder::new(rate, fps);
            let mut seen = vec![];
            for chunk in audio.chunks(256) {
                if let Some(tc) = d.feed(chunk) {
                    seen.push(tc);
                }
            }
            assert!(seen.iter().any(|t| t == "01:02:03:08"), "{rate}/{fps}: {seen:?}");
        }
    }
}
