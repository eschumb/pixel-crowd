// Pantalla 3: Mapa del venue — secciones de butacas, mesas, zonas, cómo se ubica cada teléfono y QR.
(function () {
  'use strict';
  const { S, send, edited, esc, $, uid } = PCC;
  let canvas, anim, tool = 'select', paintZone = null, selSection = null, selTable = null, selSeat = null, drag = null;

  const MODES = [
    ['butaca', 'Fila y butaca', 'El público escribe su lugar o escanea el QR de su butaca'],
    ['mesa', 'Mesa (bodas)', 'Un QR por mesa; cada mesa es un grupo'],
    ['zona', 'Solo zona', 'Elige su zona al entrar; efectos por bloques'],
    ['camara', 'Calibración por cámara', 'Cada teléfono parpadea un código y la cámara lo ubica'],
  ];
  const COLORS = ['#35D3E2', '#8B7BF2', '#E0A030', '#2FD696', '#64C4FF', '#E0574C', '#FF7AC6', '#FFFFFF'];

  function build() {
    const v = $('#v-venue');
    v.innerHTML = `
      <div class="head">
        <h1>Mapa del venue</h1>
        <input id="vName" aria-label="Nombre del venue" style="width:180px">
        <span class="sub" id="vCount"></span>
        <div class="grow"></div>
        <div class="seg" role="group" aria-label="Herramienta">
          <button data-t="select" class="on">Seleccionar</button><button data-t="paint">Pintar zona</button>
        </div>
        <button id="addSection">+ Sección de butacas</button>
        <button id="addTable">+ Mesa</button>
      </div>
      <div class="cols">
        <section class="glass" style="flex:3 1 560px">
          <canvas class="venue" id="vCanvas" style="cursor:pointer"></canvas>
          <div class="well small" id="vInfo">Clic en una sección o mesa para editarla. Con «Pintar zona», arrastra sobre las butacas.</div>
          <div id="vEdit"></div>
        </section>
        <aside style="flex:1 1 300px;max-width:360px;display:flex;flex-direction:column;gap:14px">
          <section class="glass"><div class="head"><h2>Zonas</h2><div class="grow"></div><button id="addZone">+ Nueva zona</button></div><div id="zoneList"></div></section>
          <section class="glass"><h2>Cómo se ubica cada teléfono</h2><div class="modes" id="modes"></div><button id="calibBtn">Calibrar con cámara…</button></section>
          <section class="glass">
            <h2>QR de acceso</h2>
            <div class="qrbox"><div class="qr" id="qr" role="img" aria-label="Código QR para el público"></div>
              <div style="display:flex;flex-direction:column;gap:8px;min-width:0">
                <div class="mono small" id="qrUrl" style="word-break:break-all"></div>
                <select id="qrIp" aria-label="Red del QR"></select>
                <button id="qrPrint">QR por lugar (imprimir)</button>
              </div></div>
            <div class="dim small">Los teléfonos deben estar en la misma red (wifi) que esta computadora.</div>
          </section>
        </aside>
      </div>`;
    canvas = $('#vCanvas');
    for (const b of v.querySelectorAll('.seg button')) b.onclick = () => { tool = b.dataset.t; for (const x of v.querySelectorAll('.seg button')) x.classList.toggle('on', x === b); if (tool === 'paint' && !paintZone && S.show.zones[0]) paintZone = S.show.zones[0].id; renderZones(true); };
    $('#vName').oninput = (e) => { S.show.venue.name = e.target.value; edited({ quiet: true }); };
    $('#addSection').onclick = () => {
      const s = { id: uid(), name: 'Sección ' + (S.show.venue.sections.length + 1), x: 0.35, y: 0.2, w: 0.3, h: 0.5, rows: 8, cols: 10, firstSeat: 1, zone: S.show.zones[0] ? S.show.zones[0].id : '' };
      S.show.venue.sections.push(s); selSection = s.id; selTable = null; edited(); renderEdit(true);
    };
    $('#addTable').onclick = () => {
      const t = { id: uid(), name: 'Mesa ' + (S.show.venue.tables.length + 1), x: 0.5, y: 0.55, zone: S.show.zones[0] ? S.show.zones[0].id : '' };
      S.show.venue.tables.push(t); selTable = t.id; selSection = null; edited(); renderEdit(true);
    };
    $('#addZone').onclick = () => {
      const z = { id: uid(), name: 'Zona ' + (S.show.zones.length + 1), color: COLORS[S.show.zones.length % COLORS.length] };
      S.show.zones.push(z); paintZone = z.id; edited(); renderZones(true);
    };
    $('#calibBtn').onclick = () => window.PCCCalib && window.PCCCalib.open();
    $('#qrIp').onchange = (e) => { S.show.io.interfaceIp = e.target.value; edited({ quiet: true }); };
    $('#qrPrint').onclick = printQr;

    canvas.addEventListener('mousedown', (ev) => {
      const h = PCCVenue.hit(canvas, ev);
      if (!h) return;
      if (tool === 'paint') { drag = { paint: true }; paint(h); return; }
      if (h.place && h.place.table) { selTable = h.place.table.id; selSection = null; selSeat = null; drag = { table: h.place.table, ox: h.x - h.place.table.x, oy: h.y - h.place.table.y }; }
      else if (h.section) { selSection = h.section.id; selTable = null; selSeat = h.place && h.place.sec ? h.place.key : null; drag = { section: h.section, ox: h.x - h.section.x, oy: h.y - h.section.y, moved: false }; }
      else { selSection = selTable = selSeat = null; }
      renderEdit(true);
      showInfo(h);
    });
    window.addEventListener('mousemove', (ev) => {
      if (!drag) return;
      const h = PCCVenue.hit(canvas, ev);
      if (drag.paint) { paint(h); return; }
      const cl = (v, max) => Math.max(0, Math.min(max, v));
      if (drag.section) { const s = drag.section; s.x = +cl(h.x - drag.ox, 1 - s.w).toFixed(3); s.y = +cl(h.y - drag.oy, 1 - s.h).toFixed(3); drag.moved = true; PCCVenue.invalidate(); }
      if (drag.table) { drag.table.x = +cl(h.x - drag.ox, 1).toFixed(3); drag.table.y = +cl(h.y - drag.oy, 1).toFixed(3); drag.moved = true; PCCVenue.invalidate(); }
    });
    window.addEventListener('mouseup', () => { if (drag && (drag.moved || drag.paint)) { edited({ quiet: true }); renderZones(true); renderEdit(true); } drag = null; });
    anim = PCCVenue.loop(() => PCCVenue.draw(canvas, { mode: 'zones', selSection, selTable, selected: selSeat, paintZone: tool === 'paint' ? paintZone : null }));
  }

  function paint(h) {
    if (!h || !h.place || !h.place.sec || !paintZone) return;
    if (S.show.venue.seatZones[h.place.key] !== paintZone) {
      S.show.venue.seatZones[h.place.key] = paintZone;
      PCCVenue.invalidate();
    }
  }

  function showInfo(h) {
    const p = h.place;
    let t = 'Clic en una sección o mesa para editarla. Con «Pintar zona», arrastra sobre las butacas.';
    if (p && p.sec) {
      const z = PCC.zoneById(p.zone);
      const rowL = rowLabel(p.r);
      const ph = (S.heat || []).filter((x) => Math.abs(x[0] - p.x) < 0.004 && Math.abs(x[1] - p.y) < 0.004)[0];
      t = `<b>${esc(p.sec.name)} · Fila ${rowL} · Butaca ${p.sec.firstSeat + p.c}</b> · Zona ${esc(z ? z.name : '—')} · x ${p.x.toFixed(2)} · y ${p.y.toFixed(2)} · ${ph ? `Teléfono conectado · ${ph[2]} ms` : 'sin teléfono'}`;
    } else if (p && p.table) t = `<b>${esc(p.table.name)}</b> · Zona ${esc(PCC.zoneById(p.zone)?.name || '—')}`;
    $('#vInfo').innerHTML = t;
  }

  function rowLabel(r) { let n = r, s = ''; for (;;) { s = String.fromCharCode(65 + (n % 26)) + s; if (n < 26) break; n = Math.floor(n / 26) - 1; } return s; }

  function zoneOptions(sel) { return `<option value="">—</option>` + S.show.zones.map((z) => `<option value="${esc(z.id)}" ${z.id === sel ? 'selected' : ''}>${esc(z.name)}</option>`).join(''); }

  function renderEdit(force) {
    const box = $('#vEdit');
    if (!force && box.contains(document.activeElement)) return;
    const s = S.show.venue.sections.find((x) => x.id === selSection);
    const t = S.show.venue.tables.find((x) => x.id === selTable);
    if (s) {
      box.innerHTML = `<div class="well" style="display:flex;flex-direction:column;gap:10px">
        <div class="grid4">
          <label class="f">Nombre<input data-k="name" value="${esc(s.name)}"></label>
          <label class="f">Filas<input data-k="rows" type="number" min="1" max="80" value="${s.rows}"></label>
          <label class="f">Butacas por fila<input data-k="cols" type="number" min="1" max="120" value="${s.cols}"></label>
          <label class="f">Primera butaca<input data-k="firstSeat" type="number" min="0" value="${s.firstSeat}"></label>
          <label class="f">Zona base<select data-k="zone">${zoneOptions(s.zone)}</select></label>
          <label class="f">Ancho<input data-k="w" type="range" min="0.05" max="1" step="0.01" value="${s.w}"></label>
          <label class="f">Alto<input data-k="h" type="range" min="0.05" max="0.9" step="0.01" value="${s.h}"></label>
          <div style="display:flex;align-items:end;gap:6px"><button id="secClear" title="Quitar las zonas pintadas a mano">Zona base a todas</button><button id="secDel" class="danger">Borrar</button></div>
        </div>
        <div class="dim small">Arrastra la sección en el mapa para moverla.</div></div>`;
      for (const el of box.querySelectorAll('[data-k]')) el.oninput = () => {
        const k = el.dataset.k;
        s[k] = el.type === 'number' || el.type === 'range' ? Math.max(k === 'firstSeat' ? 0 : 0.01, +el.value) : el.value;
        if (k === 'rows' || k === 'cols' || k === 'firstSeat') s[k] = Math.round(s[k]);
        if (k === 'w') s.x = Math.min(s.x, 1 - s.w);
        if (k === 'h') s.y = Math.min(s.y, 1 - s.h);
        edited({ quiet: true }); renderZones(true); renderCount();
      };
      $('#secDel').onclick = () => { if (!confirm(`¿Borrar la sección «${s.name}»?`)) return; S.show.venue.sections = S.show.venue.sections.filter((x) => x !== s); for (const k of Object.keys(S.show.venue.seatZones)) if (k.startsWith(s.id + ':')) delete S.show.venue.seatZones[k]; selSection = null; edited(); renderEdit(true); };
      $('#secClear').onclick = () => { for (const k of Object.keys(S.show.venue.seatZones)) if (k.startsWith(s.id + ':')) delete S.show.venue.seatZones[k]; edited(); renderZones(true); };
    } else if (t) {
      box.innerHTML = `<div class="well grid4">
        <label class="f">Nombre<input data-k="name" value="${esc(t.name)}"></label>
        <label class="f">Zona<select data-k="zone">${zoneOptions(t.zone)}</select></label>
        <div></div><div style="display:flex;align-items:end"><button id="tabDel" class="danger">Borrar mesa</button></div></div>`;
      for (const el of box.querySelectorAll('[data-k]')) el.oninput = () => { t[el.dataset.k] = el.value; edited({ quiet: true }); };
      $('#tabDel').onclick = () => { S.show.venue.tables = S.show.venue.tables.filter((x) => x !== t); selTable = null; edited(); renderEdit(true); };
    } else box.innerHTML = '';
  }

  function seatCounts() {
    const n = {};
    for (const p of PCCVenue.places(S.show)) n[p.zone] = (n[p.zone] || 0) + 1;
    return n;
  }

  function renderZones(force) {
    const box = $('#zoneList');
    if (!force && box.contains(document.activeElement)) return;
    const n = seatCounts();
    box.innerHTML = S.show.zones.map((z) => `<div class="zrow ${tool === 'paint' && paintZone === z.id ? 'on' : ''}" data-z="${esc(z.id)}">
      <input type="color" value="${esc(z.color)}" aria-label="Color de ${esc(z.name)}">
      <input type="text" value="${esc(z.name)}" aria-label="Nombre de la zona">
      <span class="count">${(n[z.id] || 0).toLocaleString('es-MX')}</span>
      <button class="ghost" data-del title="Borrar zona" aria-label="Borrar zona">✕</button></div>`).join('') +
      `<div class="dim small" style="margin-top:6px">${tool === 'paint' ? 'Elige una zona y arrastra sobre las butacas.' : 'Usa «Pintar zona» para asignar butacas.'}</div>`;
    for (const row of box.querySelectorAll('.zrow')) {
      const z = PCC.zoneById(row.dataset.z);
      row.onclick = (e) => { if (e.target.tagName === 'INPUT' || e.target.dataset.del != null) return; paintZone = z.id; if (tool !== 'paint') $('#v-venue .seg button[data-t=paint]').click(); else renderZones(true); };
      row.querySelector('input[type=color]').oninput = (e) => { z.color = e.target.value.toUpperCase(); edited({ quiet: true }); };
      row.querySelector('input[type=text]').oninput = (e) => { z.name = e.target.value; edited({ quiet: true }); };
      row.querySelector('[data-del]').onclick = () => {
        if (S.show.zones.length <= 1) return PCC.toast('Debe quedar al menos una zona', 'error');
        if (!confirm(`¿Borrar la zona «${z.name}»? Sus butacas pasan a la zona base de su sección.`)) return;
        S.show.zones = S.show.zones.filter((x) => x !== z);
        for (const k of Object.keys(S.show.venue.seatZones)) if (S.show.venue.seatZones[k] === z.id) delete S.show.venue.seatZones[k];
        for (const c of S.show.cues) c.zones = c.zones.filter((x) => x !== z.id);
        if (paintZone === z.id) paintZone = S.show.zones[0].id;
        edited(); renderZones(true);
      };
    }
  }

  function renderModes() {
    const m = S.show.venue.mode;
    $('#modes').innerHTML = MODES.map(([id, n, d]) => `<button data-m="${id}" class="${m === id ? 'on' : ''}">${n}<small>${d}</small></button>`).join('');
    for (const b of $('#modes').querySelectorAll('button')) b.onclick = () => { S.show.venue.mode = b.dataset.m; edited(); renderModes(); };
  }

  function renderCount() {
    const secs = S.show.venue.sections.reduce((a, s) => a + s.rows * s.cols, 0);
    $('#vCount').textContent = `${secs.toLocaleString('es-MX')} butacas · ${S.show.venue.tables.length} mesas`;
  }

  let lastUrl = '';
  function renderQr() {
    const st = S.stat;
    if (!st) return;
    const urls = st.urls || [];
    const u = urls[0];
    const sel = $('#qrIp');
    if (document.activeElement !== sel) sel.innerHTML = urls.map((x) => `<option value="${esc(x.ip)}" ${x === u ? 'selected' : ''}>${esc(x.name)} · ${esc(x.ip)}</option>`).join('');
    if (u && u.url !== lastUrl) { lastUrl = u.url; $('#qr').innerHTML = PCC.qrSvg(u.url); $('#qrUrl').textContent = u.url; }
  }

  // Hoja para imprimir: un QR por butaca, mesa o zona (según el modo)
  function printQr() {
    const u = (S.stat && S.stat.urls[0]) || null;
    if (!u) return;
    const items = [];
    const mode = S.show.venue.mode;
    if (mode === 'mesa') for (const t of S.show.venue.tables) items.push([t.name, u.url + '?m=' + encodeURIComponent(t.id)]);
    else if (mode === 'zona' || mode === 'camara') for (const z of S.show.zones) items.push([z.name, u.url + '?z=' + encodeURIComponent(z.id)]);
    else for (const s of S.show.venue.sections) for (let r = 0; r < s.rows; r++) for (let c = 0; c < s.cols; c++) items.push([`${s.name} · Fila ${rowLabel(r)} · Butaca ${s.firstSeat + c}`, `${u.url}?b=${encodeURIComponent(s.id + ':' + r + ':' + c)}`]);
    if (!items.length) return PCC.toast('No hay lugares para imprimir', 'error');
    const cells = items.map(([l, url]) => `<div class="c"><div class="q">${PCC.qrSvg(url)}</div><div class="l">${esc(l)}</div><div class="s">Escanéame y sé parte del show</div></div>`).join('');
    const html = `<!doctype html><html lang="es"><meta charset="utf-8"><title>QR · ${esc(S.show.name)}</title><style>
      body{font-family:-apple-system,'Segoe UI',Roboto,sans-serif;margin:0}
      .g{display:grid;grid-template-columns:repeat(4,1fr);gap:0}
      .c{border:1px dashed #bbb;padding:5mm;text-align:center;break-inside:avoid;page-break-inside:avoid}
      .q svg{width:32mm;height:32mm}.l{font-weight:700;font-size:10pt;margin-top:2mm}.s{font-size:8pt;color:#555}
      @page{margin:8mm}</style><body><div class="g">${cells}</div><script>window.onload=()=>setTimeout(()=>print(),300)<\/script></body></html>`;
    send({ cmd: 'export.html', name: 'QR-' + S.show.name + '.html', html });
  }

  PCC.views.venue = {
    build,
    update(what, visible) {
      if (!S.show || !$('#zoneList')) return;
      if (visible) anim.start(); else anim.stop();
      if (what === 'show' || what === 'all' || what === 'view') {
        if (document.activeElement !== $('#vName')) $('#vName').value = S.show.venue.name;
        renderZones(false); renderModes(); renderEdit(false); renderCount();
      }
      if ((what === 'stat' || what === 'all') && visible) renderQr();
      if (what === 'view' && visible) { lastUrl = ''; renderQr(); }
    },
  };
})();
