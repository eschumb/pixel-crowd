// App del operador: conexión con el núcleo, estado compartido, navegación y utilidades.
(function () {
  'use strict';
  const FX = window.PCCFX;
  const S = {
    show: null, path: null, modified: false, stat: null, heat: [], notes: [], lists: null,
    video: null, view: 'show', hardware: true,
    clock: 0, // hora del servidor = performance.now() + clock
  };
  const views = {};
  let ws = null, pendingSave = null, lastLocalEdit = -1e9;

  const $ = (sel, el) => (el || document).querySelector(sel);
  const $$ = (sel, el) => Array.from((el || document).querySelectorAll(sel));
  const esc = (s) => String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]);
  const uid = () => Math.random().toString(16).slice(2, 12);
  const serverNow = () => performance.now() + S.clock;

  function send(o) { if (ws && ws.readyState === 1) ws.send(JSON.stringify(o)); }

  /** El show cambió aquí: se manda al núcleo (agrupando cambios seguidos). */
  function edited(opts) {
    lastLocalEdit = performance.now();
    S.modified = true;
    if (window.PCCVenue) window.PCCVenue.invalidate();
    clearTimeout(pendingSave);
    pendingSave = setTimeout(() => { pendingSave = null; send({ cmd: 'setShow', show: S.show }); }, (opts && opts.now) ? 0 : 250);
    renderShowBox();
    if (!(opts && opts.quiet)) refresh('show');
  }

  function toast(text, level) {
    const t = document.createElement('div');
    t.className = 'toast' + (level ? ' t-' + level : '');
    t.textContent = text;
    $('#toasts').append(t);
    setTimeout(() => t.remove(), level === 'error' ? 7000 : 3500);
  }

  function refresh(what) {
    for (const k in views) if (views[k].update) views[k].update(what, k === S.view);
  }

  function onMessage(m) {
    switch (m.t) {
      case 'hello':
        S.show = m.show; S.path = m.path; S.modified = m.modified; S.stat = m.stat; S.notes = m.notes || []; S.hardware = m.hardware;
        S.clock = m.stat.now - performance.now();
        for (const k in views) if (views[k].build && !views[k].built) { views[k].build(); views[k].built = true; }
        renderShowBox();
        refresh('all');
        send({ cmd: 'io.lists' });
        if (window.PCCLic) window.PCCLic.onLic(m.stat.lic);
        break;
      case 'show':
        S.path = m.path; S.modified = m.modified;
        // si estamos editando, lo nuestro manda (el núcleo ya tiene o va a tener lo mismo)
        if (!pendingSave && performance.now() - lastLocalEdit > 1200) { S.show = m.show; refresh('show'); }
        renderShowBox();
        break;
      case 'stat':
        S.stat = m;
        S.clock = S.clock * 0.9 + (m.now - performance.now()) * 0.1;
        renderServerBox();
        refresh('stat');
        if (window.PCCLic) window.PCCLic.onLic(m.lic);
        break;
      case 'lic': if (window.PCCLic) window.PCCLic.onLic(m.lic); break;
      case 'licRespuesta': if (window.PCCLic) window.PCCLic.onRespuesta(m); break;
      case 'heat': S.heat = m.phones; break;
      case 'video': S.video = m; break;
      case 'lists': S.lists = m; refresh('lists'); break;
      case 'note': S.notes.push(m.note); refresh('notes'); break;
      case 'toast': toast(m.text, m.level); break;
      case 'fired': refresh('fired'); break;
      case 'calib': if (window.PCCCalib) window.PCCCalib.onStart(m); break;
    }
  }

  function connect() {
    const k = new URLSearchParams(location.search).get('k') || '';
    ws = new WebSocket((location.protocol === 'https:' ? 'wss://' : 'ws://') + location.host + '/op?k=' + encodeURIComponent(k));
    ws.onopen = () => { $('#offline').hidden = true; };
    ws.onmessage = (e) => onMessage(JSON.parse(e.data));
    ws.onclose = () => { $('#offline').hidden = false; setTimeout(connect, 1000); };
  }

  // ---------------------------------------------------------------- barra lateral
  function renderShowBox() {
    if (!S.show) return;
    const n = $('#showName');
    if (document.activeElement !== n) n.value = S.show.name;
    const file = S.path ? S.path.split(/[\\/]/).pop() : 'Sin guardar en archivo';
    $('#showPath').textContent = file + (S.modified ? ' · cambios sin guardar' : '');
  }

  function renderServerBox() {
    const st = S.stat;
    if (!st) return;
    const u = (st.urls || [])[0];
    $('#serverBox').innerHTML =
      `Servidor <span class="ok">● activo</span><br>` +
      `Público: <b class="mono">${esc(u ? u.url : '—')}</b><br>` +
      `Teléfonos: <b>${st.phones.connected}</b>`;
  }

  function nav(view) {
    S.view = view;
    for (const a of $$('nav#side a[data-view]')) a.classList.toggle('on', a.dataset.view === view);
    for (const v of $$('main .view')) v.hidden = v.id !== 'v-' + view;
    refresh('view');
  }

  // ---------------------------------------------------------------- utilidades de show
  function zoneOf(seatKey, section) {
    const z = S.show.venue.seatZones[seatKey];
    return z != null ? z : section.zone;
  }
  function zoneById(id) { return (S.show.zones || []).find((z) => z.id === id); }
  function cueLabel(c) { return (FX.KINDS.find((k) => k.id === c.effect.kind) || { name: c.effect.kind }).name; }
  function triggerLabel(t) {
    switch (t.kind) {
      case 'timecode': return 'TC ' + (t.value || '—');
      case 'midi': return 'MIDI nota ' + (t.value || '—');
      case 'osc': return 'OSC';
      case 'artnet': return 'Art-Net';
      default: return 'Manual';
    }
  }
  function qrSvg(text) {
    try {
      const q = window.qrcode(0, 'M');
      q.addData(text);
      q.make();
      return q.createSvgTag({ cellSize: 4, margin: 0, scalable: true });
    } catch (_) { return ''; }
  }

  function start() {
    if (window.PCCLic) window.PCCLic.construir();
    for (const a of $$('nav#side a[data-view]')) a.onclick = () => nav(a.dataset.view);
    $('#bManual').onclick = () => send({ cmd: 'manual' });
    $('#showName').oninput = (e) => { S.show.name = e.target.value; edited({ quiet: true }); };
    $('#bNew').onclick = () => { if (!S.modified || confirm('Hay cambios sin guardar. ¿Empezar un show nuevo?')) send({ cmd: 'newShow' }); };
    $('#bOpen').onclick = () => { if (!S.modified || confirm('Hay cambios sin guardar. ¿Abrir otro show?')) send({ cmd: 'open' }); };
    $('#bSave').onclick = (e) => send({ cmd: e.shiftKey ? 'saveAs' : 'save' });

    // atajos: Espacio = GO, Esc = Stop, B = blackout, T = tap
    document.addEventListener('keydown', (e) => {
      const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement.tagName) && document.activeElement.type !== 'range' && document.activeElement.type !== 'checkbox';
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 's') { e.preventDefault(); send({ cmd: e.shiftKey ? 'saveAs' : 'save' }); return; }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'o') { e.preventDefault(); $('#bOpen').click(); return; }
      if (typing) return;
      if (e.code === 'Space') { e.preventDefault(); send({ cmd: 'go' }); }
      else if (e.key === 'Escape') send({ cmd: 'stop' });
      else if (e.key.toLowerCase() === 'b') send({ cmd: 'blackout', on: !(S.stat && S.stat.live.blackout) });
      else if (e.key.toLowerCase() === 't') send({ cmd: 'tap' });
    });
    connect();
  }

  window.PCC = { S, FX, views, send, edited, toast, refresh, nav, start, $, $$, esc, uid, serverNow, zoneOf, zoneById, cueLabel, triggerLabel, qrSvg };
})();
