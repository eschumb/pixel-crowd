# Instala lo necesario para compilar Pixel Crowd en Windows (solo la primera vez):
# Node.js LTS, Rust y las herramientas de compilación de Visual Studio (C++).
#   powershell -ExecutionPolicy Bypass -File scripts\preparar-windows.ps1
# Al terminar, cierra esta ventana y abre una nueva.

$ErrorActionPreference = 'Stop'
function Paso($texto) { Write-Host "`n==> $texto" -ForegroundColor Cyan }
function Hay($cmd) { [bool](Get-Command $cmd -ErrorAction SilentlyContinue) }

if (-not (Hay winget)) { throw 'Falta winget (App Installer de Microsoft Store). Instálalo y vuelve a correr este script.' }

if (-not (Hay node)) { Paso 'Node.js LTS'; winget install -e --id OpenJS.NodeJS.LTS --accept-source-agreements --accept-package-agreements }
else { Write-Host "Node ya está: $(node --version)" }

if (-not (Hay cargo)) { Paso 'Rust'; winget install -e --id Rustlang.Rustup --accept-source-agreements --accept-package-agreements }
else { Write-Host "Rust ya está: $(cargo --version)" }

$vs = & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
if (-not $vs) {
  Paso 'Visual Studio Build Tools (C++)'
  winget install -e --id Microsoft.VisualStudio.2022.BuildTools --accept-source-agreements --accept-package-agreements `
    --override '--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'
} else { Write-Host 'Build Tools de C++ ya están.' }

Paso 'Listo. Cierra esta ventana, abre una nueva y corre compilar.cmd'
