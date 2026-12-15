@echo off
rem Compila Pixel Crowd para Windows. Doble clic.
rem Deja los instaladores en dist\Pixel-Crowd-<version>-Windows\
rem La primera vez corre antes: powershell -ExecutionPolicy Bypass -File scripts\preparar-windows.ps1
title Pixel Crowd - compilar
cd /d "%~dp0"
where cargo >nul 2>&1
if errorlevel 1 (
  echo.
  echo  Falta Rust. Corre primero:
  echo    powershell -ExecutionPolicy Bypass -File scripts\preparar-windows.ps1
  echo  y abre una ventana nueva.
  pause
  exit /b 1
)
if not exist registros mkdir registros
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\compilar.ps1
if errorlevel 1 (
  echo.
  echo  La compilacion no termino bien. Revisa los mensajes de arriba.
  pause
  exit /b 1
)
for /f "usebackq delims=" %%v in (`node -p "require('./src-tauri/tauri.conf.json').version"`) do set "V=%%v"
echo.
echo  LISTO. Los instaladores estan en dist\Pixel-Crowd-%V%-Windows
start "" "dist\Pixel-Crowd-%V%-Windows"
pause
