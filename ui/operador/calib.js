// Calibración por cámara: cada teléfono parpadea su código (destello, pausa y 12 bits) y la cámara de
// esta computadora encuentra dónde está cada uno. El rectángulo marca qué parte de la imagen es el venue.
(function () {
  'use strict';
  const { send, $, esc } = PCC;
  const W = 192, H = 108; // resolución de análisis
  let modal, video, overlay, stream = null, roi = { x: 0.05, y: 0.05, w: 0.9, h: 0.9 }, frames = [], session = null, found = [], dragging = null;

  function open() {
    if (!modal) build();
    modal.hidden = false;
    startCam();
  }

  function build() {
    modal = document.createElement('div');
    modal.className = 'modal';
    modal.hidden = true;
    modal.innerHTML = `<div class="glass">
      <div class="head"><h2>Calibración por cámara</h2><div class="grow"></div><select id="camSel" aria-label="Cámara"></select><button id="camClose">Cerrar</button></div>
      <div class="dim small">1) Apunta la cámara al público desde el escenario. 2) Arrastra un rectángulo que cubra todo el público. 3) Pide al público que levante el teléfono con la pantalla hacia el escenario y oprime «Calibrar».</div>
      <div class="camwrap"><video id="camVideo" autoplay muted playsinline></video><canvas class="overlay" id="camOverlay"></canvas></div>
      <div style="display:flex;gap:10px;align-items:center;flex-wrap:wrap"><label class="c"><input type="checkbox" id="camFlip" checked> La cámara está en el escenario mirando al público</label><button id="camGo" class="primary">Calibrar</button><button id="camSend" disabled>Asignar lugares</button><span id="camState" class="dim"></span></div>
    </div>`;
    document.body.append(modal);
    video = $('#camVideo');
    overlay = $('#camOverlay');
    $('#camClose').onclick = close;
    $('#camGo').onclick = () => { found = []; $('#camSend').disabled = true; $('#camState').textContent = 'Preparando…'; send({ cmd: 'calib.start' }); };
    $('#camSend').onclick = () => { send({ cmd: 'calib.assign', items: found.map((f) => ({ code: f.code, x: f.vx, y: f.vy })) }); $('#camSend').disabled = true; };
    $('#camSel').onchange = () => startCam($('#camSel').value);
    overlay.addEventListener('mousedown', (e) => {
      const p = pos(e);
      dragging = { sx: p.x, sy: p.y };
      roi = { x: p.x, y: p.y, w: 0.001, h: 0.001 };
    });
    window.addEventListener('mousemove', (e) => {
      if (!dragging || modal.hidden) return;
      const p = pos(e);
      roi = { x: Math.min(dragging.sx, p.x), y: Math.min(dragging.sy, p.y), w: Math.max(0.02, Math.abs(p.x - dragging.sx)), h: Math.max(0.02, Math.abs(p.y - dragging.sy)) };
    });
    window.addEventListener('mouseup', () => (dragging = null));
    requestAnimationFrame(drawOverlay);
  }

  function pos(e) {
    const r = overlay.getBoundingClientRect();
    return { x: Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)), y: Math.min(1, Math.max(0, (e.clientY - r.top) / r.height)) };
  }

  async function startCam(deviceId) {
    stopCam();
    try {
      stream = await navigator.mediaDevices.getUserMedia({ video: deviceId ? { deviceId: { exact: deviceId } } : { width: 1280, height: 720 } });
      video.srcObject = stream;
      const devs = (await navigator.mediaDevices.enumerateDevices()).filter((d) => d.kind === 'videoinput');
      const cur = stream.getVideoTracks()[0].getSettings().deviceId;
      $('#camSel').innerHTML = devs.map((d, i) => `<option value="${esc(d.deviceId)}" ${d.deviceId === cur ? 'selected' : ''}>${esc(d.label || 'Cámara ' + (i + 1))}</option>`).join('');
      $('#camState').textContent = '';
    } catch (err) {
      $('#camState').textContent = 'No se pudo abrir la cámara: ' + err.message;
    }
  }
  function stopCam() { if (stream) { stream.getTracks().forEach((t) => t.stop()); stream = null; } }
  function close() { modal.hidden = true; stopCam(); session = null; }

  // captura de cuadros en gris a baja resolución
  const grab = document.createElement('canvas');
  grab.width = W; grab.height = H;
  const gctx = grab.getContext('2d', { willReadFrequently: true });
  function capture() {
    if (!session) return;
    const t = PCC.serverNow();
    if (t > session.end) { analyze(); return; }
    if (video.readyState >= 2) {
      gctx.drawImage(video, 0, 0, W, H);
      const d = gctx.getImageData(0, 0, W, H).data;
      const g = new Uint8Array(W * H);
      for (let i = 0; i < W * H; i++) g[i] = (d[i * 4] * 3 + d[i * 4 + 1] * 6 + d[i * 4 + 2]) / 10;
      frames.push({ t, g });
    }
    requestAnimationFrame(capture);
  }

  function onStart(m) {
    if (!modal || modal.hidden) return;
    session = { at: m.at, bit: m.bit, sync: m.sync, gap: m.gap, end: m.at + m.sync + m.gap + 12 * m.bit + 300 };
    frames = [];
    $('#camState').textContent = 'Calibrando… que no se mueva nadie';
    requestAnimationFrame(capture);
  }

  // promedio de los cuadros entre dos tiempos (tomando la parte central del intervalo)
  function avg(t0, t1) {
    const a = new Float32Array(W * H);
    let n = 0;
    for (const f of frames) if (f.t >= t0 && f.t <= t1) { for (let i = 0; i < a.length; i++) a[i] += f.g[i]; n++; }
    if (n) for (let i = 0; i < a.length; i++) a[i] /= n;
    return n ? a : null;
  }

  function analyze() {
    const s = session;
    session = null;
    const syncA = avg(s.at + s.sync * 0.25, s.at + s.sync * 0.85);
    const dark = avg(s.at + s.sync + s.gap * 0.3, s.at + s.sync + s.gap * 0.85);
    if (!syncA || !dark) { $('#camState').textContent = 'La cámara no capturó suficientes cuadros. Intenta otra vez.'; return; }
    // pixeles que se encendieron en el destello
    const mask = new Uint8Array(W * H);
    for (let i = 0; i < mask.length; i++) mask[i] = syncA[i] - dark[i] > 45 ? 1 : 0;
    // manchas conectadas
    const label = new Int32Array(W * H).fill(-1);
    const blobs = [];
    for (let i = 0; i < mask.length; i++) {
      if (!mask[i] || label[i] >= 0) continue;
      const px = [];
      const stack = [i];
      label[i] = blobs.length;
      while (stack.length) {
        const j = stack.pop();
        px.push(j);
        const x = j % W, y = (j / W) | 0;
        for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
          const nx = x + dx, ny = y + dy;
          if (nx < 0 || ny < 0 || nx >= W || ny >= H) continue;
          const k = ny * W + nx;
          if (mask[k] && label[k] < 0) { label[k] = blobs.length; stack.push(k); }
        }
      }
      if (px.length >= 1 && px.length < 400) blobs.push(px);
    }
    // cada mancha: sus 12 bits
    const bits = [];
    for (let b = 0; b < 12; b++) {
      const t0 = s.at + s.sync + s.gap + b * s.bit;
      bits.push(avg(t0 + s.bit * 0.3, t0 + s.bit * 0.75));
    }
    found = [];
    for (const px of blobs) {
      const mean = (a) => px.reduce((acc, j) => acc + a[j], 0) / px.length;
      const on = mean(syncA), off = mean(dark), th = (on + off) / 2;
      let code = 0, ok = true;
      for (const a of bits) { if (!a) { ok = false; break; } code = (code << 1) | (mean(a) > th ? 1 : 0); }
      if (!ok || code === 0) continue;
      let cx = 0, cy = 0;
      for (const j of px) { cx += j % W; cy += (j / W) | 0; }
      cx = (cx / px.length + 0.5) / W; cy = (cy / px.length + 0.5) / H;
      let vx = (cx - roi.x) / roi.w, vy = (cy - roi.y) / roi.h;
      if (vx < 0 || vx > 1 || vy < 0 || vy > 1) continue;
      // vista desde el escenario: lo cercano sale abajo y la izquierda del público sale a la derecha
      if ($('#camFlip').checked) { vx = 1 - vx; vy = 1 - vy; }
      found.push({ code, cx, cy, vx, vy });
    }
    // un código repetido: se queda la mancha más grande (la primera)
    const seen = new Set();
    found = found.filter((f) => (seen.has(f.code) ? false : seen.add(f.code)));
    $('#camState').textContent = `${blobs.length} destellos vistos · ${found.length} teléfonos identificados`;
    $('#camSend').disabled = !found.length;
  }

  function drawOverlay() {
    requestAnimationFrame(drawOverlay);
    if (!modal || modal.hidden) return;
    const r = overlay.getBoundingClientRect();
    if (overlay.width !== Math.round(r.width) || overlay.height !== Math.round(r.height)) { overlay.width = Math.round(r.width); overlay.height = Math.round(r.height); }
    const c = overlay.getContext('2d');
    c.clearRect(0, 0, overlay.width, overlay.height);
    c.strokeStyle = 'rgba(100,196,255,0.95)';
    c.lineWidth = 2;
    c.setLineDash([8, 5]);
    c.strokeRect(roi.x * overlay.width, roi.y * overlay.height, roi.w * overlay.width, roi.h * overlay.height);
    c.setLineDash([]);
    c.fillStyle = 'rgba(100,196,255,0.95)';
    c.font = '600 12px sans-serif';
    const flip = $('#camFlip') && $('#camFlip').checked;
    c.fillText(flip ? 'ÚLTIMAS FILAS' : 'LADO DEL ESCENARIO', roi.x * overlay.width + 6, roi.y * overlay.height + 16);
    for (const f of found) {
      c.fillStyle = '#2FD696';
      c.beginPath(); c.arc(f.cx * overlay.width, f.cy * overlay.height, 4, 0, Math.PI * 2); c.fill();
    }
  }

  window.PCCCalib = { open, onStart };
})();
