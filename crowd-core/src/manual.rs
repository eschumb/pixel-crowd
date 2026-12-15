//! El manual en PDF viaja dentro de la app. docs/manual/generar-pdf.js lo arma antes de cada
//! compilación (beforeBuildCommand) en crowd-core/manual/, con la versión y las novedades del momento.

use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "manual/"]
struct Manual;

pub const ARCHIVO: &str = "Manual-Pixel-Crowd.pdf";

/// Copia el manual a la carpeta de datos y lo abre con el visor de PDF del sistema.
pub fn abrir() -> Result<(), String> {
    let pdf = Manual::get(ARCHIVO).ok_or("Esta compilación no trae el manual (no se encontró Edge ni Chrome al compilar).")?;
    let destino = crate::files::data_dir().join(format!("Manual-Pixel-Crowd-{}.pdf", crate::model::VERSION));
    std::fs::write(&destino, pdf.data.as_ref()).map_err(|e| format!("No se pudo copiar el manual: {e}"))?;
    crate::ops::open_external(&destino);
    Ok(())
}
