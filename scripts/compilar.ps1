# Compila Pixel Crowd para Windows y deja el instalador en:
#   dist\Pixel-Crowd-<versión>-Windows\  (.msi y -instalador.exe)
#
#   powershell -ExecutionPolicy Bypass -File scripts\compilar.ps1
#
# La primera vez corre antes scripts\preparar-windows.ps1 (instala Node, Rust y Build Tools).

$ErrorActionPreference = 'Stop'
$repo = Resolve-Path "$PSScriptRoot\.."
Set-Location $repo
$ver = (Get-Content src-tauri\tauri.conf.json -Raw | ConvertFrom-Json).version
$winDir = "dist\Pixel-Crowd-$ver-Windows"

function Paso($texto) { Write-Host "`n==> $texto" -ForegroundColor Cyan }
function Correr { & $args[0] $args[1..($args.Count - 1)]; if ($LASTEXITCODE -ne 0) { throw "Falló: $($args -join ' ')" } }

if (-not (Test-Path node_modules\marked)) { Paso 'npm install'; Correr npm.cmd install }

Paso 'Pruebas del núcleo'
Correr cargo test --manifest-path crowd-core\Cargo.toml

Paso "Compilando Windows $ver (la primera vez tarda 10-20 minutos)"
Correr npx.cmd tauri build

New-Item -ItemType Directory -Force $winDir | Out-Null
Get-ChildItem src-tauri\target\release\bundle\msi\*.msi | Where-Object { $_.Name -like "*_$($ver)_*" } |
  Sort-Object LastWriteTime | Select-Object -Last 1 |
  Copy-Item -Destination "$winDir\Pixel-Crowd-$ver-Windows.msi" -Force
Get-ChildItem src-tauri\target\release\bundle\nsis\*.exe | Where-Object { $_.Name -like "*_$($ver)_*" } |
  Sort-Object LastWriteTime | Select-Object -Last 1 |
  Copy-Item -Destination "$winDir\Pixel-Crowd-$ver-Windows-instalador.exe" -Force
if (Test-Path crowd-core\manual\Manual-Pixel-Crowd.pdf) { Copy-Item crowd-core\manual\Manual-Pixel-Crowd.pdf -Destination "$winDir\Manual-Pixel-Crowd-$ver.pdf" -Force }
else { Write-Host 'Aviso: no se generó el manual en PDF (falta Edge o Chrome).' -ForegroundColor Yellow }

Paso 'Listo'
Get-ChildItem $winDir | Format-Table Name, @{ n = 'MB'; e = { [math]::Round($_.Length / 1MB, 1) } } -AutoSize
