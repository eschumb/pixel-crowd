//! Guardar y abrir shows (.crowd) y autoguardado: al abrir el programa vuelve el último show tal como
//! quedó, con sus cambios aunque no se hayan guardado.

use crate::model::Show;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub fn data_dir() -> PathBuf {
    let d = dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("Pixel Crowd");
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn autosave_path() -> PathBuf {
    data_dir().join("autoguardado.json")
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    // se escribe aparte y luego se reemplaza: un corte de luz no deja el archivo a medias
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, text).map_err(|e| format!("No se pudo guardar: {e}"))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("No se pudo guardar: {e}"))
}

pub fn save(show: &Show, path: &Path) -> Result<(), String> {
    write_atomic(path, &serde_json::to_string_pretty(show).map_err(|e| e.to_string())?)
}

pub fn open(path: &Path) -> Result<Show, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("No se pudo abrir: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("El archivo no es un show válido: {e}"))
}

pub fn autosave(show: &Show, path: Option<&Path>, dirty: bool) {
    let v = json!({ "path": path.map(|p| p.display().to_string()), "dirty": dirty, "show": show });
    let _ = write_atomic(&autosave_path(), &v.to_string());
}

/// Al arrancar: el autoguardado (último show con sus cambios); si no hay, el show de ejemplo.
/// Devuelve también si tenía cambios sin guardar.
pub fn load_startup() -> (Show, Option<PathBuf>, bool) {
    if let Ok(text) = std::fs::read_to_string(autosave_path()) {
        if let Ok(v) = serde_json::from_str::<Value>(&text) {
            if let Ok(show) = serde_json::from_value::<Show>(v["show"].clone()) {
                let path = v["path"].as_str().map(PathBuf::from);
                return (show, path, v["dirty"].as_bool().unwrap_or(false));
            }
        }
    }
    (Show::default(), None, false)
}
