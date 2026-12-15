//! Licencias versión 3 (`CC3.…` / `CL3.…`). Mismo archivo en Control Cues y Control Light.
//!
//! Van firmadas con un par de claves **nuevo** (`keys/licencias3.pub`; la privada, con contraseña, en
//! la computadora de quien emite). Las licencias v2 (`CC2.`/`CL2.`) siguen valiendo con su clave de
//! siempre mientras `keys/acepta-v2.txt` diga «si»: poner «no» y compilar las anula todas de una vez.
//!
//! Lo que se firma: «CC3|<licencia en JSON>». La licencia trae:
//! - `licensee`, `untilUnix`, `untilText`: como en v2;
//! - `machine` (opcional): el código de equipo. Si es el de tres partes (`huella.rs`) vale con 2 de 3.
//!   Sin `machine` la licencia es «por equipos»: se activa por internet en hasta `equipos` equipos y
//!   se puede pasar a otro desactivándola en el viejo;
//! - `equipos` (por omisión 1): cuántos equipos a la vez, para las licencias por equipos;
//! - `sinRed`: licencia atada a un equipo que no necesita internet nunca (para teatros sin red).
//!
//! Salvo `sinRed`, una licencia v3 necesita un **permiso** del servidor de activación
//! (`activacion.rs`): dura 30 días, se renueva solo cada vez que hay internet y, sin red, todavía
//! vale `GRACIA_PERMISO` días más (con aviso). Una licencia anulada en el servidor deja de valer como
//! mucho cuando vence su permiso.

use serde::Deserialize;

/// Días de gracia después de vencido el permiso (giras, teatros sin red).
pub const GRACIA_PERMISO: i64 = 15 * 86_400;

#[derive(Debug, Clone, PartialEq)]
pub struct V3 {
    /// los 16 primeros caracteres de la firma (como en la app de licencias)
    pub id: String,
    pub licensee: String,
    pub until_unix: Option<i64>,
    pub until_text: Option<String>,
    pub machine: Option<String>,
    pub equipos: u32,
    pub sin_red: bool,
}

impl V3 {
    /// Necesita el permiso del servidor (todas menos las atadas a un equipo y marcadas «sin red»).
    pub fn necesita_permiso(&self) -> bool {
        self.machine.is_none() || !self.sin_red
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Error3 {
    Formato,
    OtroEquipo(String),
    Firma,
    Vencida(String),
    Revocada,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Cuerpo {
    licensee: String,
    #[serde(default)]
    until_unix: Option<i64>,
    #[serde(default)]
    until_text: Option<String>,
    #[serde(default)]
    machine: Option<String>,
    #[serde(default)]
    equipos: Option<u32>,
    #[serde(default)]
    sin_red: bool,
}

/// Clave pública v3 (`keys/licencias3.pub`). `None` mientras no se haya creado el par nuevo: entonces
/// no se acepta ninguna licencia v3.
pub fn publica() -> Option<[u8; 32]> {
    crate::cerrojo::licencias3()
}

/// Las licencias v2 siguen valiendo (`keys/acepta-v2.txt` distinto de «no»).
pub fn acepta_v2() -> bool {
    !include_str!("../keys/acepta-v2.txt").trim().eq_ignore_ascii_case("no")
}

/// ¿Es un token v3 de este programa (`prefijo` = «CC3» o «CL3»)?
pub fn es_v3(prefijo: &str, texto: &str) -> bool {
    texto.trim_start_matches('\u{feff}').trim().starts_with(&format!("{prefijo}."))
}

/// Revisa un token v3. `code` es el código corto del equipo y `fuerte` el de tres partes, si hay.
pub fn revisar_con(
    publica: Option<&[u8; 32]>,
    prefijo: &str,
    texto: &str,
    code: &str,
    fuerte: Option<&str>,
    now: i64,
    revocada: impl Fn(&str) -> bool,
) -> Result<V3, Error3> {
    let limpio = texto.trim_start_matches('\u{feff}').trim();
    let partes: Vec<&str> = limpio.split('.').collect();
    let [p, sig_hex, cuerpo_hex] = partes.as_slice() else { return Err(Error3::Formato) };
    if *p != prefijo {
        return Err(Error3::Formato);
    }
    let cuerpo = crate::trial::from_hex(cuerpo_hex).ok_or(Error3::Formato)?;
    let c: Cuerpo = serde_json::from_slice(&cuerpo).map_err(|_| Error3::Formato)?;
    if let Some(m) = &c.machine {
        let mio = m == code || fuerte.is_some_and(|f| crate::huella::coincide(m, f));
        if !mio {
            return Err(Error3::OtroEquipo(m.clone()));
        }
    }
    let sig: [u8; 64] =
        crate::trial::from_hex(sig_hex).and_then(|v| v.try_into().ok()).ok_or(Error3::Firma)?;
    let Some(publica) = publica else { return Err(Error3::Firma) };
    let mut mensaje = format!("{prefijo}|").into_bytes();
    mensaje.extend_from_slice(&cuerpo);
    if !crate::ed25519::verificar(publica, &mensaje, &sig) {
        return Err(Error3::Firma);
    }
    crate::cerrojo::firma_comprobada();
    let id: String = sig_hex.chars().take(16).collect::<String>().to_lowercase();
    if revocada(&id) {
        return Err(Error3::Revocada);
    }
    if let Some(hasta) = c.until_unix {
        if now > hasta {
            return Err(Error3::Vencida(c.until_text.unwrap_or_default()));
        }
    }
    Ok(V3 {
        id,
        licensee: c.licensee,
        until_unix: c.until_unix,
        until_text: c.until_text,
        machine: c.machine,
        equipos: c.equipos.unwrap_or(1).max(1),
        sin_red: c.sin_red,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Par y tokens de PRUEBA (no son los reales), hechos con tools/licencia.js --version 3.
    const PUB: &str = "0c41ebbd6ceca18a21f1d780e14976fe9800f3c7cdbe2c413d91ad6a2f6c06fc";
    /// atada al código corto AAAA-BBBB-CCCC-DDDD, sin red
    const ATADA: &str = "CC3.ce6b05fff831482eb64a60f47c50636ea9059b1219cf8bb35d1730ba924dc5ae6050ad099fff8d45ae4648ccfac0b01572cebc379a02a292f27b2f7ba7b43d05.7b226c6963656e736565223a2254656174726f20646520707275656261222c226d616368696e65223a22414141412d424242422d434343432d44444444222c2273696e526564223a747275657d";
    /// por equipos (2), sin código de equipo
    const POR_EQUIPOS: &str = "CC3.2596205adfd50884774b12a5b1f8039fad2e46a8c7011b5e43fc3dff2782c2b21862fb373917b16da9f9c46aa7cd0353277d32a7f952ff61772e485c9a9af402.7b226c6963656e736565223a2247697261222c2265717569706f73223a327d";
    /// atada al código fuerte 11111111-22222222-33333333
    const FUERTE: &str = "CC3.2f47a1946a8ab70dd828815c506300094d9e3417f27268a6ecef06db53b93441e9b45b86fcf0632e8b35fd10ec128a8b4b12db6b86bd1ba37c9be13ec2179e08.7b226c6963656e736565223a22467565727465222c226d616368696e65223a2231313131313131312d32323232323232322d3333333333333333227d";

    fn rev(prefijo: &str, t: &str, code: &str, fuerte: Option<&str>) -> Result<V3, Error3> {
        let p: [u8; 32] = crate::trial::from_hex(PUB).unwrap().try_into().unwrap();
        revisar_con(Some(&p), prefijo, t, code, fuerte, 1_800_000_000, |_| false)
    }

    #[test]
    fn atada_a_un_equipo_y_sin_red() {
        let v = rev("CC3", ATADA, "AAAA-BBBB-CCCC-DDDD", None).unwrap();
        assert_eq!(v.licensee, "Teatro de prueba");
        assert!(!v.necesita_permiso());
        assert_eq!(
            rev("CC3", ATADA, "AAAA-BBBB-CCCC-0000", None),
            Err(Error3::OtroEquipo("AAAA-BBBB-CCCC-DDDD".into()))
        );
        // la de Control Cues no abre Control Light
        assert_eq!(rev("CL3", ATADA, "AAAA-BBBB-CCCC-DDDD", None), Err(Error3::Formato));
    }

    #[test]
    fn por_equipos_necesita_permiso() {
        let v = rev("CC3", POR_EQUIPOS, "CUAL-QUIE-RCOD-IGO0", None).unwrap();
        assert_eq!(v.equipos, 2);
        assert!(v.machine.is_none());
        assert!(v.necesita_permiso());
        assert_eq!(v.id.len(), 16);
    }

    #[test]
    fn el_codigo_fuerte_vale_con_dos_de_tres() {
        assert!(rev("CC3", FUERTE, "XXXX-XXXX-XXXX-XXXX", Some("11111111-22222222-99999999")).is_ok());
        assert!(rev("CC3", FUERTE, "XXXX-XXXX-XXXX-XXXX", Some("11111111-88888888-99999999")).is_err());
    }

    #[test]
    fn firma_tocada_o_revocada_no_vale() {
        let p: [u8; 32] = crate::trial::from_hex(PUB).unwrap().try_into().unwrap();
        // otro nombre en el cuerpo con la misma firma
        let partes: Vec<&str> = POR_EQUIPOS.split('.').collect();
        let otro = crate::trial::to_hex(br#"{"licensee":"Otro","equipos":50}"#);
        let tocado = format!("CC3.{}.{}", partes[1], otro);
        assert_eq!(rev("CC3", &tocado, "A", None), Err(Error3::Firma));
        let r = revisar_con(Some(&p), "CC3", POR_EQUIPOS, "A", None, 1_800_000_000, |_| true);
        assert_eq!(r, Err(Error3::Revocada));
        // sin clave v3 en el binario no se acepta nada
        assert_eq!(
            revisar_con(None, "CC3", POR_EQUIPOS, "A", None, 1_800_000_000, |_| false),
            Err(Error3::Firma)
        );
    }
}
