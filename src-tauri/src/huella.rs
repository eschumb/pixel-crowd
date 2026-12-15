//! Código de equipo «fuerte»: tres partes del equipo, cada una resumida en 8 cifras hexadecimales,
//! `AAAAAAAA-BBBBBBBB-CCCCCCCC`. Una licencia emitida con este código vale si coinciden **2 de las 3**
//! partes: cambiar el disco o reinstalar el sistema no la tumba, pero copiar un solo identificador
//! (el MachineGuid del registro de Windows, que un administrador puede cambiar) ya no basta.
//!
//! - Windows: MachineGuid, UUID de la tarjeta madre (SMBIOS) y número de serie del disco del sistema.
//! - macOS: IOPlatformUUID, número de serie del equipo y UUID del volumen de arranque.
//! - Android y Linux: no hay tres partes fiables; se sigue usando el código corto de siempre.
//!
//! Si el equipo no da al menos dos partes válidas, no hay código fuerte y la app muestra el corto
//! (`AAAA-BBBB-CCCC-DDDD`, ver `trial::code_de`). Las licencias emitidas con el código corto siguen
//! valiendo igual que antes.
//!
//! El mismo archivo va en Control Cues y en Control Light: si se cambia, se cambia en los dos.
//!
//! Diciembre 2026: vuelve después de haberse quitado en noviembre (PR #87, sin motivo anotado). Para
//! no romper nada: la prueba y las marcas siguen usando el código corto (no cambia nunca para un
//! equipo), las licencias emitidas con el corto siguen valiendo, y la lectura del equipo va en un
//! hilo aparte, así que nunca demora el arranque.

use std::sync::OnceLock;

/// Parte que no se pudo leer.
pub const CERO: &str = "00000000";

/// Valores que traen muchas tarjetas madre genéricas en lugar de un dato real: no identifican nada.
fn generico(v: &str) -> bool {
    let b = v.to_ascii_lowercase();
    let solo: String = b.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    if solo.len() < 4 {
        return true;
    }
    let primero = solo.chars().next().unwrap_or('0');
    if solo.chars().all(|c| c == primero) {
        return true; // 0000…, FFFF…
    }
    [
        "defaultstring",
        "tobefilled",
        "oem",
        "none",
        "notapplicable",
        "notspecified",
        "systemserialnumber",
        "0123456789",
        "123456789",
        "invalid",
    ]
    .iter()
    .any(|g| solo.contains(g))
}

/// Resume una parte cruda en 8 cifras hexadecimales. `None` si falta o es un valor genérico.
pub fn parte(crudo: Option<&str>) -> Option<String> {
    let v = crudo?.trim();
    if generico(v) {
        return None;
    }
    let h = crate::sha256::hash(format!("huella:{}", v.to_ascii_lowercase()).as_bytes());
    let hex = crate::trial::to_hex(&h[..4]).to_uppercase();
    (hex != CERO).then_some(hex)
}

/// El código con las tres partes, o `None` si hay menos de dos válidas.
pub fn codigo(partes: [Option<String>; 3]) -> Option<String> {
    if partes.iter().filter(|p| p.is_some()).count() < 2 {
        return None;
    }
    Some(partes.iter().map(|p| p.as_deref().unwrap_or(CERO).to_string()).collect::<Vec<_>>().join("-"))
}

/// Las tres partes de un código fuerte, o `None` si no tiene ese formato.
pub fn partes_de(code: &str) -> Option<[&str; 3]> {
    let p: Vec<&str> = code.split('-').collect();
    let ok = p.len() == 3
        && p.iter()
            .all(|x| x.len() == 8 && x.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_lowercase()));
    ok.then(|| [p[0], p[1], p[2]])
}

#[cfg(test)]
pub fn es_fuerte(code: &str) -> bool {
    partes_de(code).is_some()
}

/// ¿La licencia emitida para `licencia` vale en el equipo `actual`? Cuenta las partes iguales que
/// no son «00000000» y pide al menos dos.
pub fn coincide(licencia: &str, actual: &str) -> bool {
    let (Some(a), Some(b)) = (partes_de(licencia), partes_de(actual)) else {
        return false;
    };
    a.iter().zip(b.iter()).filter(|(x, y)| **x != CERO && x == y).count() >= 2
}

// ---------------------------------------------------------------------------
// lectura del equipo
// ---------------------------------------------------------------------------

/// Código fuerte de este equipo, **sin esperar**: la primera vez lanza la lectura en un hilo aparte
/// (en Windows es una consulta a WMI por PowerShell, que puede tardar o colgarse) y devuelve `None`
/// hasta que esté lista. Mientras tanto la app usa el código corto, que sigue valiendo para todo.
/// `principal` es el identificador que ya usa el código corto (MachineGuid / IOPlatformUUID): es la
/// primera parte.
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
pub fn de_este_equipo(principal: &str) -> Option<String> {
    static C: OnceLock<Option<String>> = OnceLock::new();
    static LANZADO: std::sync::Once = std::sync::Once::new();
    if let Some(c) = C.get() {
        return c.clone();
    }
    let principal = principal.to_string();
    LANZADO.call_once(move || {
        std::thread::spawn(move || {
            let [b, c] = extra();
            let _ = C.set(codigo([parte(Some(&principal)), parte(b.as_deref()), parte(c.as_deref())]));
        });
    });
    None
}

/// Lee las partes 2 y 3 del equipo. Puede tardar un momento (en Windows, una consulta a WMI): la app
/// la adelanta en un hilo al arrancar.
#[cfg(windows)]
fn extra() -> [Option<String>; 2] {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    // UUID de la placa y serie del disco donde está Windows (por la letra de %SystemDrive%)
    let script = r#"$ErrorActionPreference='SilentlyContinue'
$u=(Get-CimInstance Win32_ComputerSystemProduct).UUID
$s=$env:SystemDrive; if(-not $s){$s='C:'}
$p=@(Get-CimInstance -Query "ASSOCIATORS OF {Win32_LogicalDisk.DeviceID='$s'} WHERE AssocClass=Win32_LogicalDiskToPartition")
$d=$null
if($p.Count -gt 0){$d=@(Get-CimInstance -Query ("ASSOCIATORS OF {Win32_DiskPartition.DeviceID='"+$p[0].DeviceID+"'} WHERE AssocClass=Win32_DiskDriveToDiskPartition"))}
"U=$u"
if($d -and $d.Count -gt 0){"D="+$d[0].SerialNumber}"#;
    let codificado = base64_utf16(script);
    let salida = std::process::Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &codificado])
        .output();
    let texto = match salida {
        Ok(s) if s.status.success() => String::from_utf8_lossy(&s.stdout).into_owned(),
        _ => return [None, None],
    };
    let valor = |pre: &str| {
        texto
            .lines()
            .find_map(|l| l.trim().strip_prefix(pre).map(|v| v.trim().to_string()))
            .filter(|v| !v.is_empty())
    };
    [valor("U="), valor("D=")]
}

#[cfg(target_os = "macos")]
fn extra() -> [Option<String>; 2] {
    let serie = std::process::Command::new("ioreg")
        .args(["-rd1", "-c", "IOPlatformExpertDevice"])
        .output()
        .ok()
        .and_then(|s| {
            let t = String::from_utf8_lossy(&s.stdout).into_owned();
            t.lines()
                .find(|l| l.contains("IOPlatformSerialNumber"))
                .and_then(|l| l.split('"').nth(3).map(str::to_string))
        });
    let volumen = std::process::Command::new("diskutil").args(["info", "/"]).output().ok().and_then(|s| {
        let t = String::from_utf8_lossy(&s.stdout).into_owned();
        t.lines()
            .find(|l| l.trim_start().starts_with("Volume UUID:"))
            .and_then(|l| l.split(':').nth(1).map(|v| v.trim().to_string()))
    });
    [serie, volumen]
}

#[cfg(not(any(windows, target_os = "macos")))]
#[allow(dead_code)]
fn extra() -> [Option<String>; 2] {
    [None, None]
}

/// Base64 de un texto en UTF-16LE (lo que pide `powershell -EncodedCommand`).
#[cfg_attr(not(any(windows, test)), allow(dead_code))]
fn base64_utf16(texto: &str) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = texto.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        out.push(A[(n >> 18) as usize & 63] as char);
        out.push(A[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { A[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { A[n as usize & 63] as char } else { '=' });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_valores_genericos_no_cuentan() {
        for g in [
            "",
            "   ",
            "Default string",
            "To Be Filled By O.E.M.",
            "00000000-0000-0000-0000-000000000000",
            "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF",
            "0123456789",
            "abc",
        ] {
            assert_eq!(parte(Some(g)), None, "{g}");
        }
        assert!(parte(Some("4C4C4544-0052-3410-8044-B4C04F4B4E32")).is_some());
        assert_eq!(parte(None), None);
    }

    #[test]
    fn la_parte_es_estable_y_no_distingue_mayusculas() {
        let a = parte(Some("4c4c4544-0052-3410-8044-b4c04f4b4e32")).unwrap();
        let b = parte(Some(" 4C4C4544-0052-3410-8044-B4C04F4B4E32 ")).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.len(), 8);
    }

    #[test]
    fn con_menos_de_dos_partes_no_hay_codigo_fuerte() {
        let p = |s: &str| parte(Some(s));
        assert_eq!(codigo([p("guid-uno-1234"), None, None]), None);
        let c = codigo([p("guid-uno-1234"), None, p("disco-WD-123456")]).unwrap();
        assert!(es_fuerte(&c));
        assert_eq!(&c[9..17], CERO);
    }

    #[test]
    fn vale_con_dos_de_tres_partes() {
        let lic = "11111111-22222222-33333333";
        assert!(coincide(lic, "11111111-22222222-33333333"));
        assert!(coincide(lic, "11111111-22222222-99999999")); // otro disco
        assert!(coincide(lic, "99999999-22222222-33333333")); // reinstaló Windows
        assert!(!coincide(lic, "11111111-99999999-88888888")); // solo copió el MachineGuid
        assert!(!coincide(lic, "AAAA-BBBB-CCCC-DDDD"));
        // dos partes que faltan no cuentan como iguales
        assert!(!coincide("11111111-00000000-00000000", "11111111-00000000-00000000"));
        assert!(coincide("11111111-00000000-33333333", "11111111-22222222-33333333"));
    }

    #[test]
    fn el_formato_se_reconoce() {
        assert!(es_fuerte("0A1B2C3D-4E5F6071-8293A4B5"));
        assert!(!es_fuerte("0a1b2c3d-4e5f6071-8293a4b5"));
        assert!(!es_fuerte("A1B2-C3D4-E5F6-7890"));
        assert!(!es_fuerte("0A1B2C3D-4E5F6071"));
    }

    #[test]
    fn base64_utf16_como_powershell() {
        // [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes('dir'))
        assert_eq!(base64_utf16("dir"), "ZABpAHIA");
        assert_eq!(base64_utf16("ab"), "YQBiAA==");
    }
}
