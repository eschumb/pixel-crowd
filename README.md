# Pixel Crowd

Las pantallas de los teléfonos del público como pixeles de una pantalla gigante, para conciertos, bodas, obras de teatro y conferencias. App del operador para **Windows y Mac** (Tauri) con servidor propio; el público entra por el navegador con un QR.

El manual de uso está en [`docs/MANUAL.md`](docs/MANUAL.md).

## Compilar

**Windows**: la primera vez `powershell -ExecutionPolicy Bypass -File scripts\preparar-windows.ps1`, abre una ventana nueva y luego doble clic en `compilar.cmd`. Los instaladores quedan en `dist\Pixel-Crowd-<versión>-Windows\`.

**Mac**: `bash scripts/compilar-macos.sh`. El DMG queda en `dist/Pixel-Crowd-<versión>-Mac/`.

## Licencias

Mismo sistema que Control Cues y Control Light (`src-tauri/src/trial.rs`, `licencia3.rs`, `cerrojo.rs`…), con prefijo `PX2.`/`PX3.`. La clave pública va en `src-tauri/keys/licencias.pub` (la misma de las otras apps); las licencias se emiten en la app de licencias de Control Cues, sección **Pixel Crowd**. Para un instalador de cliente que ya pagó: `npx tauri build --features sin-prueba` (con `PX_TITULAR="Nombre"` para que lleve su nombre). Para ver la pantalla de bloqueo en desarrollo: `PX_PRUEBA=vencida npx tauri dev`.

## Probar sin compilar la app

```
cd crowd-core
cargo run --bin crowd-server
```

Muestra en la terminal la dirección del operador (ábrela en el navegador) y la del público.

## Estructura

| Carpeta | Qué hay |
|---|---|
| `crowd-core/` | Núcleo en Rust: servidor HTTP/WebSocket, show, cues, votación/juego/boda, Art-Net, sACN, OSC, MIDI, LTC, NDI y GDTF. Pruebas: `cargo test` |
| `src-tauri/` | La app de escritorio: arranca el núcleo y abre la ventana del operador |
| `ui/publico/` | Página de los teléfonos |
| `ui/operador/` | App del operador (4 pantallas, piel Liquid Glass / Aurora) |
| `ui/shared/effects.js` | Motor de efectos: el mismo en los teléfonos y en la vista previa |
| `tests/e2e.py` | Prueba de punta a punta con teléfonos simulados (Playwright) |

## Cambiar el nombre

El nombre visible está en `crowd-core/src/model.rs` (`NOMBRE_APP`), `src-tauri/tauri.conf.json` (`productName`) y en los títulos de `ui/operador/index.html` y `ui/publico/index.html`.

## Manual

El manual está en `docs/MANUAL.md` con sus capturas en `docs/manual/img` y las novedades en `docs/NOVEDADES.md`.
Cada compilación (`npx tauri build`, `compilar.cmd`, `scripts/compilar-macos.sh` o GitHub Actions) arma el PDF con Edge o Chrome
(`node docs/manual/generar-pdf.js`), lo mete dentro de la app (botón **Manual**) y deja una copia junto a los instaladores.

## Compilar en GitHub

Cada push a `main` compila en GitHub Actions las dos versiones, cada una con su manual en PDF:

- **Windows** (`.github/workflows/windows.yml`): `.msi`, instalador `.exe` y manual → artefacto `Pixel-Crowd-Windows`.
- **macOS** (`.github/workflows/macos.yml`): `.dmg` universal (Apple Silicon e Intel) y manual → artefacto `Pixel-Crowd-macOS`.

También se pueden lanzar a mano en Actions → Windows o macOS → Run workflow.
