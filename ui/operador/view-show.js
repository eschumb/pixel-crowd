// Pantalla 1: Show en vivo — GO, vista previa del público, salud de la red y lista de cues.
(function () {
  'use strict';
  const { S, FX, send, edited, esc, $, uid } = PCC;
  let canvas, anim, sel = 0, mode = 'live';

  function build() {
    const v = $('#v-show');
    v.innerHTML = `
      <div class="glass transport">
        <button class="go" id="goBtn" aria-label="GO (Espacio)" title="GO (Espacio)"><img src="/operador/img/go-boton.png" alt=""></button>
        <button class="big" id="stopBtn" title="Stop (Esc)">Stop</button>
        <button class="big danger" id="boBtn" title="Blackout (B)">Blackout</button>
        <div class="grow" style="min-width:180px;padding-left:6px">
          <div class="dim small">Siguiente</div>
          <div id="nextName" style="font-size:18px;font-weight:600"></div>
          <div class="dim small" id="runName"></div>
        </div>
        <div class="readout"><small id="tcSrc">Timecode</small><b id="tc">00:00:00:00</b></div>
        <button class="readout" id="tapBtn" title="Tap BPM (T)" style="height:auto;border-radius:14px;text-align:left"><small>Tap BPM</small><b id="bpm">120</b></button>
        <div class="readout"><small>Teléfonos</small><b id="nPhones" style="color:var(--accent)">0</b></div>
      </div>

      <div class="cols">
        <section class="glass" style="flex:3 1 560px">
          <div class="head">
            <h2>Vista previa del público</h2><span class="pill wait" id="livePill">EN ESPERA</span>
            <div class="grow"></div>
            <div class="seg" role="group" aria-label="Vista"><button data-m="live" class="on">Efecto</button><button data-m="heat">Conexiones</button></div>
          </div>
          <canvas class="venue" id="showCanvas"></canvas>
          <div class="legend" id="zoneLegend"></div>
        </section>
        <aside class="glass" style="flex:1 1 260px">
          <h2>Salud de la red</h2>
          <div id="health" style="display:flex;flex-direction:column;gap:12px"></div>
          <div class="well small dim" id="inputsSummary"></div>
          <div class="well small"><b>Seguridad</b><div class="dim" id="safetyInfo"></div></div>
        </aside>
      </div>

      <section class="glass">
        <div class="head">
          <h2>Lista de cues</h2>
          <div class="grow"></div>
          <button id="cueUp" title="Subir">↑</button><button id="cueDown" title="Bajar">↓</button>
          <button id="cueDup">Duplicar</button><button id="cueDel">Borrar</button>
          <button id="cueEdit">Editar efecto</button>
          <button id="cueNew" class="primary">+ Nuevo cue</button>
        </div>
        <div class="cues" id="cueList"></div>
        <div class="well inspector" id="inspector"></div>
        <div class="dim small">Doble clic en un cue lo dispara. OSC: <span class="mono">/crowd/go</span>, <span class="mono">/crowd/cue/&lt;número&gt;/go</span>, <span class="mono">/crowd/stop</span>.</div>
      </section>`;
    canvas = $('#showCanvas');
    $('#goBtn').onclick = () => send({ cmd: 'go' });
    $('#stopBtn').onclick = () => send({ cmd: 'stop' });
    $('#boBtn').onclick = () => send({ cmd: 'blackout', on: !(S.stat && S.stat.live.blackout) });
    $('#tapBtn').onclick = () => send({ cmd: 'tap' });
    for (const b of v.querySelectorAll('.seg button')) b.onclick = () => { mode = b.dataset.m; for (const x of v.querySelectorAll('.seg button')) x.classList.toggle('on', x === b); };
    $('#cueNew').onclick = () => {
      const cues = S.show.cues;
      const last = cues[cues.length - 1];
      const num = last && !isNaN(parseFloat(last.number)) ? String(Math.floor(parseFloat(last.number)) + 1) : String(cues.length + 1);
      const c = { id: uid(), number: num, name: 'Cue ' + num, effect: { kind: 'solid', params: { colorA: '#64C4FF', colorB: '#000000', speed: 1, size: 0.3, direction: 'lr' } }, fade: 1, trigger: { kind: 'manual', value: '' }, zones: [], follow: null };
      cues.splice(sel + 1, 0, c);
      sel = Math.min(sel + 1, cues.length - 1);
      edited();
    };
    $('#cueDup').onclick = () => {
      const c = S.show.cues[sel]; if (!c) return;
      const d = JSON.parse(JSON.stringify(c)); d.id = uid(); d.number = c.number + '.5'; d.name = c.name + ' (copia)';
      S.show.cues.splice(sel + 1, 0, d); sel++; edited();
    };
    $('#cueDel').onclick = () => {
      const c = S.show.cues[sel]; if (!c || !confirm(`¿Borrar el cue ${c.number} «${c.name}»?`)) return;
      S.show.cues.splice(sel, 1); sel = Math.max(0, Math.min(sel, S.show.cues.length - 1)); edited();
    };
    const move = (d) => { const a = S.show.cues, j = sel + d; if (j < 0 || j >= a.length) return; [a[sel], a[j]] = [a[j], a[sel]]; sel = j; edited(); };
    $('#cueUp').onclick = () => move(-1);
    $('#cueDown').onclick = () => move(1);
    $('#cueEdit').onclick = () => { if (S.show.cues[sel]) { PCC.views.efectos.edit(sel); PCC.nav('efectos'); } };
    anim = PCCVenue.loop(() => PCCVenue.draw(canvas, { mode }));
  }

  function renderCues() {
    const box = $('#cueList');
    if (!box || box.contains(document.activeElement)) return;
    const cur = S.stat ? S.stat.live.current : null;
    const rows = [`<div class="cue head"><div>Cue</div><div>Nombre</div><div>Efecto</div><div>Fade</div><div>Disparo</div><div>Sigue</div></div>`];
    S.show.cues.forEach((c, i) => {
      const cls = ['cue', i === sel ? 'sel' : '', i === cur ? 'run' : '', i === (cur == null ? 0 : cur + 1) ? 'next' : ''].join(' ');
      rows.push(`<div class="${cls}" data-i="${i}"><div class="n">${esc(c.number)}</div><div>${esc(c.name)}${c.zones.length ? ` <span class="dim small">(${c.zones.map((z) => esc(PCC.zoneById(z)?.name || z)).join(', ')})</span>` : ''}</div><div class="d">${esc(PCC.cueLabel(c))}</div><div class="mono">${(+c.fade).toFixed(1)} s</div><div class="d">${esc(PCC.triggerLabel(c.trigger))}</div><div class="mono d">${c.follow != null ? c.follow + ' s' : ''}</div></div>`);
    });
    box.innerHTML = rows.join('');
    for (const r of box.querySelectorAll('.cue[data-i]')) {
      r.onclick = () => { sel = +r.dataset.i; renderCues(); renderInspector(true); };
      r.ondblclick = () => send({ cmd: 'goto', index: +r.dataset.i });
    }
  }

  function renderInspector(force) {
    const box = $('#inspector');
    if (!box || (!force && box.contains(document.activeElement))) return;
    const c = S.show.cues[sel];
    if (!c) { box.innerHTML = '<span class="dim">Sin cues. Crea uno con «+ Nuevo cue».</span>'; return; }
    const zones = S.show.zones.map((z) => `<button data-z="${esc(z.id)}" class="${c.zones.includes(z.id) ? 'on' : ''}">${esc(z.name)}</button>`).join('');
    box.innerHTML = `
      <label class="f">Número<input id="iNum" value="${esc(c.number)}"></label>
      <label class="f">Nombre<input id="iName" value="${esc(c.name)}"></label>
      <label class="f">Fade (s)<input id="iFade" type="number" min="0" step="0.1" value="${c.fade}"></label>
      <label class="f">Disparo
        <span style="display:flex;gap:6px"><select id="iTrig">
          ${['manual', 'timecode', 'midi', 'osc'].map((k) => `<option value="${k}" ${c.trigger.kind === k ? 'selected' : ''}>${{ manual: 'Manual / GO', timecode: 'Timecode', midi: 'Nota MIDI', osc: 'OSC' }[k]}</option>`).join('')}
        </select><input id="iTrigV" placeholder="${c.trigger.kind === 'timecode' ? '00:01:30:00' : c.trigger.kind === 'midi' ? '60' : ''}" value="${esc(c.trigger.value)}" ${c.trigger.kind === 'manual' || c.trigger.kind === 'osc' ? 'hidden' : ''} style="width:120px"></span></label>
      <label class="f">Sigue solo tras (s)<input id="iFollow" type="number" min="0" step="0.1" placeholder="—" value="${c.follow == null ? '' : c.follow}"></label>
      <div style="grid-column:1/-1;display:flex;gap:10px;align-items:center;flex-wrap:wrap"><span class="dim small">Zonas:</span><div class="chips"><button data-z="" class="${c.zones.length ? '' : 'on'}">Todas</button>${zones}</div>
      ${c.trigger.kind === 'osc' ? `<span class="dim small mono">/crowd/cue/${esc(c.number)}/go</span>` : ''}</div>`;
    const set = (fn) => { fn(c); edited({ quiet: true }); renderCues(); };
    $('#iNum').oninput = (e) => set((c) => (c.number = e.target.value.trim()));
    $('#iName').oninput = (e) => set((c) => (c.name = e.target.value));
    $('#iFade').oninput = (e) => set((c) => (c.fade = Math.max(0, parseFloat(e.target.value) || 0)));
    $('#iTrig').onchange = (e) => { c.trigger.kind = e.target.value; edited(); renderInspector(true); renderCues(); };
    $('#iTrigV').oninput = (e) => set((c) => (c.trigger.value = e.target.value.trim()));
    $('#iFollow').oninput = (e) => set((c) => (c.follow = e.target.value === '' ? null : Math.max(0, parseFloat(e.target.value) || 0)));
    for (const b of box.querySelectorAll('[data-z]')) b.onclick = () => {
      const z = b.dataset.z;
      if (!z) c.zones = [];
      else c.zones = c.zones.includes(z) ? c.zones.filter((x) => x !== z) : [...c.zones, z];
      edited();
      renderInspector(true);
    };
  }

  function renderStat() {
    const st = S.stat;
    if (!st || !$('#tc')) return;
    const cues = S.show.cues;
    const cur = st.live.current;
    const next = cur == null ? 0 : cur + 1;
    $('#nextName').textContent = cues[next] ? `${cues[next].number} · ${cues[next].name}` : 'Fin de la lista';
    $('#runName').textContent = cur != null && cues[cur] ? `En curso: ${cues[cur].number} · ${cues[cur].name}` : '';
    $('#goBtn').classList.toggle('run', cur != null);
    $('#tc').textContent = st.tc;
    $('#tcSrc').textContent = st.tcSource === 'LTC' ? 'Timecode LTC' : 'Tiempo del show';
    $('#bpm').textContent = Math.round(st.live.bpm);
    $('#nPhones').textContent = st.phones.connected.toLocaleString('es-MX');
    $('#boBtn').classList.toggle('on', !!st.live.blackout);
    const pill = $('#livePill');
    const on = Object.keys(st.live.active || {}).length > 0 || st.live.dmxZones > 0;
    pill.textContent = st.live.blackout ? 'BLACKOUT' : st.live.calibrating ? 'CALIBRANDO' : on ? (st.live.dmxZones ? 'EN VIVO · DMX' : 'EN VIVO') : 'EN ESPERA';
    pill.className = 'pill ' + (st.live.blackout ? 'stop' : on ? 'run' : 'wait');
    // leyenda por zona
    const per = st.phones.perZone || {};
    $('#zoneLegend').innerHTML = S.show.zones.map((z) => `<span><i style="background:${esc(z.color)}"></i>${esc(z.name)} · ${(per[z.id] || 0).toLocaleString('es-MX')}</span>`).join('') +
      (st.phones.unplaced ? `<span class="warn">● sin lugar · ${st.phones.unplaced}</span>` : '');
    // salud
    const ph = st.phones;
    const met = (l, val, pct, color) => `<div class="metric"><div class="l"><span class="dim">${l}</span><b>${val}</b></div><div class="bar"><div style="width:${Math.max(0, Math.min(100, pct))}%;background:${color}"></div></div></div>`;
    const rtt = ph.avgRtt;
    $('#health').innerHTML =
      met('Latencia media', rtt ? Math.round(rtt) + ' ms' : '—', rtt ? 100 - rtt / 3 : 0, rtt < 90 ? 'var(--run)' : rtt < 200 ? 'var(--amber)' : 'var(--stop)') +
      met('Conectados / lugares', `${ph.connected.toLocaleString('es-MX')} / ${ph.seats.toLocaleString('es-MX')}`, ph.seats ? (ph.connected / ph.seats) * 100 : 0, 'var(--accent)') +
      met('Batería media', ph.avgBattery != null ? Math.round(ph.avgBattery * 100) + ' %' : '—', ph.avgBattery != null ? ph.avgBattery * 100 : 0, ph.avgBattery != null && ph.avgBattery < 0.25 ? 'var(--stop)' : 'var(--amber)') +
      met('Registrados', ph.registered.toLocaleString('es-MX'), ph.registered ? (ph.connected / ph.registered) * 100 : 0, 'var(--wait)');
    const io = st.io;
    const act = [['Art-Net', io.artnet], ['sACN', io.sacn], ['OSC', io.osc], ['MIDI', io.midi], ['LTC', io.ltc], ['NDI', io.ndi]].filter(([, s]) => s.running || s.error);
    $('#inputsSummary').innerHTML = act.length ? act.map(([n, s]) => `<span class="${s.running && !s.error ? 'ok' : 'bad'}">●</span> ${n}${s.error ? ' · ' + esc(s.error) : ''}`).join('<br>') : 'Sin entradas externas activas';
    $('#safetyInfo').textContent = `Estrobo máx. ${S.show.safety.maxStrobeHz} Hz · Brillo máx. ${Math.round(S.show.safety.maxBrightness * 100)} %`;
  }

  PCC.views.show = {
    build,
    update(what, visible) {
      if (!S.show || !$('#cueList')) return;
      if (visible) anim.start(); else anim.stop();
      if (what === 'stat' || what === 'all' || what === 'fired') { renderStat(); if (what !== 'stat' || !this._c || this._c !== S.stat.live.current) { this._c = S.stat && S.stat.live.current; renderCues(); } }
      if (what === 'show' || what === 'all' || what === 'view') { sel = Math.min(sel, Math.max(0, S.show.cues.length - 1)); renderCues(); renderInspector(); renderStat(); }
    },
    selected: () => sel,
  };
})();
