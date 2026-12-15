//! Consulta al servidor de activación (`servidor-licencias/` en el repositorio de Control Cues).
//!
//! Mismo archivo en Control Light y Control Cues. Solo se usa si hay internet: se pregunta una vez
//! por arranque y cada 6 h con la app abierta. Se manda el código de equipo (un resumen, no el
//! identificador real), la app y, si hay licencia, los 16 primeros caracteres de su firma. El
//! servidor responde, firmado con su clave Ed25519 (la pública va en `keys/servidor.pub`):
//! - `inicio`: la primera vez que vio este equipo. La prueba no puede empezar después de eso, así que
//!   reinstalar, borrar archivos o atrasar el reloj no da otra prueba si alguna vez hubo red;
//! - `ahora`: la hora del servidor, que se usa como hora confiable;
//! - `revocada`: la licencia está anulada.
//!
//! Sin red, sin servidor configurado (`keys/servidor.txt` vacío) o con una respuesta que no pasa la
//! firma, no pasa nada: la app funciona igual que antes.
//!
//! Con una licencia v3 (`licencia3.rs`) se manda también la licencia: el servidor la activa en este
//! equipo si no pasa del límite de equipos y responde un **permiso** firmado de 30 días
//! («CLP1|app|licencia|equipo|hasta»), que la app guarda y renueva sola cada vez que hay red.

use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Respuesta {
    pub inicio: i64,
    pub ahora: i64,
    pub revocada: bool,
}

/// Lo último que respondió el servidor en este proceso, con el id de licencia por el que se preguntó.
static ULTIMA: Mutex<Option<(String, Respuesta)>> = Mutex::new(None);
/// Último permiso recibido en este proceso: (id de licencia, texto JSON tal como llegó).
static PERMISO: Mutex<Option<(String, String)>> = Mutex::new(None);
/// Último error del servidor para la licencia (por ejemplo «limite»).
static ERROR: Mutex<Option<String>> = Mutex::new(None);

/// Dirección del servidor (`keys/servidor.txt`). `None` = desactivado.
pub fn url() -> Option<&'static str> {
    let u = include_str!("../keys/servidor.txt").trim();
    u.starts_with("https://").then_some(u)
}

fn publica() -> Option<[u8; 32]> {
    crate::cerrojo::servidor()
}

/// Lo que firma el servidor (ver `worker.mjs`).
pub fn mensaje(app: &str, equipo: &str, licencia: &str, r: &Respuesta) -> String {
    format!("CLS1|{app}|{equipo}|{licencia}|{}|{}|{}", r.inicio, r.ahora, u8::from(r.revocada))
}

/// Revisa la respuesta del servidor con su clave pública.
pub fn verificar_con(
    publica: &[u8; 32],
    texto: &str,
    app: &str,
    equipo: &str,
    licencia: &str,
) -> Option<Respuesta> {
    let v: serde_json::Value = serde_json::from_str(texto.trim()).ok()?;
    let r = Respuesta {
        inicio: v.get("inicio")?.as_i64()?,
        ahora: v.get("ahora")?.as_i64()?,
        revocada: v.get("revocada")?.as_i64()? == 1,
    };
    let firma: [u8; 64] = crate::trial::from_hex(v.get("firma")?.as_str()?)?.try_into().ok()?;
    (r.inicio > 0
        && r.ahora >= r.inicio
        && crate::ed25519::verificar(publica, mensaje(app, equipo, licencia, &r).as_bytes(), &firma))
    .then_some(r)
}

/// Lo que firma el servidor en un permiso.
pub fn mensaje_permiso(app: &str, licencia: &str, equipo: &str, hasta: i64) -> String {
    format!("CLP1|{app}|{licencia}|{equipo}|{hasta}")
}

/// Revisa un permiso (`{"hasta":…,"firma":…}`) y devuelve hasta cuándo vale.
pub fn verificar_permiso_con(
    publica: &[u8; 32],
    texto: &str,
    app: &str,
    licencia: &str,
    equipo: &str,
) -> Option<i64> {
    let v: serde_json::Value = serde_json::from_str(texto.trim()).ok()?;
    let hasta = v.get("hasta")?.as_i64()?;
    let firma: [u8; 64] = crate::trial::from_hex(v.get("firma")?.as_str()?)?.try_into().ok()?;
    crate::ed25519::verificar(publica, mensaje_permiso(app, licencia, equipo, hasta).as_bytes(), &firma)
        .then_some(hasta)
}

/// Revisa un permiso con la clave del servidor que lleva la app.
pub fn verificar_permiso(texto: &str, app: &str, licencia: &str, equipo: &str) -> Option<i64> {
    verificar_permiso_con(&publica()?, texto, app, licencia, equipo)
}

/// Permiso nuevo que llegó en este proceso para esta licencia (para guardarlo en disco).
pub fn permiso_nuevo(licencia: &str) -> Option<String> {
    PERMISO
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .filter(|(l, _)| l == licencia)
        .map(|(_, t)| t.clone())
}

/// Último error que dio el servidor para la licencia («limite», «revocada», «licencia»).
pub fn error() -> Option<String> {
    ERROR.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Mira la respuesta completa: hora, inicio, revocada, y el permiso o el error de la licencia.
fn procesar(publica: &[u8; 32], texto: &str, app: &str, equipo: &str, licencia: &str) -> Option<Respuesta> {
    let r = verificar_con(publica, texto, app, equipo, licencia)?;
    crate::reloj::anotar_red(r.ahora);
    *ULTIMA.lock().unwrap_or_else(|e| e.into_inner()) = Some((licencia.to_string(), r));
    let v: serde_json::Value = serde_json::from_str(texto.trim()).unwrap_or_default();
    if let Some(p) = v.get("permiso") {
        let t = p.to_string();
        if verificar_permiso_con(publica, &t, app, licencia, equipo).is_some() {
            *PERMISO.lock().unwrap_or_else(|e| e.into_inner()) = Some((licencia.to_string(), t));
            *ERROR.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    }
    if let Some(e) = v.get("error").and_then(|e| e.as_str()) {
        *ERROR.lock().unwrap_or_else(|e| e.into_inner()) = Some(e.to_string());
    }
    Some(r)
}

fn cuerpo(app: &str, equipo: &str, licencia: &str, token: &str) -> String {
    let mut c = serde_json::json!({ "app": app, "equipo": equipo, "licencia": licencia });
    if !token.is_empty() {
        c["token"] = serde_json::Value::String(token.to_string());
    }
    c.to_string()
}

/// Activa ya una licencia v3 en este equipo (al pegarla). `Ok(permiso)` o un mensaje para el cliente.
pub fn activar<F>(app: &str, equipo: &str, licencia: &str, token: &str, enviar: F) -> Result<String, String>
where
    F: Fn(&str, &str) -> Option<String>,
{
    let (Some(url), Some(publica)) = (url(), publica()) else {
        return Err("Esta versión no tiene configurado el servidor de activación.".into());
    };
    let texto = enviar(url, &cuerpo(app, equipo, licencia, token))
        .ok_or("No hay conexión con el servidor de activación. Se activará sola cuando haya internet.")?;
    procesar(&publica, &texto, app, equipo, licencia).ok_or("La respuesta del servidor no es válida.")?;
    if let Some(p) = permiso_nuevo(licencia) {
        return Ok(p);
    }
    Err(mensaje_error(error().as_deref()))
}

/// Texto para el cliente según el error del servidor.
pub fn mensaje_error(e: Option<&str>) -> String {
    match e {
        Some("limite") => "Esta licencia ya está activa en todos los equipos que permite. Desactívala en el otro equipo (Licencia → Desactivar en este equipo) y vuelve a intentarlo.".into(),
        Some("revocada") => "Esa licencia fue anulada. Escríbenos con el código de equipo.".into(),
        _ => "El servidor no aceptó la licencia.".into(),
    }
}

/// Libera este equipo de una licencia v3, para usarla en otro. Necesita internet.
pub fn desactivar<F>(app: &str, equipo: &str, licencia: &str, token: &str, enviar: F) -> Result<(), String>
where
    F: Fn(&str, &str) -> Option<String>,
{
    let Some(url) = url() else { return Err("Esta versión no tiene servidor de activación.".into()) };
    let url = url.replace("/v1/consulta", "/v1/desactivar");
    let texto = enviar(&url, &cuerpo(app, equipo, licencia, token))
        .ok_or("Hace falta internet para desactivar la licencia en este equipo.")?;
    let v: serde_json::Value = serde_json::from_str(texto.trim()).map_err(|_| "Respuesta no válida.")?;
    if v.get("ok").and_then(|o| o.as_bool()) == Some(true) {
        *PERMISO.lock().unwrap_or_else(|e| e.into_inner()) = None;
        Ok(())
    } else {
        Err("El servidor no pudo desactivar la licencia.".into())
    }
}

/// Fecha en que el servidor vio este equipo por primera vez (si respondió en este arranque).
pub fn inicio() -> Option<i64> {
    ULTIMA.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|(_, r)| r.inicio)
}

/// El servidor dijo que la licencia con este id está anulada.
pub fn revocada(id: &str) -> bool {
    ULTIMA
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|(l, r)| r.revocada && !l.is_empty() && l == id)
}

/// Pregunta al servidor en segundo plano, una vez por arranque y luego cada 6 h. `enviar` hace el
/// POST (curl en escritorio, el módulo nativo en Android) y devuelve el texto de la respuesta.
pub fn consultar_en_segundo_plano<F>(
    app: &'static str,
    equipo: String,
    licencia: String,
    token: String,
    enviar: F,
) where
    F: Fn(&str, &str) -> Option<String> + Send + 'static,
{
    static UNA: std::sync::Once = std::sync::Once::new();
    let (Some(url), Some(publica)) = (url(), publica()) else { return };
    UNA.call_once(move || {
        std::thread::spawn(move || loop {
            if let Some(t) = enviar(url, &cuerpo(app, &equipo, &licencia, &token)) {
                let _ = procesar(&publica, &t, app, &equipo, &licencia);
            }
            std::thread::sleep(std::time::Duration::from_secs(6 * 3600));
        });
    });
}

/// POST con el `curl` que traen Windows 10+ y macOS (el cuerpo va por la entrada estándar).
#[cfg(not(target_os = "android"))]
pub fn enviar_con_curl(url: &str, cuerpo: &str) -> Option<String> {
    use std::io::Write;
    #[cfg(windows)]
    let programa = std::env::var_os("SystemRoot")
        .map(|r| std::path::PathBuf::from(r).join("System32").join("curl.exe"))
        .unwrap_or_else(|| std::path::PathBuf::from("curl.exe"));
    #[cfg(not(windows))]
    let programa = std::path::PathBuf::from("/usr/bin/curl");
    let mut cmd = std::process::Command::new(programa);
    cmd.args([
        "-s",
        "--fail",
        "--max-time",
        "8",
        "-X",
        "POST",
        "-H",
        "content-type: application/json",
        "--data-binary",
        "@-",
        url,
    ])
    .stdin(std::process::Stdio::piped())
    .stdout(std::process::Stdio::piped())
    .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // sin ventana de consola
    }
    let mut hijo = cmd.spawn().ok()?;
    hijo.stdin.take()?.write_all(cuerpo.as_bytes()).ok()?;
    let salida = hijo.wait_with_output().ok()?;
    salida.status.success().then(|| String::from_utf8_lossy(&salida.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Respuesta firmada por `worker.mjs` con una clave de prueba (no la real).
    const PUB: &str = "9ba3592f05f7ad86941519a728c974229d0f4245680495a985c987c0d0ba4e8f";
    const RESPUESTA: &str = r#"{"inicio":1796000000,"ahora":1796954308,"revocada":1,"firma":"226e5282a6e1cf0af8e275837e93b583fd2e497c1a87644354dd094c107f5ec9f8c74c4dcd02a627e2df8fd71301e87b25ab5649209e5a43956aef7ce7dd4f0f"}"#;

    #[test]
    fn acepta_solo_respuestas_firmadas_por_el_servidor() {
        let publica: [u8; 32] = crate::trial::from_hex(PUB).unwrap().try_into().unwrap();
        let r = verificar_con(&publica, RESPUESTA, "cl", "AAAA-BBBB-CCCC-DDDD", "0123456789abcdef").unwrap();
        assert_eq!(r.inicio, 1_796_000_000);
        assert!(r.revocada);
        // otro equipo, otra licencia u otra app: no vale
        assert!(verificar_con(&publica, RESPUESTA, "cl", "AAAA-BBBB-CCCC-DDDE", "0123456789abcdef").is_none());
        assert!(verificar_con(&publica, RESPUESTA, "cl", "AAAA-BBBB-CCCC-DDDD", "").is_none());
        assert!(verificar_con(&publica, RESPUESTA, "cc", "AAAA-BBBB-CCCC-DDDD", "0123456789abcdef").is_none());
        // inicio cambiado a mano
        let cambiada = RESPUESTA.replace("1796000000", "1796500000");
        assert!(verificar_con(&publica, &cambiada, "cl", "AAAA-BBBB-CCCC-DDDD", "0123456789abcdef").is_none());
    }

    #[test]
    fn el_permiso_va_firmado_para_esta_licencia_y_este_equipo() {
        let publica: [u8; 32] =
            crate::trial::from_hex("c47ba9a57fbf73b8d66994a4a639393f2c207502ef1b51c237adb0e546833fdf")
                .unwrap()
                .try_into()
                .unwrap();
        let p = r#"{"hasta":1799547285,"firma":"ed4032b11dfabcdc03944eb3b53a5acc073624a88deed545fe3d5f1ce8184dc5b8210652cb914a6abb18aaa2288a2c22d16636db8e21f9974b4adc57cd4d7f0c"}"#;
        assert_eq!(
            verificar_permiso_con(&publica, p, "cl", "1af5e1501a9dfbba", "AAAA-BBBB-CCCC-DDDD"),
            Some(1799547285)
        );
        assert_eq!(verificar_permiso_con(&publica, p, "cl", "1af5e1501a9dfbba", "AAAA-BBBB-CCCC-0000"), None);
        assert_eq!(verificar_permiso_con(&publica, p, "cc", "1af5e1501a9dfbba", "AAAA-BBBB-CCCC-DDDD"), None);
        assert_eq!(verificar_permiso_con(&publica, p, "cl", "0000000000000000", "AAAA-BBBB-CCCC-DDDD"), None);
        let alargado = p.replace("1799547285", "1825467285");
        assert_eq!(
            verificar_permiso_con(&publica, &alargado, "cl", "1af5e1501a9dfbba", "AAAA-BBBB-CCCC-DDDD"),
            None
        );
    }
}
