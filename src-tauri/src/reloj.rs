//! «Reloj de la prueba»: una hora que nunca va hacia atrás aunque alguien atrase o congele el reloj
//! del sistema. Lo usan la prueba de 15 días y las licencias con fecha (`trial.rs`).
//!
//! Mismo archivo en Control Light y Control Cues.
//!
//! La hora de la prueba es la mayor de estas pistas, todas «la fecha real es al menos esto»:
//! - el reloj del sistema;
//! - el último uso guardado (copias de la prueba y marca del registro / llavero);
//! - el tiempo que lleva la app abierta, medido con el reloj monotónico del sistema, que no se puede
//!   mover desde Ajustes. Así poner siempre la misma fecha antes de abrir ya no congela la prueba:
//!   cada hora de uso real la sigue gastando;
//! - archivos que el propio sistema escribe (registros de eventos, preferencias, logs): si hay varios
//!   más nuevos que el reloj, el reloj está atrasado;
//! - la hora de internet, si hay red: la cabecera `Date` de servidores grandes por HTTPS. No se manda
//!   ningún dato y sin red no pasa nada: la app funciona igual en un teatro desconectado.
//!
//! Ninguna pista puede hacer retroceder la hora; solo adelantarla.

use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Desfase que se tolera sin avisar (NTP, zona horaria, viaje).
pub const MARGEN: i64 = 6 * 3600;
/// Una fecha de archivo más allá de esto respecto al reloj se descarta como basura.
const FUTURO_ABSURDO: i64 = 10 * 365 * 86_400;
/// Cuántos archivos tienen que coincidir en ser «del futuro» para creerles.
const COINCIDEN: usize = 3;

/// Última hora de la prueba calculada en este proceso y el instante monotónico en que se calculó.
static MONO: Mutex<Option<(Instant, i64)>> = Mutex::new(None);
/// Hora de internet y el instante monotónico en que llegó.
static RED: Mutex<Option<(Instant, i64)>> = Mutex::new(None);

pub fn sistema() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Hora de la prueba a partir de una base (el reloj y lo guardado). Sube con el tiempo de app abierta
/// aunque el reloj del sistema esté quieto o vaya hacia atrás.
pub fn avanzar(base: i64) -> i64 {
    let mut g = MONO.lock().unwrap_or_else(|e| e.into_inner());
    let ahora = Instant::now();
    let mut t = base;
    if let Some((antes, valor)) = *g {
        t = t.max(valor + ahora.duration_since(antes).as_secs() as i64);
    }
    if let Some(r) = red() {
        t = t.max(r);
    }
    *g = Some((ahora, t));
    t
}

/// La hora de la prueba sin guardar nada (para revisar una licencia al activarla).
pub fn actual() -> i64 {
    let g = MONO.lock().unwrap_or_else(|e| e.into_inner());
    let mut t = sistema();
    if let Some((antes, valor)) = *g {
        t = t.max(valor + antes.elapsed().as_secs() as i64);
    }
    drop(g);
    if let Some(r) = red() {
        t = t.max(r);
    }
    t
}

/// La hora de internet, si llegó, avanzada con el reloj monotónico.
pub fn red() -> Option<i64> {
    let g = RED.lock().unwrap_or_else(|e| e.into_inner());
    g.map(|(antes, valor)| valor + antes.elapsed().as_secs() as i64)
}

pub fn anotar_red(valor: i64) {
    if valor > 0 {
        *RED.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), valor));
    }
}

// ---------------------------------------------------------------------------
// hora de internet
// ---------------------------------------------------------------------------

/// Servidores a los que se pide solo la cabecera (HEAD). El certificado lo valida el sistema, así que
/// un servidor falso en la red local no puede inventar la hora.
pub const SERVIDORES: [&str; 3] =
    ["https://www.google.com", "https://www.apple.com", "https://www.microsoft.com"];

/// Pide la hora a internet una vez, en segundo plano. En escritorio usa el `curl` que traen Windows 10+
/// y macOS; en Android la pide el módulo nativo (ver `trial.rs`).
#[cfg(not(target_os = "android"))]
pub fn consultar_red_en_segundo_plano() {
    static UNA: std::sync::Once = std::sync::Once::new();
    UNA.call_once(|| {
        std::thread::spawn(|| {
            for url in SERVIDORES {
                if let Some(t) = cabecera_date(url).and_then(|d| fecha_http(&d)) {
                    anotar_red(t);
                    return;
                }
            }
        });
    });
}

#[cfg(not(target_os = "android"))]
fn cabecera_date(url: &str) -> Option<String> {
    #[cfg(windows)]
    let programa = std::env::var_os("SystemRoot")
        .map(|r| PathBuf::from(r).join("System32").join("curl.exe"))
        .unwrap_or_else(|| PathBuf::from("curl.exe"));
    #[cfg(not(windows))]
    let programa = PathBuf::from("/usr/bin/curl");
    let mut cmd = std::process::Command::new(programa);
    cmd.args(["-sI", "--max-time", "6", url]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // sin ventana de consola
    }
    let salida = cmd.output().ok()?;
    let texto = String::from_utf8_lossy(&salida.stdout);
    texto.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.trim().eq_ignore_ascii_case("date").then(|| v.trim().to_string())
    })
}

/// «Wed, 11 Dec 2026 01:28:35 GMT» → segundos desde 1970.
pub fn fecha_http(texto: &str) -> Option<i64> {
    let partes: Vec<&str> = texto.split_whitespace().collect();
    let [_, dia, mes, anio, hora, ..] = partes.as_slice() else { return None };
    let dia: i64 = dia.parse().ok()?;
    let mes = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
        .iter()
        .position(|m| m.eq_ignore_ascii_case(mes))? as i64
        + 1;
    let anio: i64 = anio.parse().ok()?;
    let hms: Vec<i64> = hora.split(':').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let [h, m, s] = hms.as_slice() else { return None };
    if !(1..=31).contains(&dia) || anio < 2000 {
        return None;
    }
    Some(dias_civiles(anio, mes, dia) * 86_400 + h * 3600 + m * 60 + s)
}

/// Segundos desde 1970 → «AAAA-MM-DD» (UTC), para mostrar fechas al cliente.
pub fn fecha(t: i64) -> String {
    let z = t.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Días desde 1970-01-01 (algoritmo de Howard Hinnant).
fn dias_civiles(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

// ---------------------------------------------------------------------------
// archivos del sistema
// ---------------------------------------------------------------------------

/// Carpetas que el sistema escribe solo, en este equipo. No se lee el contenido, solo la fecha.
#[allow(unused_mut)]
pub fn carpetas_del_sistema() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    {
        if let Some(r) = std::env::var_os("SystemRoot").map(PathBuf::from) {
            v.push(r.join("System32").join("winevt").join("Logs"));
            v.push(r.join("Prefetch"));
        }
        if let Some(a) = std::env::var_os("APPDATA").map(PathBuf::from) {
            v.push(a.join("Microsoft").join("Windows").join("Recent"));
        }
        if let Some(l) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
            v.push(l.join("Microsoft").join("Windows").join("Explorer"));
        }
    }
    #[cfg(target_os = "macos")]
    {
        v.push(PathBuf::from("/private/var/log"));
        v.push(PathBuf::from("/Library/Logs"));
        if let Some(h) = std::env::var_os("HOME").map(PathBuf::from) {
            v.push(h.join("Library").join("Preferences"));
            v.push(h.join("Library").join("Logs"));
        }
    }
    v
}

/// La fecha real es al menos esto: la `COINCIDEN`-ésima fecha de modificación más nueva entre los
/// archivos de esas carpetas (sin entrar en subcarpetas). Pedir varias evita que un solo archivo con
/// fecha rara adelante la prueba. Se calcula una vez por proceso.
pub fn evidencia(extra: &[PathBuf]) -> Option<i64> {
    static E: std::sync::OnceLock<Option<i64>> = std::sync::OnceLock::new();
    *E.get_or_init(|| {
        let mut carpetas = carpetas_del_sistema();
        carpetas.extend_from_slice(extra);
        evidencia_en(&carpetas, sistema())
    })
}

pub fn evidencia_en(carpetas: &[PathBuf], ahora: i64) -> Option<i64> {
    let mut fechas: Vec<i64> = Vec::new();
    for c in carpetas {
        let Ok(it) = std::fs::read_dir(c) else { continue };
        for e in it.flatten().take(2000) {
            let Ok(md) = e.metadata() else { continue };
            let Ok(m) = md.modified() else { continue };
            let Ok(d) = m.duration_since(UNIX_EPOCH) else { continue };
            let t = d.as_secs() as i64;
            if t <= ahora + FUTURO_ABSURDO {
                fechas.push(t);
            }
        }
    }
    fechas.sort_unstable_by(|a, b| b.cmp(a));
    fechas.get(COINCIDEN - 1).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escribe_la_fecha() {
        assert_eq!(fecha(1_796_952_515), "2026-12-11");
        assert_eq!(fecha(946_684_800), "2000-01-01");
        assert_eq!(fecha(951_782_400), "2000-02-29");
    }

    #[test]
    fn lee_la_fecha_http() {
        assert_eq!(fecha_http("Thu, 01 Jan 1970 00:00:00 GMT"), None); // antes de 2000: basura
        assert_eq!(fecha_http("Sat, 01 Jan 2000 00:00:00 GMT"), Some(946_684_800));
        assert_eq!(fecha_http("Fri, 11 Dec 2026 01:28:35 GMT"), Some(1_796_952_515));
        assert_eq!(fecha_http("cualquier cosa"), None);
    }

    #[test]
    fn la_hora_de_la_prueba_no_retrocede_y_sigue_con_el_reloj_quieto() {
        let a = avanzar(1_800_000_000);
        assert!(a >= 1_800_000_000);
        // el reloj se atrasó un mes: la prueba no retrocede
        let b = avanzar(1_800_000_000 - 30 * 86_400);
        assert!(b >= a);
        assert!(actual() >= b);
    }

    #[test]
    fn la_evidencia_pide_varios_archivos() {
        let dir = std::env::temp_dir().join(format!("reloj-ev-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let ahora = sistema();
        // dos archivos no alcanzan
        for i in 0..2 {
            std::fs::write(dir.join(format!("{i}")), b"x").unwrap();
        }
        assert_eq!(evidencia_en(&[dir.clone()], ahora), None);
        std::fs::write(dir.join("2"), b"x").unwrap();
        let e = evidencia_en(&[dir.clone()], ahora).unwrap();
        assert!((e - ahora).abs() < 120);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
