# Pixel Crowd — reglas del proyecto

- Todo en español (textos de la app, manual, mensajes de commit).
- **Cada mejora actualiza el manual**: al cambiar o agregar una función,
  1. edita `docs/MANUAL.md` (el capítulo de esa pantalla o función),
  2. agrega una línea en `docs/NOVEDADES.md` bajo la versión de `src-tauri/tauri.conf.json` (sube la versión si cambió),
  3. si cambió una pantalla, vuelve a tomar las capturas: corre `crowd-server` (`cargo run --manifest-path crowd-core/Cargo.toml --bin crowd-server`, con `PX_TOKEN_FILE=archivo`) y luego `python docs/manual/capturas.py <puerto> <llave> [ruta de Chrome]`.
- El manual tiene edición Windows y edición Mac. Lo que es de un solo sistema va entre `<!-- solo:windows -->` o `<!-- solo:mac -->` y `<!-- /solo -->`; los atajos se escriben `{{Ctrl}}+S` (sale Ctrl+S o ⌘S).
- El PDF del manual se arma solo en cada compilación (`beforeBuildCommand` → `docs/manual/generar-pdf.js`) y viaja dentro de la app (botón «Manual», `crowd-core/src/manual.rs`). No se sube el PDF al repositorio.
- Pruebas: `cargo test --manifest-path crowd-core/Cargo.toml` y `cargo test --manifest-path src-tauri/Cargo.toml`; de punta a punta `python tests/e2e.py <puerto> <llave>`.
- Se compila solo local (`compilar.cmd` en Windows, `scripts/compilar-macos.sh` en Mac). Por ahora no usar GitHub Actions, hasta que Humberto diga lo contrario. Los workflows de Windows y Mac se pueden recuperar del commit 2b9f174 (`.github/workflows/`).
- Licencias: mismo sistema que Control Cues y Control Light (prefijos PX2/PX3, app «px»). No tocar `src-tauri/keys/` sin que lo pida Humberto.
