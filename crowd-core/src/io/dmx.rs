//! Art-Net y sACN (E1.31): el público como fixture virtual, 8 canales por zona.

use crate::core::{InputStatus, Shared};
use socket2::{Domain, Protocol, Socket, Type};
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

/// Paquete ArtDmx -> (port address de 15 bits, datos)
pub fn parse_artnet(buf: &[u8]) -> Option<(u16, &[u8])> {
    if buf.len() < 18 || &buf[0..8] != b"Art-Net\0" {
        return None;
    }
    let op = u16::from_le_bytes([buf[8], buf[9]]);
    if op != 0x5000 {
        return None;
    }
    let port = (u16::from(buf[15] & 0x7f) << 8) | u16::from(buf[14]);
    let len = u16::from_be_bytes([buf[16], buf[17]]) as usize;
    let end = (18 + len).min(buf.len());
    Some((port, &buf[18..end]))
}

/// Paquete de datos E1.31 -> (universo, prioridad, datos sin el start code)
pub fn parse_sacn(buf: &[u8]) -> Option<(u16, u8, &[u8])> {
    if buf.len() < 126 || &buf[4..16] != b"ASC-E1.17\0\0\0" {
        return None;
    }
    if u32::from_be_bytes([buf[18], buf[19], buf[20], buf[21]]) != 4 {
        return None;
    }
    if u32::from_be_bytes([buf[40], buf[41], buf[42], buf[43]]) != 2 {
        return None;
    }
    if buf[117] != 0x02 || buf[125] != 0 {
        return None;
    }
    let prio = buf[108];
    let uni = u16::from_be_bytes([buf[113], buf[114]]);
    let count = u16::from_be_bytes([buf[123], buf[124]]) as usize;
    let end = (125 + count).min(buf.len());
    Some((uni, prio, &buf[126..end]))
}

fn bind_udp(port: u16, multicast: Option<Ipv4Addr>) -> std::io::Result<UdpSocket> {
    let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
    s.set_reuse_address(true)?;
    #[cfg(all(unix, not(target_os = "solaris")))]
    let _ = s.set_reuse_port(true);
    s.set_broadcast(true)?;
    s.bind(&SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)).into())?;
    let u: UdpSocket = s.into();
    if let Some(group) = multicast {
        let mut joined = false;
        for (_, ip) in crate::util::local_ips() {
            if let Ok(ip) = ip.parse::<Ipv4Addr>() {
                joined |= u.join_multicast_v4(&group, &ip).is_ok();
            }
        }
        if !joined {
            u.join_multicast_v4(&group, &Ipv4Addr::UNSPECIFIED)?;
        }
    }
    u.set_read_timeout(Some(Duration::from_millis(30)))?;
    Ok(u)
}

fn set_status(core: &Shared, sacn: bool, f: impl FnOnce(&mut InputStatus)) {
    let mut io = core.io.lock().unwrap();
    f(if sacn { &mut io.sacn } else { &mut io.artnet });
}

fn run(core: Shared, sacn: bool) {
    loop {
        let cfg = {
            let s = core.show.lock().unwrap();
            if sacn { s.io.sacn.clone() } else { s.io.artnet.clone() }
        };
        if !cfg.enabled {
            set_status(&core, sacn, |s| *s = InputStatus::default());
            std::thread::sleep(Duration::from_millis(400));
            continue;
        }
        let uni = cfg.universe.max(1);
        let sock = if sacn { bind_udp(5568, Some(Ipv4Addr::new(239, 255, (uni >> 8) as u8, (uni & 0xff) as u8))) } else { bind_udp(6454, None) };
        let sock = match sock {
            Ok(s) => s,
            Err(e) => {
                set_status(&core, sacn, |s| {
                    s.running = false;
                    s.error = format!("No se pudo abrir el puerto: {e}");
                });
                std::thread::sleep(Duration::from_secs(2));
                continue;
            }
        };
        set_status(&core, sacn, |s| {
            s.running = true;
            s.error.clear();
            s.detail = if sacn { format!("Universo {uni} · multicast") } else { format!("Universo {uni} (Art-Net {})", uni - 1) };
        });
        let mut buf = [0u8; 1024];
        let mut last_push = Instant::now();
        let mut pending = false;
        let mut last_rx: Option<Instant> = None;
        loop {
            let now_cfg = {
                let s = core.show.lock().unwrap();
                if sacn { s.io.sacn.clone() } else { s.io.artnet.clone() }
            };
            if now_cfg.enabled != cfg.enabled || now_cfg.universe != cfg.universe || now_cfg.address != cfg.address {
                break;
            }
            match sock.recv_from(&mut buf) {
                Ok((n, _)) => {
                    let pkt = &buf[..n];
                    let data = if sacn {
                        parse_sacn(pkt).filter(|(u, _, _)| *u == uni).map(|(_, _, d)| d)
                    } else {
                        parse_artnet(pkt).filter(|(p, _)| *p == uni - 1).map(|(_, d)| d)
                    };
                    if let Some(d) = data {
                        last_rx = Some(Instant::now());
                        let t = core.now();
                        set_status(&core, sacn, |s| {
                            s.packets += 1;
                            s.last_ms = t;
                        });
                        if core.dmx_frame(d, cfg.address) {
                            pending = true;
                        }
                    }
                }
                Err(_) => {}
            }
            // sin datos por 3 s: se suelta el control
            if last_rx.is_some_and(|t| t.elapsed() > Duration::from_secs(3)) {
                last_rx = None;
                if core.dmx_frame(&[], 1) {
                    pending = true;
                }
            }
            if pending && last_push.elapsed() >= Duration::from_millis(33) {
                core.push_live();
                last_push = Instant::now();
                pending = false;
            }
        }
        set_status(&core, sacn, |s| s.running = false);
    }
}

pub fn start_artnet(core: Shared) {
    std::thread::Builder::new().name("artnet".into()).spawn(move || run(core, false)).ok();
}

pub fn start_sacn(core: Shared) {
    std::thread::Builder::new().name("sacn".into()).spawn(move || run(core, true)).ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn artdmx(port: u16, data: &[u8]) -> Vec<u8> {
        let mut p = b"Art-Net\0".to_vec();
        p.extend_from_slice(&0x5000u16.to_le_bytes());
        p.extend_from_slice(&[0, 14, 0, 0, (port & 0xff) as u8, (port >> 8) as u8]);
        p.extend_from_slice(&(data.len() as u16).to_be_bytes());
        p.extend_from_slice(data);
        p
    }

    pub fn e131(uni: u16, data: &[u8]) -> Vec<u8> {
        let mut p = vec![0u8; 126];
        p[0..2].copy_from_slice(&0x0010u16.to_be_bytes());
        p[4..16].copy_from_slice(b"ASC-E1.17\0\0\0");
        p[18..22].copy_from_slice(&4u32.to_be_bytes());
        p[40..44].copy_from_slice(&2u32.to_be_bytes());
        p[108] = 100;
        p[113..115].copy_from_slice(&uni.to_be_bytes());
        p[117] = 2;
        p[123..125].copy_from_slice(&((data.len() + 1) as u16).to_be_bytes());
        p[125] = 0;
        p.extend_from_slice(data);
        p
    }

    #[test]
    fn artnet() {
        let p = artdmx(3, &[1, 2, 3]);
        let (port, d) = parse_artnet(&p).unwrap();
        assert_eq!((port, d), (3, &[1u8, 2, 3][..]));
        assert!(parse_artnet(b"nada").is_none());
    }

    #[test]
    fn sacn() {
        let p = e131(7, &[9, 8]);
        let (u, pr, d) = parse_sacn(&p).unwrap();
        assert_eq!((u, pr, d), (7, 100, &[9u8, 8][..]));
    }
}
