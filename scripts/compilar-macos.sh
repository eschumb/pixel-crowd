#!/usr/bin/env bash
# Compila Pixel Crowd para macOS (app universal Intel + Apple Silicon y DMG).
#   bash scripts/compilar-macos.sh
# La primera vez revisa e instala lo que falte (Xcode Command Line Tools, Rust y Node).
# Resultado: dist/Pixel-Crowd-<versión>-Mac/
set -euo pipefail
cd "$(dirname "$0")/.."
paso() { printf '\n==> %s\n' "$*"; }

if [[ "$(uname -s)" != Darwin ]]; then echo "Esta compilación requiere macOS." >&2; exit 1; fi

paso "Herramientas de Xcode"
if ! xcode-select -p >/dev/null 2>&1; then
  xcode-select --install || true
  echo "Se abrió el instalador de Xcode Command Line Tools. Cuando termine, vuelve a correr: bash scripts/compilar-macos.sh"
  exit 1
fi

paso "Rust"
if [[ -f "$HOME/.cargo/env" ]]; then source "$HOME/.cargo/env"; fi
if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  source "$HOME/.cargo/env"
fi
rustup target add aarch64-apple-darwin x86_64-apple-darwin

paso "Node"
if ! command -v npm >/dev/null 2>&1; then
  if command -v brew >/dev/null 2>&1; then brew install node
  else echo "Falta Node.js. Instala la versión LTS desde https://nodejs.org y vuelve a correr este script." >&2; exit 1; fi
fi

paso "Dependencias"
npm install

paso "Pruebas del núcleo"
cargo test --manifest-path crowd-core/Cargo.toml

paso "Compilando (tarda varios minutos la primera vez)"
npx tauri build --config src-tauri/tauri.macos.conf.json --target universal-apple-darwin --bundles app,dmg

VERSION="$(node -p "require('./src-tauri/tauri.conf.json').version")"
BUNDLE="src-tauri/target/universal-apple-darwin/release/bundle"
OUT="dist/Pixel-Crowd-$VERSION-Mac"
mkdir -p "$OUT"
cp "$(ls -t "$BUNDLE"/dmg/*.dmg | head -n 1)" "$OUT/Pixel-Crowd-$VERSION-macOS.dmg"
[ -f crowd-core/manual/Manual-Pixel-Crowd.pdf ] && cp crowd-core/manual/Manual-Pixel-Crowd.pdf "$OUT/Manual-Pixel-Crowd-$VERSION.pdf"

paso "Listo"
ls -1 "$OUT"
open "$OUT"
