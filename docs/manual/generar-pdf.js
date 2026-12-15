#!/usr/bin/env node
// Arma el manual en PDF a partir de docs/MANUAL.md, docs/NOVEDADES.md y las capturas de docs/manual/img.
// Corre solo antes de cada compilación (beforeBuildCommand en src-tauri/tauri.conf.json), así el manual
// que viaja dentro de la app siempre trae la versión y las novedades de esa compilación.
//
//   node docs/manual/generar-pdf.js
//
// Arma dos ediciones: Windows y Mac. Cambian la instalación, los atajos (Ctrl o ⌘), las carpetas y los
// permisos. En docs/MANUAL.md, lo de una sola edición va entre <!-- solo:windows --> o <!-- solo:mac -->
// y <!-- /solo -->, y {{Ctrl}} se vuelve Ctrl o ⌘.
//
// Deja:  crowd-core/manual/Manual-Pixel-Crowd.pdf  (la edición de este sistema; va dentro de la app)
//        dist/Manual-Pixel-Crowd-<versión>-Windows.pdf y dist/Manual-Pixel-Crowd-<versión>-Mac.pdf
// Con PX_MANUAL=windows o PX_MANUAL=mac eliges cuál va dentro de la app.
// Imprime con Edge o Chrome sin ventana. Otra ruta: variable PX_CHROME.
// Si no encuentra navegador avisa y sale sin error (la app se compila igual, sin manual).
'use strict';
const fs = require('fs');
const path = require('path');
const os = require('os');
const { execFileSync } = require('child_process');

const RAIZ = path.resolve(__dirname, '..', '..');
const AQUI = __dirname;
const leer = (p) => fs.readFileSync(path.join(RAIZ, p), 'utf8');
const version = JSON.parse(leer('src-tauri/tauri.conf.json')).version;
const hoy = new Date().toLocaleDateString('es-MX', { day: 'numeric', month: 'long', year: 'numeric' });

function navegador() {
  const c = [process.env.PX_CHROME];
  if (process.platform === 'win32') {
    const pf = [process.env['ProgramFiles(x86)'], process.env.ProgramFiles, process.env.LOCALAPPDATA].filter(Boolean);
    for (const b of pf) c.push(path.join(b, 'Microsoft/Edge/Application/msedge.exe'), path.join(b, 'Google/Chrome/Application/chrome.exe'));
  } else if (process.platform === 'darwin') {
    c.push('/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge', '/Applications/Chromium.app/Contents/MacOS/Chromium');
  } else {
    c.push('/usr/bin/google-chrome', '/usr/bin/chromium', '/usr/bin/chromium-browser', '/usr/bin/microsoft-edge');
  }
  return c.find((p) => p && fs.existsSync(p));
}

let marked;
try { ({ marked } = require('marked')); } catch (_) {
  console.warn('[manual] Falta el paquete «marked»: corre «npm install» en la carpeta del proyecto. La app se compila sin el PDF del manual.');
  process.exit(0);
}
const slug = (t) => t.toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');

const EDICIONES = { windows: { nombre: 'Windows', ctrl: 'Ctrl' }, mac: { nombre: 'Mac', ctrl: '⌘' } };

// deja solo lo de esta edición
function edicion(texto, ed) {
  return texto
    .replace(/<!-- solo:(\w+) -->([\s\S]*?)<!-- \/solo -->\n?/g, (_, cual, dentro) => (cual === ed ? dentro : ''))
    .replace(/Shift\+\{\{Ctrl\}\}\+/g, ed === 'mac' ? '⇧⌘' : 'Shift+Ctrl+')
    .replace(/\{\{Ctrl\}\}\+/g, ed === 'mac' ? '⌘' : 'Ctrl+');
}

function html(ed) {
  const md = edicion(leer('docs/MANUAL.md'), ed);
  const nov = fs.existsSync(path.join(RAIZ, 'docs/NOVEDADES.md')) ? edicion(leer('docs/NOVEDADES.md'), ed) : '';
  // índice con los títulos de capítulo (##)
  const caps = [...md.matchAll(/^## (.+)$/gm)].map((m) => m[1]);
  if (nov) caps.push('Novedades por versión');
  const indice = `<nav class="indice"><h2>Contenido</h2><ol>${caps.map((t) => `<li><a href="#${slug(t)}">${t}</a></li>`).join('')}</ol></nav>`;
  const r = new marked.Renderer();
  r.heading = function ({ tokens, depth }) {
    const t = this.parser.parseInline(tokens);
    return `<h${depth} id="${slug(t.replace(/<[^>]+>/g, ''))}">${t}</h${depth}>`;
  };
  // ![pie](img/x.png) → figura con pie de foto
  r.image = ({ href, text }) => `<figure><img src="${href}" alt=""><figcaption>${text}</figcaption></figure>`;
  r.paragraph = function ({ tokens }) {
    const t = this.parser.parseInline(tokens);
    return t.startsWith('<figure>') ? t : `<p>${t}</p>`;
  };
  const cuerpo = marked.parse(md.replace(/^# .+\n/, ''), { renderer: r });
  const novHtml = nov ? `<h2 id="${slug('Novedades por versión')}">Novedades por versión</h2>` + marked.parse(nov.replace(/^# .+\n/, '').replace(/^## /gm, '### '), { renderer: r }) : '';
  return `<!doctype html><html lang="es"><head><meta charset="utf-8"><title>Manual de Pixel Crowd ${version} para ${EDICIONES[ed].nombre}</title>
<style>
@page { size: Letter; margin: 18mm 17mm 20mm; @bottom-center { content: "Pixel Crowd ${version} para ${EDICIONES[ed].nombre} · " counter(page); font: 8.5pt 'Segoe UI', sans-serif; color: #889; } }
@page :first { margin: 0; @bottom-center { content: none; } }
* { box-sizing: border-box; }
body { font: 10.5pt/1.5 'Segoe UI', -apple-system, 'Helvetica Neue', Roboto, sans-serif; color: #1b1e2b; margin: 0; }
.portada { height: 279.4mm; padding: 42mm 24mm; color: #fff; background: radial-gradient(circle at 18% 22%, #1f6f6c 0, transparent 46%), radial-gradient(circle at 85% 80%, #3a2a75 0, transparent 50%), #07080f; page-break-after: always; display: flex; flex-direction: column; }
.portada .logo { display: grid; grid-template-columns: repeat(3, 22px); gap: 7px; margin-bottom: 26px; }
.portada .logo i { width: 22px; height: 22px; border-radius: 7px; background: #35d3e2; }
.portada .logo i:nth-child(2n) { background: #8b7bf2; }
.portada h1 { font-size: 44pt; margin: 0; letter-spacing: -1px; }
.portada .sub { font-size: 16pt; color: #a9b4d6; margin-top: 8px; }
.portada .foto { margin-top: 18mm; border-radius: 14px; overflow: hidden; box-shadow: 0 20px 60px rgba(0,0,0,.6); }
.portada .foto img { width: 100%; display: block; }
.portada .pie { margin-top: auto; color: #a9b4d6; font-size: 11pt; }
.indice { page-break-after: always; }
.indice ol { columns: 1; font-size: 12pt; line-height: 2; }
.indice a { color: #1b1e2b; text-decoration: none; }
h1, h2, h3, h4 { color: #0f1530; line-height: 1.25; }
h2 { font-size: 21pt; margin: 0 0 10px; padding-top: 4px; border-bottom: 3px solid #35d3e2; page-break-before: always; }
.indice h2 { page-break-before: avoid; }
h3 { font-size: 14pt; margin: 20px 0 6px; color: #2b3a8c; page-break-after: avoid; }
h4 { font-size: 11.5pt; margin: 14px 0 4px; page-break-after: avoid; }
p, li { orphans: 3; widows: 3; }
a { color: #2b6fd6; }
code { font: 9.5pt Consolas, Menlo, monospace; background: #eef1f8; padding: 1px 4px; border-radius: 4px; }
pre { background: #eef1f8; padding: 8px 10px; border-radius: 6px; white-space: pre-wrap; }
table { border-collapse: collapse; width: 100%; margin: 8px 0 14px; font-size: 9.5pt; page-break-inside: avoid; }
th, td { border: 1px solid #d5dae8; padding: 5px 7px; text-align: left; vertical-align: top; }
th { background: #e9edf7; }
figure { margin: 10px 0 16px; text-align: center; page-break-inside: avoid; }
figure img { max-width: 100%; max-height: 88mm; border-radius: 8px; box-shadow: 0 2px 10px rgba(0,0,0,.18); }
figcaption { font-size: 8.8pt; color: #5a6380; margin-top: 5px; font-style: italic; }
blockquote { margin: 10px 0; padding: 8px 12px; background: #fff7e6; border-left: 4px solid #e0a030; border-radius: 4px; }
blockquote p { margin: 2px 0; }
hr { border: 0; border-top: 1px solid #d5dae8; margin: 16px 0; }
.telefonos { display: flex; gap: 12px; justify-content: center; align-items: flex-start; page-break-inside: avoid; }
.telefonos figure { flex: 1; margin: 6px 0; }
.telefonos figure img { max-height: 92mm; }
</style></head><body>
<section class="portada">
  <div class="logo"><i></i><i></i><i></i><i></i><i></i><i></i></div>
  <h1>Pixel Crowd</h1>
  <div class="sub">Manual de uso · versión ${version} · edición para ${EDICIONES[ed].nombre}</div>
  <div class="foto"><img src="img/op-show.png" alt=""></div>
  <div class="pie">Las pantallas de los teléfonos del público como pixeles de una pantalla gigante.<br>${ed === 'mac' ? 'macOS 12 o más nuevo' : 'Windows 10 y 11'} · Compilado el ${hoy}</div>
</section>
${indice}
${cuerpo}
${novHtml}
</body></html>`;
}

function imprimir(nav, ed, pdf) {
  const salida = path.join(AQUI, `manual-${ed}.html`);
  fs.writeFileSync(salida, html(ed));
  const perfil = fs.mkdtempSync(path.join(os.tmpdir(), 'px-manual-'));
  try {
    execFileSync(nav, [
      '--headless=new', '--disable-gpu', '--no-sandbox', '--no-first-run', '--no-pdf-header-footer',
      `--user-data-dir=${perfil}`, '--run-all-compositor-stages-before-draw', '--virtual-time-budget=8000',
      `--print-to-pdf=${pdf}`, 'file://' + salida.replace(/\\/g, '/').replace(/^([A-Za-z]):/, '/$1:'),
    ], { stdio: 'pipe', timeout: 120000 });
  } catch (e) {
    if (!fs.existsSync(pdf)) throw new Error(e.stderr ? e.stderr.toString().slice(-400) : e.message);
  } finally {
    try { fs.rmSync(perfil, { recursive: true, force: true }); } catch (_) {}
  }
}

function main() {
  const nav = navegador();
  if (!nav) {
    console.warn('[manual] No encontré Edge ni Chrome: la app se compila sin el PDF del manual (usa PX_CHROME=ruta).');
    return;
  }
  const aqui = process.env.PX_MANUAL || (process.platform === 'darwin' ? 'mac' : 'windows');
  const dist = path.join(RAIZ, 'dist');
  const dentro = path.join(RAIZ, 'crowd-core', 'manual');
  fs.mkdirSync(dist, { recursive: true });
  fs.mkdirSync(dentro, { recursive: true });
  for (const ed of Object.keys(EDICIONES)) {
    const pdf = path.join(dist, `Manual-Pixel-Crowd-${version}-${EDICIONES[ed].nombre}.pdf`);
    try { fs.rmSync(pdf, { force: true }); } catch (_) {}
    try {
      imprimir(nav, ed, pdf);
    } catch (e) {
      console.warn(`[manual] No se pudo imprimir la edición ${EDICIONES[ed].nombre}: ${e.message}`);
      continue;
    }
    console.log(`[manual] ${path.relative(RAIZ, pdf)} (${Math.round(fs.statSync(pdf).size / 1024)} KB)`);
    if (ed === aqui) fs.copyFileSync(pdf, path.join(dentro, 'Manual-Pixel-Crowd.pdf'));
  }
  if (fs.existsSync(path.join(dentro, 'Manual-Pixel-Crowd.pdf'))) console.log(`[manual] Dentro de la app va la edición para ${EDICIONES[aqui].nombre}.`);
}

main();
