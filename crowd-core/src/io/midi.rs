//! MIDI: una nota dispara GO, otra STOP, y cada cue puede tener su propia nota.

use crate::core::{InputStatus, Shared};
use serde_json::Value;
use std::time::Duration;

/// Nota encendida (velocidad > 0) en el canal pedido (0 = cualquiera). Canal 1..16.
pub fn note_on(msg: &[u8], channel: u8) -> Option<u8> {
    if msg.len() < 3 || msg[0] & 0xF0 != 0x90 || msg[2] == 0 {
        return None;
    }
    let ch = (msg[0] & 0x0F) + 1;
    (channel == 0 || ch == channel).then_some(msg[1])
}

#[cfg(feature = "hardware")]
pub fn ports() -> Vec<Value> {
    let Ok(m) = midir::MidiInput::new("Pixel Crowd") else { return vec![] };
    m.ports().iter().filter_map(|p| m.port_name(p).ok()).map(Value::String).collect()
}

#[cfg(not(feature = "hardware"))]
pub fn ports() -> Vec<Value> {
    vec![]
}

pub fn start(core: Shared) {
    std::thread::Builder::new().name("midi".into()).spawn(move || run(core)).ok();
}

#[cfg(not(feature = "hardware"))]
fn run(core: Shared) {
    loop {
        let on = core.show.lock().unwrap().io.midi.enabled;
        core.io.lock().unwrap().midi = InputStatus { error: if on { "MIDI no está incluido en esta compilación".into() } else { String::new() }, ..Default::default() };
        std::thread::sleep(Duration::from_secs(1));
    }
}

#[cfg(feature = "hardware")]
fn run(core: Shared) {
    loop {
        let cfg = core.show.lock().unwrap().io.midi.clone();
        if !cfg.enabled {
            core.io.lock().unwrap().midi = InputStatus::default();
            std::thread::sleep(Duration::from_millis(400));
            continue;
        }
        let input = match midir::MidiInput::new("Pixel Crowd") {
            Ok(i) => i,
            Err(e) => {
                core.io.lock().unwrap().midi.error = e.to_string();
                std::thread::sleep(Duration::from_secs(2));
                continue;
            }
        };
        let ports = input.ports();
        let port = ports.iter().find(|p| cfg.port.is_empty() || input.port_name(p).map(|n| n == cfg.port).unwrap_or(false)).cloned();
        let Some(port) = port else {
            core.io.lock().unwrap().midi = InputStatus {
                error: if ports.is_empty() { "No hay dispositivos MIDI conectados".into() } else { format!("No se encontró «{}»", cfg.port) },
                ..Default::default()
            };
            std::thread::sleep(Duration::from_secs(2));
            continue;
        };
        let name = input.port_name(&port).unwrap_or_default();
        let c2 = core.clone();
        let channel = cfg.channel;
        let rt = tokio::runtime::Handle::try_current().ok();
        let conn = input.connect(
            &port,
            "pcc-entrada",
            move |_, msg, _| {
                let _g = rt.as_ref().map(|r| r.enter());
                if let Some(n) = note_on(msg, channel) {
                    let t = c2.now();
                    {
                        let mut io = c2.io.lock().unwrap();
                        io.midi.packets += 1;
                        io.midi.last_ms = t;
                    }
                    c2.midi_note(n);
                }
            },
            (),
        );
        match conn {
            Ok(conn) => {
                {
                    let mut io = core.io.lock().unwrap();
                    io.midi.running = true;
                    io.midi.error.clear();
                    io.midi.detail = name;
                }
                loop {
                    std::thread::sleep(Duration::from_millis(300));
                    let now = core.show.lock().unwrap().io.midi.clone();
                    if now.enabled != cfg.enabled || now.port != cfg.port || now.channel != cfg.channel {
                        break;
                    }
                }
                conn.close();
            }
            Err(e) => {
                core.io.lock().unwrap().midi.error = e.to_string();
                std::thread::sleep(Duration::from_secs(2));
            }
        }
        core.io.lock().unwrap().midi.running = false;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn notas() {
        assert_eq!(super::note_on(&[0x90, 60, 100], 1), Some(60));
        assert_eq!(super::note_on(&[0x91, 60, 100], 1), None);
        assert_eq!(super::note_on(&[0x91, 60, 100], 0), Some(60));
        assert_eq!(super::note_on(&[0x90, 60, 0], 1), None);
        assert_eq!(super::note_on(&[0x80, 60, 10], 1), None);
    }
}
