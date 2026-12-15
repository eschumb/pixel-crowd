//! Prueba comercial de 15 días desde el primer arranque, y bloqueo de la app cuando termina.
//!
//! Mismo sistema que Control Cues (src-tauri/src/trial.rs de ese proyecto), con su propio prefijo:
//! las licencias de Pixel Crowd son `CL2.…` y firman «CL2|equipo|datos», así que una licencia de
//! Control Cues (`CC2.…`) no abre Pixel Crowd ni al revés, aunque el código de equipo y el par de
//! claves sean los mismos. Mientras la app está bloqueada la salida DMX va a cero y el control
//! remoto OSC no dispara nada (ver `bloqueada`).
//!
//! El estado va firmado con HMAC-SHA256 y se guarda en varias carpetas a la vez. Al leer se aplica
//! un criterio monótono: manda la fecha de inicio **más antigua** y el último uso **más reciente**,
//! así que borrar una copia no reinicia la prueba. Si desaparece una ubicación que el estado dice
//! tener o si la firma no valida, se marca manipulación y la app se bloquea. Una licencia válida
//! (`licencia.txt`) manda sobre todo lo anterior.
//!
//! La fecha no sale del reloj del sistema sino del «reloj de la prueba» (`reloj.rs`), que nunca va
//! hacia atrás y sigue avanzando con el tiempo de uso real aunque alguien atrase o congele la fecha.
//! Atrasar el reloj no bloquea (sería un castigo para quien solo lo tiene mal): no da días y se
//! avisa. Además el inicio y el último uso se guardan firmados en el registro (Windows) o el llavero
//! (macOS), fuera de las carpetas de la app, así que borrar los `prueba.dat` no da una prueba nueva.
//!
//! Si la prueba vence con la app abierta no se corta la función: se bloquea al volver a abrirla
//! (como mucho `GRACIA` después).
//!
//! La clave del estado vive en `keys/trial.key` y va dentro del binario: sirve para que editar el
//! archivo a mano no alcance, no para guardar un secreto.
//!
//! Las licencias van firmadas con Ed25519 (`ed25519.rs`): la app lleva solo la clave pública
//! (`keys/licencias.pub`) y la privada queda en la computadora de quien las emite
//! (`tools/licencia.js`). Sacar claves del binario ya no alcanza para fabricar una licencia.

use crate::sha256;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
#[cfg(not(feature = "sin-prueba"))]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use tauri::{AppHandle, Manager};

/// Días de prueba desde el primer arranque. Es el único tope: los arranques y las horas de uso se
/// siguen anotando (sirven para ver cómo se usó), pero ya no terminan la prueba.
pub const DIAS: i64 = 15;
/// Margen para relojes desfasados (NTP, cambio de zona horaria, viaje).
const MARGEN_RELOJ: i64 = crate::reloj::MARGEN;
/// Si la prueba vence con la app abierta, cuánto se espera antes de bloquear (nunca a media función).
const GRACIA: std::time::Duration = std::time::Duration::from_secs(12 * 3600);
/// Tope de segundos que suma una consulta: un salto grande del reloj no infla el uso.
const PASO_MAX: i64 = 120;

/// nombres ocultos en el binario (`obfstr`): no aparecen buscando el texto
static ARCHIVO: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| obfstr::obfstring!("prueba.dat"));
/// Prefijo de las licencias de Pixel Crowd (Control Cues usa `CC2` y Control Light `CL2`).
const PREFIJO: &str = "PX2";
/// Licencias v3 de Pixel Crowd (`licencia3.rs`) y nombre de la app para el servidor.
const PREFIJO3: &str = "PX3";
const APP: &str = "px";
/// Permiso del servidor para la licencia v3 (junto a `licencia.txt`).
static PERMISO: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| obfstr::obfstring!("permiso.txt"));
static LICENCIA: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| obfstr::obfstring!("licencia.txt"));
const SEPARADOR: char = '\n';

/// Estado que cuenta una vez por proceso: los arranques no se suman al refrescar la ventana.
#[cfg(not(feature = "sin-prueba"))]
static ARRANCO: AtomicBool = AtomicBool::new(false);

// ---------------------------------------------------------------------------
// estado
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// código de equipo (huella ya resumida, nunca el identificador crudo)
    pub machine: String,
    pub install: String,
    /// segundos desde 1970
    pub first_run: i64,
    pub last_seen: i64,
    pub runs: u32,
    /// segundos con la app abierta
    pub usage: i64,
    pub tampered: bool,
    /// ubicaciones donde se guardó: si alguna desaparece, la borraron
    pub spots: Vec<String>,
}

/// Resultado de mirar una ubicación.
#[derive(Debug, Clone)]
pub enum Found {
    Missing,
    /// hay algo, pero no valida (formato, firma o equipo)
    Broken,
    Valid(State),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Trial,
    Expired,
    Tampered,
    Licensed,
    /// la prueba terminó: la app sigue abierta en modo demostración (1 universo DMX, sin guardar)
    Limited,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrialStatus {
    pub state: Verdict,
    /// días que quedan de prueba (0 si venció o hay licencia)
    pub days_left: i64,
    /// lo que el cliente manda a soporte para pedir su licencia
    pub machine_code: String,
    pub licensee: Option<String>,
    /// fecha de la licencia tal como se emitió (vacío = perpetua)
    pub until: Option<String>,
    /// el reloj del sistema va atrás de la fecha real que se conoce: se avisa para que lo corrijan
    pub clock_behind: bool,
    /// la prueba venció con la app abierta: sigue funcionando hasta cerrarla
    pub closes_on_exit: bool,
    /// aviso sobre la licencia (falta activarla por internet, renovar el permiso…)
    pub license_note: Option<String>,
    /// la licencia es v3 y se puede desactivar aquí para pasarla a otro equipo
    pub can_transfer: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct License {
    /// código de equipo al que está atada
    pub machine: String,
    pub licensee: String,
    /// segundos desde 1970; ausente = perpetua
    #[serde(default)]
    pub until_unix: Option<i64>,
    /// la fecha como se escribió, para mostrarla
    #[serde(default)]
    pub until_text: Option<String>,
}

// ---------------------------------------------------------------------------
// firma
// ---------------------------------------------------------------------------

/// Clave de firma embebida en el binario.
fn clave() -> &'static [u8] {
    static K: OnceLock<Vec<u8>> = OnceLock::new();
    K.get_or_init(|| {
        let texto = include_str!("../keys/trial.key").trim();
        let bytes = from_hex(texto).unwrap_or_default();
        if bytes.len() == 32 {
            bytes
        } else {
            eprintln!("la clave de prueba no son 32 bytes en hexadecimal: se usa una de reserva");
            b"pixel-crowd-prueba-de-15-dias!!!!".to_vec()
        }
    })
}

fn firma(code: &str, cuerpo: &[u8]) -> String {
    to_hex(&sha256::hmac(clave(), &[code.as_bytes(), cuerpo]))
}

pub fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

pub fn from_hex(texto: &str) -> Option<Vec<u8>> {
    let texto = texto.trim();
    if texto.len() % 2 != 0 {
        return None;
    }
    (0..texto.len()).step_by(2).map(|i| u8::from_str_radix(&texto[i..i + 2], 16).ok()).collect()
}

/// Texto que se escribe en cada ubicación: firma, salto de línea y el estado en JSON.
pub fn encode(code: &str, st: &State) -> String {
    let cuerpo = serde_json::to_vec(st).unwrap_or_default();
    format!("{}{SEPARADOR}{}", firma(code, &cuerpo), String::from_utf8_lossy(&cuerpo))
}

/// Devuelve el estado solo si la firma y el equipo coinciden.
pub fn decode(code: &str, texto: &str) -> Option<State> {
    let (sig, cuerpo) = texto.split_once(SEPARADOR)?;
    let cuerpo = cuerpo.trim();
    if firma(code, cuerpo.as_bytes()) != sig.trim() {
        return None;
    }
    let st: State = serde_json::from_str(cuerpo).ok()?;
    (st.machine == code).then_some(st)
}

// ---------------------------------------------------------------------------
// decisión (sin tocar el disco: se puede probar)
// ---------------------------------------------------------------------------

pub fn ahora() -> i64 {
    crate::reloj::sistema()
}

fn nuevo(now: i64, code: &str) -> State {
    let semilla = format!("{code}:{now}:{}", std::process::id());
    let id = to_hex(&sha256::hash(semilla.as_bytes())[..8]);
    State {
        machine: code.to_string(),
        install: id,
        first_run: now,
        last_seen: now,
        runs: 0,
        usage: 0,
        tampered: false,
        spots: Vec::new(),
    }
}

/// Atajo para las pruebas: igual que [`decide_con_ancla`] pero sin ancla del sistema.
#[cfg(test)]
pub fn decide(found: &[(String, Found)], now: i64, code: &str, count_run: bool) -> (Verdict, State) {
    decide_con_ancla(found, now, code, count_run, None)
}

/// Atajo para las pruebas: sin pista de la hora real.
#[cfg(test)]
pub fn decide_con_ancla(
    found: &[(String, Found)],
    now: i64,
    code: &str,
    count_run: bool,
    ancla: Option<i64>,
) -> (Verdict, State) {
    decide_con_reloj(found, now, code, count_run, ancla, 0)
}

/// Decide con la fecha de instalación que da el sistema como tope (`ancla`): la prueba nunca puede
/// ser más nueva que la instalación (en Android, `PackageManager.firstInstallTime`; en escritorio, la
/// marca del registro o del llavero). `piso` es la hora de la prueba (`reloj.rs`): la fecha real es
/// al menos eso, diga lo que diga el reloj del sistema (`now`).
pub fn decide_con_reloj(
    found: &[(String, Found)],
    now: i64,
    code: &str,
    count_run: bool,
    ancla: Option<i64>,
    piso: i64,
) -> (Verdict, State) {
    let hoy = now.max(piso);
    let validos: Vec<&State> = found
        .iter()
        .filter_map(|(_, f)| match f {
            Found::Valid(s) => Some(s),
            _ => None,
        })
        .collect();
    let roto = found.iter().any(|(_, f)| matches!(f, Found::Broken));

    let mut st = if validos.is_empty() {
        // instalación nueva; si además había algo ilegible, es manipulación
        let mut n = nuevo(hoy, code);
        n.tampered = roto;
        n
    } else {
        let mut spots: Vec<String> = Vec::new();
        for s in &validos {
            for n in &s.spots {
                if !spots.contains(n) {
                    spots.push(n.clone());
                }
            }
        }
        // una ubicación que el estado dice tener y ya no está válida: la borraron o la tocaron
        let falta = spots.iter().any(|n| !found.iter().any(|(f, k)| f == n && matches!(k, Found::Valid(_))));
        State {
            machine: code.to_string(),
            install: validos
                .iter()
                .min_by_key(|s| s.first_run)
                .map(|s| s.install.clone())
                .unwrap_or_default(),
            first_run: validos.iter().map(|s| s.first_run).min().unwrap_or(hoy),
            last_seen: validos.iter().map(|s| s.last_seen).max().unwrap_or(hoy),
            runs: validos.iter().map(|s| s.runs).max().unwrap_or(0),
            usage: validos.iter().map(|s| s.usage).max().unwrap_or(0),
            tampered: validos.iter().any(|s| s.tampered) || roto || falta,
            spots,
        }
    };

    // el sistema puede saber cuándo se instaló la app: nunca se puede ser más nuevo que eso
    if let Some(a) = ancla {
        st.first_run = st.first_run.min(a);
    }

    // reloj hacia atrás: no bloquea (puede ser solo un reloj mal puesto), pero la prueba no retrocede
    let ahora_prueba = hoy.max(st.last_seen);
    // uso: solo lo transcurrido con la app ya abierta. El arranque no suma, así que tener la app
    // cerrada una semana no gasta la prueba.
    if !count_run {
        st.usage += (ahora_prueba - st.last_seen).clamp(0, PASO_MAX);
    }
    if count_run {
        st.runs = st.runs.saturating_add(1);
    }
    st.last_seen = ahora_prueba;

    let vencido = ahora_prueba - st.first_run >= DIAS * 86_400;
    let veredicto = if st.tampered {
        Verdict::Tampered
    } else if vencido {
        Verdict::Expired
    } else {
        Verdict::Trial
    };
    (veredicto, st)
}

impl TrialStatus {
    /// `now` es la hora de la prueba (`st.last_seen` tras decidir), no la del reloj del sistema.
    pub fn build(v: Verdict, st: &State, now: i64) -> Self {
        let restante = DIAS * 86_400 - (now - st.first_run);
        Self {
            state: v,
            days_left: if restante <= 0 { 0 } else { (restante + 86_399) / 86_400 },
            machine_code: st.machine.clone(),
            licensee: None,
            until: None,
            clock_behind: false,
            closes_on_exit: false,
            license_note: None,
            can_transfer: false,
        }
    }
}

/// Si la prueba venció (o se detectó manipulación) con la app ya abierta, no se bloquea a media
/// función: se sigue como prueba con 0 días hasta cerrar, como mucho `GRACIA`. Si al abrir ya estaba
/// vencida, se bloquea de inmediato.
fn con_gracia(mut st: TrialStatus) -> TrialStatus {
    static PRIMERO_USABLE: OnceLock<bool> = OnceLock::new();
    static VENCIO: std::sync::Mutex<Option<std::time::Instant>> = std::sync::Mutex::new(None);
    let usable = matches!(st.state, Verdict::Trial | Verdict::Licensed);
    let primero = *PRIMERO_USABLE.get_or_init(|| usable);
    if usable || !primero {
        return st;
    }
    let mut g = VENCIO.lock().unwrap_or_else(|e| e.into_inner());
    let desde = *g.get_or_insert_with(std::time::Instant::now);
    if desde.elapsed() < GRACIA {
        st.state = Verdict::Trial;
        st.days_left = 0;
        st.closes_on_exit = true;
    }
    st
}

// ---------------------------------------------------------------------------
// licencia
// ---------------------------------------------------------------------------

/// Por qué no vale una licencia. Se usa para decírselo al cliente en la pantalla de bloqueo en vez
/// de un «no vale» a secas.
#[derive(Debug, Clone, PartialEq)]
pub enum MotivoLicencia {
    /// no es `CL2.<firma>.<datos>` o los datos no son JSON
    Formato,
    /// es una licencia de Control Cues (`CC2.` o la antigua `CC1.`): no vale para Pixel Crowd
    OtroPrograma,
    /// anulada (lista `keys/revocadas.txt` o servidor de activación)
    Revocada,
    /// licencia v2 y esta versión ya solo acepta v3 (`keys/acepta-v2.txt`)
    Anterior,
    /// el código está bien pero es de otra máquina
    OtroEquipo(String),
    /// la firma no cuadra: se copió a medias o la inventaron
    Firma,
    /// venció; trae la fecha tal como se emitió
    Vencida(String),
}

/// Clave pública de las licencias (`keys/licencias.pub`, 32 bytes en hexadecimal). `None` si el
/// archivo no es válido: entonces ninguna licencia se acepta (nunca al revés).
fn publica() -> Option<&'static [u8; 32]> {
    static P: OnceLock<Option<[u8; 32]>> = OnceLock::new();
    P.get_or_init(crate::cerrojo::licencias).as_ref()
}

/// Lo que se firma: «CL2|<código de equipo>|<licencia en JSON>».
fn mensaje_firmado(code: &str, cuerpo: &[u8]) -> Vec<u8> {
    let mut m = format!("{PREFIJO}|{code}|").into_bytes();
    m.extend_from_slice(cuerpo);
    m
}

/// Formato: `CL2.<firma Ed25519 en hex>.<licencia en JSON, en hex>`.
/// `fuerte` es el código de tres partes del equipo (`huella.rs`), si ya se leyó: una licencia emitida
/// para un código fuerte vale si coincide en 2 de 3 partes.
pub fn revisar_licencia(
    texto: &str,
    code: &str,
    fuerte: Option<&str>,
    now: i64,
) -> Result<License, MotivoLicencia> {
    revisar_con_fuerte(publica(), texto, code, fuerte, now)
}

#[cfg(test)]
fn revisar_con(
    publica: Option<&[u8; 32]>,
    texto: &str,
    code: &str,
    now: i64,
) -> Result<License, MotivoLicencia> {
    revisar_con_fuerte(publica, texto, code, None, now)
}

fn revisar_con_fuerte(
    publica: Option<&[u8; 32]>,
    texto: &str,
    code: &str,
    fuerte: Option<&str>,
    now: i64,
) -> Result<License, MotivoLicencia> {
    // pegar en el Bloc de notas puede dejar BOM adelante y saltos de más
    let limpio = texto.trim_start_matches('\u{feff}').trim();
    let partes: Vec<&str> = limpio.split('.').collect();
    if matches!(partes.first(), Some(&"CC1") | Some(&"CC2") | Some(&"CL2") | Some(&"CC3") | Some(&"CL3")) {
        return Err(MotivoLicencia::OtroPrograma);
    }
    let [PREFIJO, sig_hex, cuerpo_hex] = partes.as_slice() else {
        return Err(MotivoLicencia::Formato);
    };
    if !crate::licencia3::acepta_v2() {
        return Err(MotivoLicencia::Anterior);
    }
    let cuerpo = from_hex(cuerpo_hex).ok_or(MotivoLicencia::Formato)?;
    // los datos se leen antes de comprobar la firma solo para poder decir «es de otro equipo»;
    // nada de aquí autoriza nada hasta que la firma cuadre
    let lic: License = serde_json::from_slice(&cuerpo).map_err(|_| MotivoLicencia::Formato)?;
    if lic.machine != code && !fuerte.is_some_and(|f| crate::huella::coincide(&lic.machine, f)) {
        return Err(MotivoLicencia::OtroEquipo(lic.machine));
    }
    let sig: [u8; 64] = from_hex(sig_hex).and_then(|v| v.try_into().ok()).ok_or(MotivoLicencia::Firma)?;
    if es_revocada(&id_licencia(limpio)) {
        return Err(MotivoLicencia::Revocada);
    }
    let Some(publica) = publica else { return Err(MotivoLicencia::Firma) };
    // se firma con el código para el que se emitió (el fuerte puede diferir en una parte)
    if !crate::ed25519::verificar(publica, &mensaje_firmado(&lic.machine, &cuerpo), &sig) {
        return Err(MotivoLicencia::Firma);
    }
    crate::cerrojo::firma_comprobada();
    if let Some(hasta) = lic.until_unix {
        if now > hasta {
            return Err(MotivoLicencia::Vencida(lic.until_text.unwrap_or_default()));
        }
    }
    Ok(lic)
}

/// Id de una licencia: los 16 primeros caracteres de la firma (como en la app de licencias).
pub fn id_licencia(texto: &str) -> String {
    let p: Vec<&str> = texto.trim_start_matches('\u{feff}').trim().split('.').collect();
    if p.len() == 3 {
        p[1].chars().take(16).collect::<String>().to_lowercase()
    } else {
        String::new()
    }
}

/// Anulada en `keys/revocadas.txt` (la escribe la app de licencias) o por el servidor de activación.
fn es_revocada(id: &str) -> bool {
    if id.is_empty() {
        return false;
    }
    let local = include_str!("../keys/revocadas.txt")
        .lines()
        .any(|l| l.split('#').next().map(str::trim).is_some_and(|x| x.eq_ignore_ascii_case(id)));
    local || crate::activacion::revocada(id)
}

pub fn parse_licencia(texto: &str, code: &str, fuerte: Option<&str>, now: i64) -> Option<License> {
    revisar_licencia(texto, code, fuerte, now).ok()
}

/// La licencia guardada, si vale en este equipo, y un aviso para el cliente si hace falta.
/// Licencia guardada y aviso (ver `licencia_guardada`). Deja el sello del cerrojo según el resultado.
fn licencia(
    app: &AppHandle,
    code: &str,
    fuerte: Option<&str>,
    now: i64,
) -> (Option<License>, Option<String>) {
    let r = licencia_guardada(app, code, fuerte, now);
    crate::cerrojo::publicar(r.0.is_some());
    r
}

fn licencia_guardada(
    app: &AppHandle,
    code: &str,
    fuerte: Option<&str>,
    now: i64,
) -> (Option<License>, Option<String>) {
    let Ok(dir) = app.path().app_config_dir() else { return (None, None) };
    let Ok(texto) = std::fs::read_to_string(dir.join(&*LICENCIA)) else { return (None, None) };
    if crate::activacion::revocada(&id_licencia(&texto)) {
        // anulada por el servidor: se aparta para que no vuelva a valer aunque no haya red
        let _ = std::fs::rename(dir.join(&*LICENCIA), dir.join(obfstr::obfstr!("licencia-revocada.txt")));
        let _ = std::fs::remove_file(dir.join(&*PERMISO));
        return (None, Some("La licencia de este equipo fue anulada.".into()));
    }
    if !crate::licencia3::es_v3(PREFIJO3, &texto) {
        return (parse_licencia(&texto, code, fuerte, now), None);
    }
    let v = match crate::licencia3::revisar_con(
        crate::licencia3::publica().as_ref(),
        PREFIJO3,
        &texto,
        code,
        fuerte,
        now,
        es_revocada,
    ) {
        Ok(v) => v,
        Err(e) => return (None, Some(texto_error3(&e, code))),
    };
    let lic = License {
        machine: v.machine.clone().unwrap_or_default(),
        licensee: v.licensee.clone(),
        until_unix: v.until_unix,
        until_text: v.until_text.clone(),
    };
    permiso_de(&dir, &v, code, now, lic)
}

/// Una licencia v3 que necesita permiso vale si el permiso del servidor sigue vigente (o en gracia).
fn permiso_de(
    dir: &Path,
    v: &crate::licencia3::V3,
    code: &str,
    now: i64,
    lic: License,
) -> (Option<License>, Option<String>) {
    if !v.necesita_permiso() {
        return (Some(lic), None);
    }
    if crate::activacion::url().is_none() {
        // versión sin servidor: las atadas a un equipo valen; las «por equipos» no se pueden activar
        return if v.machine.is_some() {
            (Some(lic), None)
        } else {
            (
                None,
                Some(
                    "Esta licencia se activa por internet y esta versión no tiene el servidor configurado."
                        .into(),
                ),
            )
        };
    }
    let ruta = dir.join(&*PERMISO);
    if let Some(nuevo) = crate::activacion::permiso_nuevo(&v.id) {
        let _ = std::fs::write(&ruta, nuevo);
    }
    let hasta = std::fs::read_to_string(&ruta)
        .ok()
        .and_then(|t| crate::activacion::verificar_permiso(&t, APP, &v.id, code));
    match hasta {
        Some(h) if h + crate::licencia3::GRACIA_PERMISO >= now => {
            let nota = (h < now).then(|| {
                format!(
                    "Conecta este equipo a internet antes del {} para renovar la licencia.",
                    crate::reloj::fecha(h + crate::licencia3::GRACIA_PERMISO)
                )
            });
            (Some(lic), nota)
        }
        _ => {
            let nota = match crate::activacion::error() {
                Some(e) => crate::activacion::mensaje_error(Some(&e)),
                None => {
                    "La licencia necesita conectarse a internet para activarse o renovarse en este equipo."
                        .into()
                }
            };
            (None, Some(nota))
        }
    }
}

/// Mensaje para el cliente por una licencia v3 que no vale.
fn texto_error3(e: &crate::licencia3::Error3, code: &str) -> String {
    use crate::licencia3::Error3;
    match e {
        Error3::Formato => "El código no tiene el formato esperado.".into(),
        Error3::OtroEquipo(m) => format!("Esa licencia es para el equipo {m}, no para este ({code})."),
        Error3::Firma => {
            "El código está incompleto o no es auténtico: cópialo entero, en una sola línea.".into()
        }
        Error3::Vencida(f) if f.is_empty() => "Esa licencia venció.".into(),
        Error3::Vencida(f) => format!("Esa licencia venció el {f}."),
        Error3::Revocada => {
            "Esa licencia fue anulada. Escríbenos con el código de equipo que se ve aquí.".into()
        }
    }
}

/// Texto completo de la licencia guardada si es v3 (se manda al servidor para renovar el permiso).
fn token_v3_guardado(app: &AppHandle) -> String {
    app.path()
        .app_config_dir()
        .ok()
        .and_then(|d| std::fs::read_to_string(d.join(&*LICENCIA)).ok())
        .filter(|t| crate::licencia3::es_v3(PREFIJO3, t))
        .map(|t| t.trim().to_string())
        .unwrap_or_default()
}

/// Id de la licencia guardada (para preguntar al servidor si sigue vigente).
fn id_guardada(app: &AppHandle) -> String {
    app.path()
        .app_config_dir()
        .ok()
        .and_then(|d| std::fs::read_to_string(d.join(&*LICENCIA)).ok())
        .map(|t| id_licencia(&t))
        .unwrap_or_default()
}

/// Pregunta al servidor de activación, si está configurado y hay red (en segundo plano).
fn consultar_servidor(app: &AppHandle, code: &str) {
    crate::activacion::consultar_en_segundo_plano(
        APP,
        code.to_string(),
        id_guardada(app),
        token_v3_guardado(app),
        enviador(app),
    );
}

/// Cómo se hace el POST al servidor: `curl` en escritorio, el módulo nativo en Android.
#[cfg(not(target_os = "android"))]
fn enviador(_app: &AppHandle) -> impl Fn(&str, &str) -> Option<String> + Send + 'static {
    crate::activacion::enviar_con_curl
}

#[cfg(target_os = "android")]
fn enviador(_app: &AppHandle) -> impl Fn(&str, &str) -> Option<String> + Send + 'static {
    |url: &str, cuerpo: &str| {
        let r = crate::usb::android::call(
            "consultaServidor",
            serde_json::json!({ "url": url, "cuerpo": cuerpo }),
        )
        .ok()?;
        r.get("texto").and_then(|t| t.as_str()).filter(|t| !t.is_empty()).map(str::to_string)
    }
}

// ---------------------------------------------------------------------------
// disco
// ---------------------------------------------------------------------------

/// Las carpetas donde vive el estado. Se escriben todas y se exigen todas.
pub fn spots(app: &AppHandle) -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = Vec::new();
    if let Ok(d) = app.path().app_config_dir() {
        out.push(("config".to_string(), d.join(&*ARCHIVO)));
    }
    if let Ok(d) = app.path().app_local_data_dir() {
        out.push(("local".to_string(), d.join(&*ARCHIVO)));
    }
    #[cfg(windows)]
    if let Some(pd) = std::env::var_os("PROGRAMDATA") {
        out.push((
            "comun".to_string(),
            PathBuf::from(pd).join(obfstr::obfstr!("PixelCrowd")).join(&*ARCHIVO),
        ));
    }
    out
}

fn escribir(path: &Path, texto: &str) -> bool {
    if let Some(dir) = path.parent() {
        if std::fs::create_dir_all(dir).is_err() {
            return false;
        }
    }
    let tmp = path.with_extension("dat.tmp");
    std::fs::write(&tmp, texto).is_ok() && std::fs::rename(&tmp, path).is_ok()
}

pub fn leer(path: &Path, code: &str) -> Found {
    match std::fs::read_to_string(path) {
        Ok(texto) => match decode(code, &texto) {
            Some(st) => Found::Valid(st),
            None => Found::Broken,
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Found::Missing,
        Err(_) => Found::Broken,
    }
}

/// Escribe en todas las ubicaciones y anota las que aceptaron. Si alguna falla (permisos, disco
/// lleno), se deja de exigir en las siguientes lecturas: si no, un equipo con `%PROGRAMDATA%`
/// protegido quedaría bloqueado para siempre por «manipulación».
fn guardar(spots: &[(String, PathBuf)], code: &str, st: &mut State) {
    for _ in 0..2 {
        let objetivo = if st.spots.is_empty() {
            spots.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>()
        } else {
            st.spots.clone()
        };
        let mut ok: Vec<String> = Vec::new();
        for (nombre, path) in spots {
            if !objetivo.contains(nombre) {
                continue;
            }
            if escribir(path, &encode(code, st)) {
                ok.push(nombre.clone());
            }
        }
        if ok == st.spots {
            break;
        }
        // la lista cambió: se reescribe para que todas las copias digan lo mismo
        st.spots = ok;
    }
}

// ---------------------------------------------------------------------------
// huella del equipo
// ---------------------------------------------------------------------------

/// Lo que el sistema sabe del equipo, ya interpretado.
pub struct Equipo {
    /// identificador crudo; no se muestra nunca al cliente
    pub crudo: String,
    /// segundos desde 1970 en que se instaló la app, si el sistema lo sabe. Android lo da y el
    /// usuario no lo puede editar (solo reinstalando): es el ancla buena contra «borrar datos».
    pub instalado: Option<i64>,
}

/// En Android las dos cosas salen del plugin nativo, en una sola llamada.
#[cfg(target_os = "android")]
fn equipo(app: &AppHandle) -> Equipo {
    // OJO: `run_mobile_plugin` espera a la parte nativa, que corre en el hilo principal. Se llama
    // desde comandos `async`, nunca desde `setup` ni desde un comando síncrono.
    let _ = app;
    let datos = crate::usb::android::call("deviceInfo", serde_json::json!({})).unwrap_or_default();
    let crudo = datos.get("androidId").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let instalado =
        datos.get("firstInstallTime").and_then(|v| v.as_i64()).filter(|ms| *ms > 0).map(|ms| ms / 1000);
    Equipo { crudo: if crudo.is_empty() { "sin-huella-android".to_string() } else { crudo }, instalado }
}

#[cfg(not(target_os = "android"))]
fn equipo(_app: &AppHandle) -> Equipo {
    // La huella no cambia mientras la app está abierta: se lee una sola vez por sesión.
    static HUELLA: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    Equipo { crudo: HUELLA.get_or_init(huella).clone(), instalado: None }
}

#[cfg(windows)]
fn huella() -> String {
    use std::os::windows::process::CommandExt;
    // Sin esto Windows abre una ventana de consola que parpadea al lanzar reg.exe.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    // MachineGuid: identificador estable de la instalación de Windows
    if let Ok(salida) = std::process::Command::new("reg")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["query", r"HKLM\SOFTWARE\Microsoft\Cryptography", "/v", "MachineGuid"])
        .output()
    {
        if salida.status.success() {
            let texto = String::from_utf8_lossy(&salida.stdout);
            if let Some(linea) = texto.lines().find(|l| l.contains("MachineGuid")) {
                if let Some(v) = linea.split_whitespace().last() {
                    return v.to_string();
                }
            }
        }
    }
    std::env::var("COMPUTERNAME").unwrap_or_else(|_| "sin-huella".to_string())
}

#[cfg(target_os = "macos")]
fn huella() -> String {
    // IOPlatformUUID del equipo
    if let Ok(salida) =
        std::process::Command::new("ioreg").args(["-rd1", "-c", "IOPlatformExpertDevice"]).output()
    {
        let texto = String::from_utf8_lossy(&salida.stdout);
        if let Some(linea) = texto.lines().find(|l| l.contains("IOPlatformUUID")) {
            if let Some(v) = linea.split('"').nth(3) {
                return v.to_string();
            }
        }
    }
    "sin-huella".to_string()
}

#[cfg(not(any(windows, target_os = "macos", target_os = "android")))]
fn huella() -> String {
    std::fs::read_to_string("/etc/machine-id")
        .or_else(|_| std::fs::read_to_string("/var/lib/dbus/machine-id"))
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| std::env::var("HOSTNAME").unwrap_or_else(|_| "sin-huella".to_string()))
}

/// Código corto y estable a partir de la huella cruda. Va resumido: no expone el identificador.
pub fn code_de(crudo: &str) -> String {
    let h = sha256::hash(crudo.as_bytes());
    let hex = to_hex(&h[..8]).to_uppercase();
    format!("{}-{}-{}-{}", &hex[0..4], &hex[4..8], &hex[8..12], &hex[12..16])
}

/// Código de tres partes de este equipo (`huella.rs`), si ya se leyó. En Android no hay.
#[cfg(any(windows, target_os = "macos"))]
fn fuerte_de(equipo: &Equipo) -> Option<String> {
    crate::huella::de_este_equipo(&equipo.crudo)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn fuerte_de(_equipo: &Equipo) -> Option<String> {
    None
}

/// El código de equipo que el cliente manda a soporte para pedir su licencia: el de tres partes si
/// el equipo lo tiene, si no el corto. La prueba y las marcas siempre usan el corto.
pub fn machine_code(app: &AppHandle) -> String {
    let e = equipo(app);
    fuerte_de(&e).unwrap_or_else(|| code_de(&e.crudo))
}

// ---------------------------------------------------------------------------
// punto de entrada
// ---------------------------------------------------------------------------

/// Respuesta de la app cuando hay licencia.
fn con_licencia(lic: License, code: String) -> TrialStatus {
    TrialStatus {
        state: Verdict::Licensed,
        days_left: 0,
        machine_code: code,
        licensee: Some(lic.licensee),
        until: lic.until_text,
        clock_behind: false,
        closes_on_exit: false,
        license_note: None,
        can_transfer: false,
    }
}

/// Con `--features sin-prueba` el binario arranca siempre con licencia: es el instalador que se
/// entrega a un cliente que ya pagó, sin emitir un código por equipo.
/// Estado de la prueba o licencia. Lo recuerda para el sello que va en cada show guardado.
pub fn status(app: &AppHandle) -> TrialStatus {
    recordar(calcular(app))
}

/// Con `--features sin-prueba` el titular sale de la variable `PX_TITULAR` al compilar (así cada
/// instalador «edición completa» lleva el nombre del cliente y queda en sus shows).
#[cfg(feature = "sin-prueba")]
fn calcular(app: &AppHandle) -> TrialStatus {
    TrialStatus {
        state: Verdict::Licensed,
        days_left: 0,
        machine_code: machine_code(app),
        licensee: Some(option_env!("PX_TITULAR").unwrap_or("Edición completa").to_string()),
        until: None,
        clock_behind: false,
        closes_on_exit: false,
        license_note: None,
        can_transfer: false,
    }
}

#[cfg(not(feature = "sin-prueba"))]
fn calcular(app: &AppHandle) -> TrialStatus {
    // una sola consulta al sistema (en Android, una sola llamada al plugin nativo)
    let equipo = equipo(app);
    let code = code_de(&equipo.crudo);
    let now = ahora();

    // atajo para ver la pantalla de bloqueo sin esperar: PX_PRUEBA=vencida npm run dev.
    // Solo existe en compilaciones de desarrollo; en el binario de release este bloque no está.
    // No pisa una licencia puesta: así se puede probar el circuito entero (bloqueo → pegar → abrir).
    #[cfg(debug_assertions)]
    {
        if std::env::var("PX_PRUEBA").ok().as_deref() == Some("vencida")
            && licencia(app, &code, None, now).0.is_none()
        {
            let mut forzado = nuevo(now, &code);
            forzado.first_run = now - DIAS * 86_400;
            return TrialStatus::build(Verdict::Expired, &forzado, now);
        }
    }

    // una revisión a la vez (el arranque y la interfaz pueden preguntar juntos)
    static TURNO: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _turno = TURNO.lock().unwrap_or_else(|e| e.into_inner());

    pedir_hora_de_red(app);
    consultar_servidor(app, &code);
    let spots = spots(app);
    let found: Vec<(String, Found)> =
        spots.iter().map(|(nombre, path)| (nombre.clone(), leer(path, &code))).collect();
    let cuenta = !ARRANCO.swap(true, Ordering::SeqCst);

    // la fecha real es al menos: el reloj, el último uso guardado (copias y marca), los archivos que
    // escribe el sistema y la hora de internet; y sigue con el tiempo de uso real (`reloj.rs`)
    let marca = marca::leer();
    let guardado = found
        .iter()
        .filter_map(|(_, f)| match f {
            Found::Valid(s) => Some(s.last_seen),
            _ => None,
        })
        .max()
        .unwrap_or(0);
    let extra: Vec<PathBuf> = spots.iter().filter_map(|(_, p)| p.parent().map(Path::to_path_buf)).collect();
    let base = now
        .max(guardado)
        .max(marca.map(|m| m.ultimo).unwrap_or(0))
        .max(crate::reloj::evidencia(&extra).unwrap_or(0));
    let piso = crate::reloj::avanzar(base);

    // la prueba no puede empezar después de la instalación (Android), de la marca del registro /
    // llavero ni de la primera vez que el servidor de activación vio este equipo
    let ancla =
        [equipo.instalado, marca.map(|m| m.inicio), crate::activacion::inicio()].into_iter().flatten().min();
    let (veredicto, mut st) = decide_con_reloj(&found, now, &code, cuenta, ancla, piso);
    guardar(&spots, &code, &mut st);
    marca::guardar(st.first_run, st.last_seen);
    let hoy = st.last_seen;
    let atrasado = now + MARGEN_RELOJ < hoy;

    // las licencias con fecha se revisan con la hora de la prueba: atrasar el reloj no las alarga
    let fuerte = fuerte_de(&equipo);
    let mostrado = fuerte.clone().unwrap_or_else(|| code.clone());
    let (lic, nota) = licencia(app, &code, fuerte.as_deref(), hoy);
    let mut ts = match lic {
        Some(lic) => {
            let mut t = con_licencia(lic, mostrado.clone());
            t.can_transfer = !token_v3_guardado(app).is_empty() && crate::activacion::url().is_some();
            t
        }
        None => con_gracia(TrialStatus::build(veredicto, &st, hoy)),
    };
    ts.machine_code = mostrado;
    ts.license_note = nota;
    ts.clock_behind = atrasado;
    // al terminar la prueba no se bloquea: queda en modo demostración
    if ts.state == Verdict::Expired {
        ts.state = Verdict::Limited;
    }
    // con un depurador conectado (solo en release) no vale ni la prueba ni la licencia
    if crate::guardia::depurador() {
        ts.state = Verdict::Tampered;
        ts.licensee = None;
    }
    ts
}

/// Pide la hora a internet una vez por arranque, en segundo plano (sin red no pasa nada).
#[cfg(not(target_os = "android"))]
fn pedir_hora_de_red(_app: &AppHandle) {
    crate::reloj::consultar_red_en_segundo_plano();
}

/// En Android la pide el módulo nativo (HTTPS con el certificado validado por el sistema).
#[cfg(target_os = "android")]
fn pedir_hora_de_red(_app: &AppHandle) {
    static UNA: std::sync::Once = std::sync::Once::new();
    UNA.call_once(|| {
        std::thread::spawn(|| {
            let datos = crate::usb::android::call("horaRed", serde_json::json!({})).unwrap_or_default();
            if let Some(ms) = datos.get("ms").and_then(|v| v.as_i64()).filter(|ms| *ms > 0) {
                crate::reloj::anotar_red(ms / 1000);
            }
        });
    });
}

// ---------------------------------------------------------------------------
// marca fuera de las carpetas de la app
// ---------------------------------------------------------------------------

/// Inicio y último uso de la prueba, firmados, en el registro de Windows (HKCU) o en el llavero de
/// macOS. Va fuera de las carpetas de la app: borrar los `prueba.dat` no da una prueba nueva. No va
/// atada al código de equipo, así que cambiar el MachineGuid tampoco la invalida.
pub mod marca {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Marca {
        pub inicio: i64,
        pub ultimo: i64,
    }

    fn firmar(inicio: i64, ultimo: i64) -> String {
        super::firma("", format!("marca:{inicio}:{ultimo}").as_bytes())
    }

    pub fn texto(m: Marca) -> String {
        format!("{}.{}.{}", m.inicio, m.ultimo, firmar(m.inicio, m.ultimo))
    }

    pub fn leer_texto(texto: &str) -> Option<Marca> {
        let mut p = texto.trim().split('.');
        let inicio: i64 = p.next()?.parse().ok()?;
        let ultimo: i64 = p.next()?.parse().ok()?;
        let f = p.next()?;
        (p.next().is_none() && inicio > 0 && ultimo >= inicio && firmar(inicio, ultimo) == f)
            .then_some(Marca { inicio, ultimo })
    }

    /// Lo que se leyó en esta sesión: el registro o el llavero se consultan una vez, no cada minuto.
    static CACHE: std::sync::Mutex<Option<Option<Marca>>> = std::sync::Mutex::new(None);

    pub fn leer() -> Option<Marca> {
        let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        *c.get_or_insert_with(|| leer_crudo().and_then(|t| leer_texto(&t)))
    }

    /// Nunca adelanta el inicio ni atrasa el último uso que ya tenía. El último uso cambia cada
    /// minuto: se reescribe como mucho cada hora.
    pub fn guardar(inicio: i64, ultimo: i64) {
        let actual = leer();
        let nueva = match actual {
            Some(m) => Marca { inicio: m.inicio.min(inicio), ultimo: m.ultimo.max(ultimo) },
            None => Marca { inicio, ultimo: ultimo.max(inicio) },
        };
        if actual.is_some_and(|m| m.inicio == nueva.inicio && nueva.ultimo - m.ultimo < 3600) {
            return;
        }
        if escribir_crudo(&texto(nueva)) {
            *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Some(nueva));
        }
    }

    #[cfg(windows)]
    static CLAVE: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| obfstr::obfstring!(r"HKCU\Software\PixelCrowd"));

    #[cfg(windows)]
    fn reg(args: &[&str]) -> Option<String> {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let salida =
            std::process::Command::new("reg").creation_flags(CREATE_NO_WINDOW).args(args).output().ok()?;
        salida.status.success().then(|| String::from_utf8_lossy(&salida.stdout).into_owned())
    }

    #[cfg(windows)]
    fn leer_crudo() -> Option<String> {
        let texto = reg(&["query", CLAVE.as_str(), "/v", "Prueba"])?;
        let linea = texto.lines().find(|l| l.trim_start().starts_with("Prueba"))?;
        linea.split_whitespace().last().map(str::to_string)
    }

    #[cfg(windows)]
    fn escribir_crudo(valor: &str) -> bool {
        reg(&["add", CLAVE.as_str(), "/v", "Prueba", "/t", "REG_SZ", "/d", valor, "/f"]).is_some()
    }

    #[cfg(target_os = "macos")]
    static SERVICIO: std::sync::LazyLock<String> =
        std::sync::LazyLock::new(|| obfstr::obfstring!("com.pixelcrowd.prueba"));

    #[cfg(target_os = "macos")]
    fn leer_crudo() -> Option<String> {
        let salida = std::process::Command::new("/usr/bin/security")
            .args(["find-generic-password", "-s", SERVICIO.as_str(), "-a", "prueba", "-w"])
            .output()
            .ok()?;
        salida.status.success().then(|| String::from_utf8_lossy(&salida.stdout).trim().to_string())
    }

    #[cfg(target_os = "macos")]
    fn escribir_crudo(valor: &str) -> bool {
        std::process::Command::new("/usr/bin/security")
            .args(["add-generic-password", "-U", "-s", SERVICIO.as_str(), "-a", "prueba", "-w", valor])
            .output()
            .map(|s| s.status.success())
            .unwrap_or(false)
    }

    /// Android tiene su propia ancla (`firstInstallTime`); en Linux no hay marca.
    #[cfg(not(any(windows, target_os = "macos")))]
    fn leer_crudo() -> Option<String> {
        None
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    fn escribir_crudo(_valor: &str) -> bool {
        false
    }
}

/// La app está bloqueada (prueba vencida o manipulada, sin licencia). Lo consultan el control
/// remoto OSC y el motor de salida.
static BLOQUEADA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn bloqueada() -> bool {
    BLOQUEADA.load(std::sync::atomic::Ordering::Relaxed)
}

/// Modo demostración (la prueba terminó, sin licencia): solo sale el primer universo DMX y no se
/// guardan shows. Lo revisan el motor de salida y `show_save`.
static LIMITADA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// el estado dice «con licencia» (el cerrojo confirma que hubo una firma de verdad)
static CON_LICENCIA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[inline(always)]
pub fn limitada() -> bool {
    LIMITADA.load(std::sync::atomic::Ordering::Relaxed)
        || (CON_LICENCIA.load(std::sync::atomic::Ordering::Relaxed) && !crate::cerrojo::licencia_real())
}
/// Anota el veredicto: bloqueada → salida DMX a cero (Art-Net, sACN y USB).
pub fn aplicar(app: &AppHandle, st: &TrialStatus) {
    let bloquear = matches!(st.state, Verdict::Expired | Verdict::Tampered);
    BLOQUEADA.store(bloquear, std::sync::atomic::Ordering::Relaxed);
    LIMITADA.store(st.state == Verdict::Limited, std::sync::atomic::Ordering::Relaxed);
    CON_LICENCIA.store(st.state == Verdict::Licensed, std::sync::atomic::Ordering::Relaxed);
    let _ = app;
    crate::aplicar_bloqueo(bloquear, st.state == Verdict::Limited, st);
}

/// `async`: en Android pregunta al módulo nativo, que corre en el hilo principal.
#[tauri::command]
pub async fn trial_status(app: AppHandle) -> TrialStatus {
    let st = status(&app);
    aplicar(&app, &st);
    st
}

/// Activa una licencia pegada en la pantalla de bloqueo: la revisa, la guarda y devuelve el estado.
/// El mensaje de error está pensado para que lo lea el cliente tal cual.
#[tauri::command]
pub async fn trial_activar(app: AppHandle, token: String) -> Result<TrialStatus, String> {
    let e = equipo(&app);
    let code = code_de(&e.crudo);
    let fuerte = fuerte_de(&e);
    let mostrado = fuerte.clone().unwrap_or_else(|| code.clone());
    let now = crate::reloj::actual();
    let dir = app.path().app_config_dir().map_err(|e| format!("No se encontró la carpeta de la app: {e}"))?;

    if crate::licencia3::es_v3(PREFIJO3, &token) {
        let v = crate::licencia3::revisar_con(
            crate::licencia3::publica().as_ref(),
            PREFIJO3,
            &token,
            &code,
            fuerte.as_deref(),
            now,
            es_revocada,
        )
        .map_err(|e| texto_error3(&e, &mostrado))?;
        let token = token.trim().to_string();
        let mut permiso = None;
        if v.necesita_permiso() {
            // el POST puede tardar unos segundos: fuera del hilo de la interfaz
            let (c, id, t, enviar) = (code.clone(), v.id.clone(), token.clone(), enviador(&app));
            let r = tauri::async_runtime::spawn_blocking(move || {
                crate::activacion::activar(APP, &c, &id, &t, enviar)
            })
            .await
            .map_err(|e| format!("No se pudo activar: {e}"))?;
            match r {
                Ok(p) => permiso = Some(p),
                // atada a este equipo y sin red ahora: vale y se activa sola cuando haya internet
                Err(_) if v.machine.is_some() && crate::activacion::error().is_none() => {}
                Err(m) => return Err(m),
            }
        }
        std::fs::create_dir_all(&dir).map_err(|e| format!("No se pudo guardar la licencia: {e}"))?;
        std::fs::write(dir.join(&*LICENCIA), format!("{token}\n"))
            .map_err(|e| format!("No se pudo guardar la licencia: {e}"))?;
        if let Some(p) = permiso {
            let _ = std::fs::write(dir.join(&*PERMISO), p);
        }
        let st = status(&app);
        aplicar(&app, &st);
        return if st.state == Verdict::Licensed {
            Ok(st)
        } else {
            Err(st
                .license_note
                .clone()
                .unwrap_or_else(|| "La licencia no se pudo activar en este equipo.".into()))
        };
    }

    let lic = revisar_licencia(&token, &code, fuerte.as_deref(), now).map_err(|motivo| match motivo {
        MotivoLicencia::Formato => {
            "El código no tiene el formato esperado: tiene que empezar por «PX2.» o «PX3.»".to_string()
        }
        MotivoLicencia::OtroPrograma => {
            "Esa licencia es de otro programa (Control Cues o Control Light). Pide una de Pixel Crowd con el código de equipo que se ve aquí."
                .to_string()
        }
        MotivoLicencia::OtroEquipo(equipo) => {
            format!("Ese código es para el equipo {equipo}, no para este ({mostrado}).")
        }
        MotivoLicencia::Revocada => {
            "Esa licencia fue anulada. Escríbenos con el código de equipo que se ve aquí.".to_string()
        }
        MotivoLicencia::Anterior => {
            "Tu licencia es de la versión anterior: pide la nueva con el código de equipo que se ve aquí."
                .to_string()
        }
        MotivoLicencia::Firma => {
            "El código está incompleto o no es auténtico: cópialo entero, en una sola línea."
                .to_string()
        }
        MotivoLicencia::Vencida(fecha) => {
            let cuando = if fecha.is_empty() {
                String::new()
            } else {
                format!(" el {fecha}")
            };
            format!("Ese código venció{cuando}.")
        }
    })?;

    std::fs::create_dir_all(&dir).map_err(|e| format!("No se pudo guardar la licencia: {e}"))?;
    std::fs::write(dir.join(&*LICENCIA), format!("{}\n", token.trim()))
        .map_err(|e| format!("No se pudo guardar la licencia: {e}"))?;
    let _ = std::fs::remove_file(dir.join(&*PERMISO));

    crate::cerrojo::publicar(true);
    let st = recordar(con_licencia(lic, mostrado));
    aplicar(&app, &st);
    Ok(st)
}

/// Libera este equipo de su licencia v3 en el servidor (para pasarla a otro equipo) y la quita de
/// aquí. Las licencias v2 no se desactivan: están atadas al equipo.
#[tauri::command]
pub async fn trial_desactivar(app: AppHandle) -> Result<TrialStatus, String> {
    let token = token_v3_guardado(&app);
    if token.is_empty() {
        return Err("Esta licencia no se puede pasar a otro equipo desde aquí. Escríbenos.".into());
    }
    let code = code_de(&equipo(&app).crudo);
    let id = id_licencia(&token);
    let enviar = enviador(&app);
    tauri::async_runtime::spawn_blocking(move || {
        crate::activacion::desactivar(APP, &code, &id, &token, enviar)
    })
    .await
    .map_err(|e| format!("No se pudo desactivar: {e}"))??;
    if let Ok(dir) = app.path().app_config_dir() {
        let _ = std::fs::remove_file(dir.join(&*LICENCIA));
        let _ = std::fs::remove_file(dir.join(&*PERMISO));
    }
    let st = status(&app);
    aplicar(&app, &st);
    Ok(st)
}


// ---------------------------------------------------------------------------
// sello en los shows
// ---------------------------------------------------------------------------

/// Último estado calculado en este proceso.
static ULTIMO: std::sync::Mutex<Option<TrialStatus>> = std::sync::Mutex::new(None);

fn recordar(ts: TrialStatus) -> TrialStatus {
    *ULTIMO.lock().unwrap_or_else(|e| e.into_inner()) = Some(ts.clone());
    ts
}

/// Sello que va dentro de cada show guardado: a nombre de quién está la licencia (o «Prueba»), el
/// código de equipo y la hora de la prueba, firmado. Si un instalador o una licencia se filtra, los
/// shows hechos con ella dicen de quién era. Y como la hora va firmada, abrir en este equipo un show
/// guardado aquí «en el futuro» delata un reloj atrasado.
pub fn sello() -> serde_json::Value {
    let st = ULTIMO.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let (titular, equipo, estado) = match &st {
        Some(t) if t.state == Verdict::Licensed => {
            (t.licensee.clone().unwrap_or_default(), t.machine_code.clone(), "licencia")
        }
        Some(t) => ("Prueba".to_string(), t.machine_code.clone(), "prueba"),
        None => ("Prueba".to_string(), String::new(), "prueba"),
    };
    let mut cuerpo = serde_json::json!({
        "app": "Pixel Crowd",
        "titular": titular,
        "equipo": equipo,
        "estado": estado,
        "guardado": crate::reloj::actual(),
    });
    let f = firma("sello", cuerpo.to_string().as_bytes());
    cuerpo["firma"] = serde_json::Value::String(f);
    cuerpo
}

/// Devuelve el sello solo si la firma cuadra.
pub fn leer_sello(v: &serde_json::Value) -> Option<serde_json::Value> {
    let mut cuerpo = v.as_object()?.clone();
    let f = cuerpo.remove("firma")?;
    let cuerpo = serde_json::Value::Object(cuerpo);
    (f.as_str()? == firma("sello", cuerpo.to_string().as_bytes())).then_some(cuerpo)
}

/// Al abrir un show: si trae un sello válido de este mismo equipo, su hora cuenta como pista de la
/// fecha real (solo de este equipo: un show de otra computadora con el reloj mal no gasta la prueba).
pub fn al_abrir(v: Option<&serde_json::Value>) {
    let Some(cuerpo) = v.and_then(leer_sello) else { return };
    let mio = ULTIMO.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|t| t.machine_code.clone());
    if mio.is_some_and(|m| !m.is_empty() && cuerpo["equipo"].as_str() == Some(m.as_str())) {
        if let Some(t) = cuerpo["guardado"].as_i64() {
            crate::reloj::avanzar(t);
        }
    }
}


#[cfg(test)]
mod tests_pixel_crowd {
    use super::*;

    /// Par de prueba (no es la clave real): firmado con tools/licencia.js, programa px y cl.
    const PUB: &str = "2221abe951ff74e46c276df63637fc1df902ff18941c511fa860fe804bb5ab8a";
    const PX: &str = "PX2.3a262f1fff415a19bb8c548442b86c372a9dbda14dd906b3c395efaeebcf0f6a69786d5fa687d47b9b95b081190d21b34cd2f2bf50df1fb2a12baabd165aea09.7b226d616368696e65223a22413142322d433344342d453546362d37383930222c226c6963656e736565223a2254656174726f2064656c204c61676f222c22756e74696c556e6978223a313833303239373539392c22756e74696c54657874223a22323032372d31322d3331227d";
    const CL: &str = "CL2.9a7a5c18f80936d5b6df2505d8fc128cd3b03b5202973b9092c71f38f8abd2ccacb7d33bc18cab1af66488a2e3e4a9d0aee851e6aa20c310cafecc2d5b23a009.7b226d616368696e65223a22413142322d433344342d453546362d37383930222c226c6963656e736565223a2254656174726f2064656c204c61676f222c22756e74696c556e6978223a313833303239373539392c22756e74696c54657874223a22323032372d31322d3331227d";
    const EQUIPO: &str = "A1B2-C3D4-E5F6-7890";

    fn clave() -> [u8; 32] {
        from_hex(PUB).unwrap().try_into().unwrap()
    }

    #[test]
    fn licencia_de_pixel_crowd_abre() {
        let lic = revisar_con(Some(&clave()), PX, EQUIPO, 1_800_000_000).unwrap();
        assert_eq!(lic.licensee, "Teatro del Lago");
        assert_eq!(lic.until_text.as_deref(), Some("2027-12-31"));
    }

    #[test]
    fn otra_app_otro_equipo_o_vencida_no_abren() {
        assert_eq!(revisar_con(Some(&clave()), CL, EQUIPO, 1_800_000_000), Err(MotivoLicencia::OtroPrograma));
        // cambiarle el prefijo a mano no sirve: va dentro de lo firmado
        let disfrazada = CL.replacen("CL2.", "PX2.", 1);
        assert_eq!(revisar_con(Some(&clave()), &disfrazada, EQUIPO, 1_800_000_000), Err(MotivoLicencia::Firma));
        assert!(matches!(revisar_con(Some(&clave()), PX, "FFFF-FFFF-FFFF-FFFF", 1_800_000_000), Err(MotivoLicencia::OtroEquipo(_))));
        assert!(matches!(revisar_con(Some(&clave()), PX, EQUIPO, 1_900_000_000), Err(MotivoLicencia::Vencida(_))));
        assert_eq!(revisar_con(Some(&clave()), "hola", EQUIPO, 1_800_000_000), Err(MotivoLicencia::Formato));
    }

    #[test]
    fn estado_firmado_no_se_edita_a_mano() {
        let st = nuevo(1_800_000_000, EQUIPO);
        let texto = encode(EQUIPO, &st);
        assert_eq!(decode(EQUIPO, &texto), Some(st));
        assert!(decode(EQUIPO, &texto.replace("1800000000", "1900000000")).is_none());
        assert!(decode("OTRO-EQUI-PO00-0000", &texto).is_none());
    }
}
