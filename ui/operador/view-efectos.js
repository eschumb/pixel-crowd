// Pantalla 2: Editor de efectos — biblioteca, vista previa animada y parámetros.
(function () {
  'use strict';
  const { S, FX, send, edited, esc, $, uid } = PCC;
  let canvas, anim;
  let target = 0; // índice del cue que se edita, o -1 = efecto suelto
  let loose = { kind: 'wave', params: { colorA: '#8B7BF2', colorB: '#35D3E2', speed: 1, size: 0.3, direction: 'lr' } };
  let looseZones = [];

  const USES = {
    colorA: ['solid', 'wave', 'pulse', 'radial', 'gradient', 'sparkle', 'sweep', 'breathe', 'strobe', 'candle', 'text'],
    colorB: ['wave', 'pulse', 'radial', 'gradient', 'sparkle', 'sweep', 'breathe', 'strobe', 'text'],
    speed: ['wave', 'radial', 'gradient', 'sparkle', 'sweep', 'rainbow', 'breathe', 'strobe', 'text'],
    size: ['wave', 'radial', 'sparkle', 'sweep', 'rainbow'],
    direction: ['wave', 'gradient', 'sweep', 'rainbow'],
  };
  const DIRS = [['lr', 'Izq → Der'], ['rl', 'Der → Izq'], ['tb', 'Arriba ↓'], ['bt', 'Abajo ↑'], ['center', 'Centro'], ['random', 'Aleatoria']];
  const SIZE_LABEL = { sparkle: 'Densidad', sweep: 'Ancho de la banda', default: 'Tamaño de onda' };

  function cur() {
    const c = target >= 0 ? S.show.cues[target] : null;
    return c ? { effect: c.effect, zones: c.zones, cue: c } : { effect: loose, zones: looseZones, cue: null };
  }
  function changed(rebuild) {
    if (cur().cue) edited({ quiet: true });
    if (rebuild) renderParams(true);
  }

  function build() {
    const v = $('#v-efectos');
    v.innerHTML = `
      <div class="head">
        <h1>Editor de efectos</h1>
        <select id="eTarget" aria-label="Qué se edita"></select>
        <div class="grow"></div>
        <button id="ePreview">Probar en el público</button>
        <button id="eNewCue" class="primary">Guardar como cue nuevo</button>
      </div>
      <div class="cols">
        <section class="glass" style="flex:0 1 230px;min-width:210px"><h3>Biblioteca</h3><div class="lib" id="eLib"></div></section>
        <section class="glass" style="flex:3 1 480px">
          <div class="head"><h2 id="eTitle">Vista previa</h2><div class="grow"></div><span class="dim small mono" id="eClock"></span></div>
          <canvas class="venue" id="eCanvas"></canvas>
          <div class="well" id="eFadeBox"></div>
          <div class="dim small" id="eHint"></div>
        </section>
        <aside class="glass" style="flex:1 1 280px;max-width:340px" id="eParams"></aside>
      </div>`;
    canvas = $('#eCanvas');
    $('#eLib').innerHTML = FX.KINDS.map((k) => `<button data-k="${k.id}"><i></i><span>${esc(k.name)}</span><small>${esc(k.cat)}</small></button>`).join('');
    for (const b of $('#eLib').querySelectorAll('button')) b.onclick = () => {
      const e = cur().effect;
      e.kind = b.dataset.k;
      e.params = e.params || {};
      if (e.kind === 'text' && !e.params.text) e.params.text = 'HOLA';
      if (e.kind === 'candle' && !e.params.colorA) e.params.colorA = '#FF9A3C';
      changed(true);
      renderLib();
    };
    $('#eTarget').onchange = (e) => { target = +e.target.value; renderAll(); };
    $('#ePreview').onclick = () => { const c = cur(); send({ cmd: 'preview', effect: c.effect, zones: c.zones, fade: 0.4 }); PCC.toast('Probando en el público. GO o Stop para volver a la lista.', 'ok'); };
    $('#eNewCue').onclick = () => {
      const c = cur();
      const cues = S.show.cues;
      const last = cues[cues.length - 1];
      const num = last && !isNaN(parseFloat(last.number)) ? String(Math.floor(parseFloat(last.number)) + 1) : String(cues.length + 1);
      const name = (FX.KINDS.find((k) => k.id === c.effect.kind) || {}).name || 'Efecto';
      cues.push({ id: uid(), number: num, name, effect: JSON.parse(JSON.stringify(c.effect)), fade: 1, trigger: { kind: 'manual', value: '' }, zones: c.zones.slice(), follow: null });
      target = cues.length - 1;
      edited();
      renderAll();
      PCC.toast(`Cue ${num} creado`, 'ok');
    };
    anim = PCCVenue.loop(() => {
      const c = cur();
      PCCVenue.draw(canvas, { mode: 'effect', effect: c.effect, zones: c.zones });
      $('#eClock').textContent = 't = ' + (PCC.serverNow() / 1000).toFixed(2) + ' s';
    });
  }

  function renderTargets() {
    const sel = $('#eTarget');
    if (document.activeElement === sel) return;
    if (target >= S.show.cues.length) target = S.show.cues.length - 1;
    sel.innerHTML = `<option value="-1">Efecto suelto (sin cue)</option>` + S.show.cues.map((c, i) => `<option value="${i}" ${i === target ? 'selected' : ''}>Cue ${esc(c.number)} · ${esc(c.name)}</option>`).join('');
    sel.value = String(target);
  }

  function renderLib() {
    const k = cur().effect.kind;
    for (const b of $('#eLib').querySelectorAll('button')) b.classList.toggle('on', b.dataset.k === k);
    $('#eTitle').textContent = 'Vista previa · ' + ((FX.KINDS.find((x) => x.id === k) || {}).name || k);
    $('#eHint').textContent = k === 'video' ? 'Cada teléfono recibe el color de su lugar desde la entrada NDI (Interacción y conexiones).' : k === 'pulse' ? 'Va al BPM del show: usa Tap BPM en Show en vivo o /crowd/bpm por OSC.' : k === 'zones' ? 'Cada teléfono toma el color de su zona (Mapa del venue).' : '';
  }

  function swatches(key, value) {
    const pal = S.show.palette && S.show.palette.length ? S.show.palette : ['#64C4FF', '#35D3E2', '#2FD696', '#8B7BF2', '#E0A030', '#E0574C', '#FFFFFF', '#000000'];
    const up = String(value || '').toUpperCase();
    return `<div class="swatches">${pal.map((c) => `<button data-${key}="${c}" aria-label="${c}" style="background:${c}" class="${c.toUpperCase() === up ? 'on' : ''}"></button>`).join('')}<input type="color" data-${key}c value="${esc(value || '#000000')}" aria-label="Otro color"></div>`;
  }

  function renderParams(force) {
    const box = $('#eParams');
    if (!force && box.contains(document.activeElement)) return;
    const c = cur();
    const e = c.effect;
    const p = (e.params = e.params || {});
    const has = (k) => USES[k].includes(e.kind);
    const sizeLabel = SIZE_LABEL[e.kind] || SIZE_LABEL.default;
    box.innerHTML = `
      <h2>Parámetros</h2>
      ${has('colorA') ? `<label class="f">Color A${swatches('a', p.colorA)}</label>` : ''}
      ${has('colorB') ? `<label class="f">Color B${swatches('b', p.colorB)}</label>` : ''}
      ${has('speed') ? `<label class="f"><span>Velocidad · <b id="vSpeed">${(p.speed == null ? 1 : +p.speed).toFixed(2)}</b></span><input type="range" id="pSpeed" min="0" max="4" step="0.05" value="${p.speed == null ? 1 : p.speed}"></label>` : ''}
      ${has('size') ? `<label class="f"><span>${sizeLabel} · <b id="vSize">${Math.round((p.size == null ? 0.3 : p.size) * 100)} %</b></span><input type="range" id="pSize" min="0.02" max="1" step="0.01" value="${p.size == null ? 0.3 : p.size}"></label>` : ''}
      ${has('direction') ? `<div class="f"><span class="dim small">Dirección</span><div class="grid3" style="margin-top:5px">${DIRS.map(([d, l]) => `<button data-dir="${d}" class="${(p.direction || 'lr') === d ? 'on' : ''}">${l}</button>`).join('')}</div></div>` : ''}
      ${e.kind === 'text' ? `<label class="f">Texto<input id="pText" maxlength="60" value="${esc(p.text || '')}"></label><div class="dim small">Velocidad 0 = texto fijo centrado.</div>` : ''}
      ${e.kind === 'image' ? `<label class="f">Imagen o logo (PNG, JPG)<input type="file" id="pImage" accept="image/*"></label><div class="dim small">${p.image ? `Cargada: ${p.image.w}×${p.image.h} pixeles de público` : 'Se reduce a la forma del venue.'}</div>` : ''}
      ${e.kind === 'pulse' ? `<label class="c"><input type="checkbox" id="pVib" ${p.vibrate ? 'checked' : ''}> Vibrar en cada golpe</label>` : ''}
      <div class="f"><span class="dim small">Zonas</span><div class="chips" style="margin-top:5px"><button data-zone="" class="${c.zones.length ? '' : 'on'}">Todas</button>${S.show.zones.map((z) => `<button data-zone="${esc(z.id)}" class="${c.zones.includes(z.id) ? 'on' : ''}"><i style="display:inline-block;width:9px;height:9px;border-radius:3px;background:${esc(z.color)};margin-right:5px"></i>${esc(z.name)}</button>`).join('')}</div></div>`;

    for (const b of box.querySelectorAll('[data-a]')) b.onclick = () => { p.colorA = b.dataset.a; changed(true); };
    for (const b of box.querySelectorAll('[data-b]')) b.onclick = () => { p.colorB = b.dataset.b; changed(true); };
    const ca = box.querySelector('[data-ac]'); if (ca) ca.oninput = () => { p.colorA = ca.value.toUpperCase(); changed(); };
    const cb = box.querySelector('[data-bc]'); if (cb) cb.oninput = () => { p.colorB = cb.value.toUpperCase(); changed(); };
    const sp = $('#pSpeed'); if (sp) sp.oninput = () => { p.speed = +sp.value; $('#vSpeed').textContent = p.speed.toFixed(2); changed(); };
    const sz = $('#pSize'); if (sz) sz.oninput = () => { p.size = +sz.value; $('#vSize').textContent = Math.round(p.size * 100) + ' %'; changed(); };
    for (const b of box.querySelectorAll('[data-dir]')) b.onclick = () => { p.direction = b.dataset.dir; changed(true); };
    const tx = $('#pText'); if (tx) tx.oninput = () => { p.text = tx.value; changed(); };
    const vb = $('#pVib'); if (vb) vb.onchange = () => { p.vibrate = vb.checked; changed(); };
    const im = $('#pImage'); if (im) im.onchange = () => loadImage(im.files[0], p);
    for (const b of box.querySelectorAll('[data-zone]')) b.onclick = () => {
      const z = b.dataset.zone;
      const zs = c.cue ? c.cue.zones : looseZones;
      if (!z) zs.length = 0;
      else { const i = zs.indexOf(z); if (i >= 0) zs.splice(i, 1); else zs.push(z); }
      changed(true);
    };
    renderFade();
  }

  function renderFade() {
    const c = cur();
    const box = $('#eFadeBox');
    if (box.contains(document.activeElement)) return;
    if (!c.cue) { box.innerHTML = '<span class="dim small">Efecto suelto: pruébalo en el público o guárdalo como cue.</span>'; return; }
    box.innerHTML = `<div style="display:flex;gap:14px;align-items:center;flex-wrap:wrap">
      <span class="dim small">Cue ${esc(c.cue.number)}</span>
      <label class="f" style="flex:1;min-width:200px"><span>Fundido de entrada · <b id="vFade">${(+c.cue.fade).toFixed(1)} s</b></span><input type="range" id="pFade" min="0" max="10" step="0.1" value="${c.cue.fade}"></label>
      <span class="dim small">${esc(PCC.triggerLabel(c.cue.trigger))}${c.cue.follow != null ? ' · sigue a los ' + c.cue.follow + ' s' : ''}</span></div>`;
    $('#pFade').oninput = (e) => { c.cue.fade = +e.target.value; $('#vFade').textContent = c.cue.fade.toFixed(1) + ' s'; changed(); };
  }

  function loadImage(file, p) {
    if (!file) return;
    const img = new Image();
    img.onload = () => {
      const w = 64, h = 32;
      const cv = document.createElement('canvas');
      cv.width = w; cv.height = h;
      const ctx = cv.getContext('2d');
      ctx.fillStyle = '#000'; ctx.fillRect(0, 0, w, h);
      const k = Math.min(w / img.width, h / img.height);
      ctx.drawImage(img, (w - img.width * k) / 2, (h - img.height * k) / 2, img.width * k, img.height * k);
      const d = ctx.getImageData(0, 0, w, h).data;
      let bin = '';
      for (let i = 0; i < w * h; i++) bin += String.fromCharCode(d[i * 4], d[i * 4 + 1], d[i * 4 + 2]);
      p.image = { w, h, data: btoa(bin) };
      URL.revokeObjectURL(img.src);
      changed(true);
    };
    img.src = URL.createObjectURL(file);
  }

  function renderAll() { renderTargets(); renderLib(); renderParams(true); }

  PCC.views.efectos = {
    build,
    edit(i) { target = i; if (this.built) renderAll(); },
    update(what, visible) {
      if (!S.show || !$('#eLib')) return;
      if (visible) anim.start(); else anim.stop();
      if (what === 'show' || what === 'all' || what === 'view') { renderTargets(); renderLib(); renderParams(false); }
    },
  };
})();
