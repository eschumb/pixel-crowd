//! Utilidades pequeñas: base64, IPs locales y colores.

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for ch in data.chunks(3) {
        let b = [ch[0], *ch.get(1).unwrap_or(&0), *ch.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if ch.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if ch.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

/// IPv4 de las interfaces de red (sin loopback), con el nombre de la interfaz.
pub fn local_ips() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|i| !i.is_loopback())
        .filter_map(|i| match i.ip() {
            std::net::IpAddr::V4(ip) if !ip.is_link_local() => Some((i.name.clone(), ip.to_string())),
            _ => None,
        })
        .collect();
    // primero las redes privadas típicas de un venue
    v.sort_by_key(|(_, ip)| if ip.starts_with("192.168.") { 0 } else if ip.starts_with("10.") { 1 } else if ip.starts_with("172.") { 2 } else { 3 });
    v
}

pub fn parse_hex(c: &str) -> [u8; 3] {
    let c = c.trim().trim_start_matches('#');
    if c.len() != 6 {
        return [0, 0, 0];
    }
    let p = |i: usize| u8::from_str_radix(&c[i..i + 2], 16).unwrap_or(0);
    [p(0), p(2), p(4)]
}

pub fn hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn base64_basico() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
        assert_eq!(base64(b""), "");
    }
    #[test]
    fn colores() {
        assert_eq!(parse_hex("#64C4FF"), [0x64, 0xC4, 0xFF]);
        assert_eq!(hex([1, 2, 255]), "#0102FF");
    }
}
