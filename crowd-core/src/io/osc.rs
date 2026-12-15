//! OSC: Control Cues, QLab, TouchOSC o TouchDesigner disparan el show.
//!
//! /crowd/go · /crowd/stop · /crowd/blackout [0|1] · /crowd/reset · /crowd/tap · /crowd/bpm <f>
//! /crowd/cue/<número>/go · /crowd/cue <número> · /crowd/vote/close · /crowd/game/stop

use crate::core::{InputStatus, Shared};
use std::net::UdpSocket;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    I(i64),
    F(f64),
    S(String),
    B(bool),
}

impl Arg {
    pub fn num(&self) -> Option<f64> {
        match self {
            Arg::I(i) => Some(*i as f64),
            Arg::F(f) => Some(*f),
            Arg::B(b) => Some(if *b { 1.0 } else { 0.0 }),
            Arg::S(s) => s.parse().ok(),
        }
    }
    pub fn text(&self) -> String {
        match self {
            Arg::S(s) => s.clone(),
            Arg::I(i) => i.to_string(),
            Arg::F(f) => {
                if f.fract() == 0.0 {
                    format!("{}", *f as i64)
                } else {
                    f.to_string()
                }
            }
            Arg::B(b) => b.to_string(),
        }
    }
}

fn read_str(b: &[u8], pos: &mut usize) -> Option<String> {
    let start = *pos;
    let end = start + b.get(start..)?.iter().position(|c| *c == 0)?;
    let s = String::from_utf8_lossy(&b[start..end]).to_string();
    *pos = (end + 4) & !3;
    Some(s)
}

/// Mensajes de un paquete OSC (desarma los bundles).
pub fn parse(b: &[u8], out: &mut Vec<(String, Vec<Arg>)>) {
    if b.starts_with(b"#bundle\0") {
        let mut p = 16;
        while p + 4 <= b.len() {
            let n = i32::from_be_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]]) as usize;
            p += 4;
            if p + n > b.len() {
                break;
            }
            parse(&b[p..p + n], out);
            p += n;
        }
        return;
    }
    let mut pos = 0;
    let Some(addr) = read_str(b, &mut pos) else { return };
    if !addr.starts_with('/') {
        return;
    }
    let tags = if pos < b.len() && b[pos] == b',' { read_str(b, &mut pos).unwrap_or_default() } else { String::new() };
    let mut args = vec![];
    for t in tags.chars().skip(1) {
        let take4 = |pos: &mut usize| -> Option<[u8; 4]> {
            let v: [u8; 4] = b.get(*pos..*pos + 4)?.try_into().ok()?;
            *pos += 4;
            Some(v)
        };
        let take8 = |pos: &mut usize| -> Option<[u8; 8]> {
            let v: [u8; 8] = b.get(*pos..*pos + 8)?.try_into().ok()?;
            *pos += 8;
            Some(v)
        };
        let a = match t {
            'i' => take4(&mut pos).map(|v| Arg::I(i32::from_be_bytes(v) as i64)),
            'f' => take4(&mut pos).map(|v| Arg::F(f32::from_be_bytes(v) as f64)),
            'h' => take8(&mut pos).map(|v| Arg::I(i64::from_be_bytes(v))),
            'd' => take8(&mut pos).map(|v| Arg::F(f64::from_be_bytes(v))),
            's' | 'S' => read_str(b, &mut pos).map(Arg::S),
            'T' => Some(Arg::B(true)),
            'F' => Some(Arg::B(false)),
            _ => None,
        };
        match a {
            Some(a) => args.push(a),
            None => break,
        }
    }
    out.push((addr, args));
}

/// Aplica un mensaje. Un botón que manda 0 al soltarse no dispara dos veces.
pub fn apply(core: &Shared, addr: &str, args: &[Arg]) -> bool {
    let pressed = args.first().and_then(Arg::num).map(|v| v != 0.0).unwrap_or(true);
    let a = addr.trim_end_matches('/').to_lowercase();
    let parts: Vec<&str> = a.split('/').filter(|p| !p.is_empty()).collect();
    let parts: Vec<&str> = if parts.first() == Some(&"crowd") { parts[1..].to_vec() } else { parts };
    match parts.as_slice() {
        ["go"] if pressed => core.go(),
        ["stop"] if pressed => core.stop(),
        ["reset"] if pressed => core.reset_live(),
        ["tap"] if pressed => core.tap(),
        ["blackout"] => core.set_blackout(pressed),
        ["bpm"] => core.set_bpm(args.first().and_then(Arg::num).unwrap_or(120.0)),
        ["cue", n, "go"] | ["cue", n, "start"] if pressed => {
            let idx = core.show.lock().unwrap().cue_index(n);
            match idx {
                Some(i) => core.fire_cue(i),
                None => return false,
            }
        }
        ["cue"] | ["cue", "go"] => {
            let Some(n) = args.first().map(Arg::text) else { return false };
            let idx = core.show.lock().unwrap().cue_index(&n);
            match idx {
                Some(i) => core.fire_cue(i),
                None => return false,
            }
        }
        ["vote", "close"] if pressed => core.vote_close(),
        ["game", "stop"] if pressed => core.game_stop(),
        _ => return false,
    }
    true
}

pub fn start(core: Shared) {
    std::thread::Builder::new()
        .name("osc".into())
        .spawn(move || loop {
            let cfg = core.show.lock().unwrap().io.osc.clone();
            if !cfg.enabled {
                core.io.lock().unwrap().osc = InputStatus::default();
                std::thread::sleep(Duration::from_millis(400));
                continue;
            }
            let sock = match UdpSocket::bind(("0.0.0.0", cfg.port)) {
                Ok(s) => s,
                Err(e) => {
                    let mut io = core.io.lock().unwrap();
                    io.osc.running = false;
                    io.osc.error = format!("El puerto {} está ocupado: {e}", cfg.port);
                    drop(io);
                    std::thread::sleep(Duration::from_secs(2));
                    continue;
                }
            };
            let _ = sock.set_read_timeout(Some(Duration::from_millis(250)));
            {
                let mut io = core.io.lock().unwrap();
                io.osc.running = true;
                io.osc.error.clear();
                io.osc.detail = format!("Puerto {}", cfg.port);
            }
            let mut buf = [0u8; 4096];
            loop {
                let now = core.show.lock().unwrap().io.osc.clone();
                if now.enabled != cfg.enabled || now.port != cfg.port {
                    break;
                }
                if let Ok((n, _)) = sock.recv_from(&mut buf) {
                    let mut msgs = vec![];
                    parse(&buf[..n], &mut msgs);
                    for (addr, args) in msgs {
                        let ok = apply(&core, &addr, &args);
                        let t = core.now();
                        let mut io = core.io.lock().unwrap();
                        io.osc.packets += 1;
                        io.osc.last_ms = t;
                        io.osc.detail = format!("Puerto {} · último: {}{}", cfg.port, addr, if ok { "" } else { " (no reconocido)" });
                    }
                }
            }
            core.io.lock().unwrap().osc.running = false;
        })
        .ok();
}

#[cfg(test)]
pub fn msg(addr: &str, args: &[Arg]) -> Vec<u8> {
    fn pad(v: &mut Vec<u8>, s: &str) {
        v.extend_from_slice(s.as_bytes());
        v.push(0);
        while v.len() % 4 != 0 {
            v.push(0);
        }
    }
    let mut v = vec![];
    pad(&mut v, addr);
    let tags: String = std::iter::once(',').chain(args.iter().map(|a| match a {
        Arg::I(_) => 'i',
        Arg::F(_) => 'f',
        Arg::S(_) => 's',
        Arg::B(true) => 'T',
        Arg::B(false) => 'F',
    })).collect();
    pad(&mut v, &tags);
    for a in args {
        match a {
            Arg::I(i) => v.extend_from_slice(&(*i as i32).to_be_bytes()),
            Arg::F(f) => v.extend_from_slice(&(*f as f32).to_be_bytes()),
            Arg::S(s) => pad(&mut v, s),
            Arg::B(_) => {}
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Core, NoHost};
    use crate::model::Show;

    #[test]
    fn parsea_mensajes_y_bundles() {
        let m = msg("/crowd/cue", &[Arg::S("3".into()), Arg::F(0.5)]);
        let mut out = vec![];
        parse(&m, &mut out);
        assert_eq!(out, vec![("/crowd/cue".to_string(), vec![Arg::S("3".into()), Arg::F(0.5)])]);
        let mut b = b"#bundle\0".to_vec();
        b.extend_from_slice(&[0; 8]);
        for x in [msg("/a", &[Arg::I(1)]), msg("/b", &[])] {
            b.extend_from_slice(&(x.len() as i32).to_be_bytes());
            b.extend_from_slice(&x);
        }
        let mut out = vec![];
        parse(&b, &mut out);
        assert_eq!(out.len(), 2);
        assert_eq!(out[1].0, "/b");
    }

    #[tokio::test]
    async fn dispara_cues() {
        let c = Core::new(Show::default(), None, Box::new(NoHost));
        assert!(apply(&c, "/crowd/cue/4/go", &[]));
        assert_eq!(c.live.lock().unwrap().current, Some(3));
        // botón suelto (0) no dispara
        apply(&c, "/crowd/go", &[Arg::F(0.0)]);
        assert_eq!(c.live.lock().unwrap().current, Some(3));
        apply(&c, "/crowd/go", &[Arg::F(1.0)]);
        assert_eq!(c.live.lock().unwrap().current, Some(4));
        assert!(apply(&c, "/crowd/cue", &[Arg::I(1)]));
        assert_eq!(c.live.lock().unwrap().current, Some(0));
        assert!(!apply(&c, "/otra/cosa", &[]));
    }
}
