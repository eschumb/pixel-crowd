//! Pixel Crowd para Windows y Mac: arranca el núcleo (servidor para los teléfonos y entradas de
//! control) y abre la ventana del operador.
//!
//! Prueba de 15 días y licencias: el mismo sistema que Control Cues y Control Light (`trial.rs` y
//! compañía), con su propio prefijo `PX2.` / `PX3.`. Al terminar la prueba queda en modo
//! demostración (pocos teléfonos, sin guardar); con la prueba manipulada se bloquea y no sale nada
//! a los teléfonos.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg_attr(feature = "sin-prueba", allow(dead_code))]
mod activacion;
#[cfg_attr(feature = "sin-prueba", allow(dead_code))]
mod cerrojo;
mod ed25519;
#[allow(dead_code)]
mod guardia;
#[cfg_attr(feature = "sin-prueba", allow(dead_code))]
mod huella;
#[cfg_attr(feature = "sin-prueba", allow(dead_code))]
mod licencia3;
#[allow(dead_code)]
mod reloj;
mod sha256;
#[allow(dead_code)]
mod trial;

use crowd_core::core::{Host, Shared};
use std::path::PathBuf;
use std::sync::OnceLock;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_dialog::DialogExt;

/// El núcleo, para que la revisión de la licencia pueda bloquearlo.
static NUCLEO: OnceLock<Shared> = OnceLock::new();

/// Lo llama `trial::aplicar`: bloqueada = nada sale a los teléfonos; limitada = modo demostración.
pub fn aplicar_bloqueo(bloquear: bool, limitada: bool, st: &trial::TrialStatus) {
    if let Some(core) = NUCLEO.get() {
        let v = serde_json::to_value(st).unwrap_or_default();
        core.set_license(v, bloquear, limitada || (!bloquear && trial::limitada()));
    }
}

/// Corre una tarea asíncrona de Tauri desde cualquier hilo (los comandos del operador van en un hilo
/// propio que ya está dentro del runtime, donde no se puede bloquear directamente).
fn esperar<T: Send + 'static>(f: impl std::future::Future<Output = T> + Send + 'static) -> T {
    std::thread::spawn(move || tauri::async_runtime::block_on(f)).join().expect("hilo de licencia")
}

/// Diálogos nativos y licencias.
struct TauriHost(AppHandle);

impl Host for TauriHost {
    fn pick_open(&self) -> Option<PathBuf> {
        self.0.dialog().file().add_filter("Show de Pixel Crowd", &["crowd"]).blocking_pick_file().and_then(|f| f.into_path().ok())
    }
    fn pick_save(&self, default_name: &str, ext: &str) -> Option<PathBuf> {
        let label = match ext {
            "crowd" => "Show de Pixel Crowd",
            "gdtf" => "Fixture GDTF",
            "html" => "Página para imprimir",
            _ => "Archivo",
        };
        self.0.dialog().file().set_file_name(default_name).add_filter(label, &[ext]).blocking_save_file().and_then(|f| f.into_path().ok())
    }
    fn license_activate(&self, token: &str) -> Result<(), String> {
        let (app, token) = (self.0.clone(), token.to_string());
        esperar(trial::trial_activar(app, token)).map(|_| ())
    }
    fn license_deactivate(&self) -> Result<(), String> {
        let app = self.0.clone();
        esperar(trial::trial_desactivar(app)).map(|_| ())
    }
    fn license_refresh(&self) {
        let st = trial::status(&self.0);
        trial::aplicar(&self.0, &st);
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let host = TauriHost(app.handle().clone());
            let (core, port) = tauri::async_runtime::block_on(async move { crowd_core::start(Box::new(host)).await })?;
            let _ = NUCLEO.set(core.clone());
            // Prueba/licencia: se revisa ya, antes de abrir la ventana, y luego cada pocos minutos
            // desde aquí (no solo desde la interfaz)
            let st = trial::status(app.handle());
            trial::aplicar(app.handle(), &st);
            let handle = app.handle().clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(300));
                let st = trial::status(&handle);
                trial::aplicar(&handle, &st);
            });
            let url = format!("http://127.0.0.1:{port}/operador/?k={}", core.token);
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url.parse()?))
                .title("Pixel Crowd")
                .inner_size(1440.0, 900.0)
                .min_inner_size(1100.0, 700.0)
                .center()
                .background_color(tauri::webview::Color(7, 8, 15, 255))
                .build()?;
            app.manage(core);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("no se pudo abrir Pixel Crowd");
}
