// Pantalla 4: Interacción y conexiones — votación, juego de ruido, modo boda, entradas y seguridad.
(function () {
  'use strict';
  const { S, send, edited, esc, $ } = PCC;
  const vote = { question: '¿Qué canción tocamos después?', seconds: 30, options: [{ label: 'Canción A', color: '#64C4FF' }, { label: 'Canción B', color: '#35D3E2' }, { label: 'Canción C', color: '#8B7BF2' }] };
  let gameTitle = '¿Qué zona hace más ruido?';
  const wed = { title: '¡El vals de los novios!', minutes: 5 };

  function build() {
    const v = $('#v-conexiones');
    v.innerHTML = `
      <div class="head"><h1>Interacción y conexiones</h1><span class="sub">El público participa; tu consola, Control Cues, QLab o TouchDesigner disparan todo</span></div>
      <div class="cols">
        <div style="flex:1 1 460px;min-width:0;display:flex;flex-direction:column;gap:14px">
          <section class="glass">
            <div class="head"><h2>Votación en vivo</h2><span id="vPill"></span><div class="grow"></div>
              <button id="vStart" class="primary">Abrir votación</button><button id="vClose">Cerrar y mostrar</button><button id="vClear">Quitar</button></div>
            <label class="f">Pregunta<input id="vQ"></label>
            <div id="vOpts" style="display:flex;flex-direction:column;gap:8px"></div>
            <div style="display:flex;gap:10px;align-items:end;flex-wrap:wrap"><button id="vAdd">+ Opción</button><label class="f" style="width:150px">Cierra sola en (s)<input id="vSecs" type="number" min="0" step="5"></label><span class="dim small">0 = la cierras tú</span></div>
            <div id="vResults" class="votebar"></div>
            <div class="dim small">Al cerrar, cada zona se pinta del color que ganó en ella.</div>
          </section>
          <section class="glass">
            <div class="head"><h2>Juego: ¿qué zona hace más ruido?</h2><div class="grow"></div><button id="gStart" class="primary">Empezar</button><button id="gStop">Terminar</button><button id="gClear">Quitar</button></div>
            <label class="f">Título en los teléfonos<input id="gTitle"></label>
            <div class="meters" id="gMeters"></div>
            <div class="dim small">Usa el micrófono de cada teléfono cuando la página va por https; si no, el público toca la pantalla lo más rápido que pueda.</div>
          </section>
          <section class="glass">
            <div class="head"><h2>Modo boda</h2><div class="grow"></div><span class="mono" id="wLeft" style="font-size:26px;font-weight:700"></span></div>
            <div class="grid3"><label class="f" style="grid-column:span 2">Título de la cuenta regresiva<input id="wTitle"></label><label class="f">Minutos<input id="wMin" type="number" min="0" step="0.5"></label></div>
            <div style="display:flex;gap:8px;flex-wrap:wrap"><button id="wStart" class="primary">Iniciar cuenta</button><button id="wStop">Quitar cuenta</button>
              <label class="c"><input type="checkbox" id="wMsgs"> Recibir mensajes para los novios</label>
              <label class="c"><input type="checkbox" id="wCandles"> Velas en todos los teléfonos</label></div>
            <div class="head"><h3>Mensajes</h3><div class="grow"></div><button id="wNotesClear" class="ghost">Limpiar</button></div>
            <div class="notes" id="wNotes"></div>
          </section>
        </div>
        <div style="flex:1 1 420px;min-width:0;display:flex;flex-direction:column;gap:14px">
          <section class="glass"><div class="head"><h2>Entradas y salidas</h2><div class="grow"></div><button id="ioRefresh">Buscar dispositivos</button></div><div class="io" id="ioList"></div></section>
          <section class="glass">
            <div class="head"><h2>Fixture virtual para tu consola</h2><div class="grow"></div><button id="gdtf">Exportar GDTF</button></div>
            <div class="dim small">8 canales por zona, seguidos desde la dirección de Art-Net / sACN. Con dimmer en 0 la zona sigue la lista de cues.</div>
            <div class="chmap">${['Dimmer', 'Rojo', 'Verde', 'Azul', 'Efecto', 'Velocidad', 'Tamaño', 'Estrobo'].map((l, i) => `<div><span class="mono dim">CH ${i + 1}</span><b>${l}</b></div>`).join('')}</div>
            <div class="dim small" id="fxPatch"></div>
            <div class="dim small">Efecto (CH 5): 0 Sólido · 32 Ola · 64 Pulso · 96 Radial · 128 Chispas · 160 Barrido · 192 Degradado · 224 Arcoíris</div>
          </section>
          <section class="glass">
            <h2>Seguridad</h2>
            <label class="f"><span>Estrobo máximo · <b id="sHzV"></b></span><input type="range" id="sHz" min="0.5" max="10" step="0.5"></label>
            <label class="f"><span>Brillo máximo · <b id="sBrV"></b></span><input type="range" id="sBr" min="0.3" max="1" step="0.05"></label>
            <div class="dim small">Protege a personas fotosensibles: ningún efecto parpadea más rápido que esto.</div>
          </section>
        </div>
      </div>`;

    // votación
    $('#vQ').oninput = (e) => (vote.question = e.target.value);
    $('#vSecs').oninput = (e) => (vote.seconds = +e.target.value || 0);
    $('#vAdd').onclick = () => { if (vote.options.length < 6) { vote.options.push({ label: 'Opción ' + (vote.options.length + 1), color: ['#2FD696', '#E0A030', '#E0574C'][vote.options.length % 3] }); renderVoteForm(); } };
    $('#vStart').onclick = () => send({ cmd: 'vote.start', question: vote.question, options: vote.options, seconds: vote.seconds });
    $('#vClose').onclick = () => send({ cmd: 'vote.close' });
    $('#vClear').onclick = () => send({ cmd: 'vote.clear' });
    // juego
    $('#gTitle').oninput = (e) => (gameTitle = e.target.value);
    $('#gStart').onclick = () => send({ cmd: 'game.start', title: gameTitle });
    $('#gStop').onclick = () => send({ cmd: 'game.stop' });
    $('#gClear').onclick = () => send({ cmd: 'game.clear' });
    // boda
    $('#wTitle').oninput = (e) => (wed.title = e.target.value);
    $('#wMin').oninput = (e) => (wed.minutes = +e.target.value || 0);
    $('#wStart').onclick = () => send({ cmd: 'wedding', wedding: { title: wed.title, countdownSeconds: wed.minutes * 60 } });
    $('#wStop').onclick = () => send({ cmd: 'wedding', wedding: { countdownSeconds: 0 } });
    $('#wMsgs').onchange = (e) => send({ cmd: 'wedding', wedding: { messagesOpen: e.target.checked } });
    $('#wCandles').onchange = (e) => send({ cmd: 'wedding', wedding: { candles: e.target.checked } });
    $('#wNotesClear').onclick = () => { S.notes = []; send({ cmd: 'notes.clear' }); renderNotes(); };
    // entradas
    $('#ioRefresh').onclick = () => { send({ cmd: 'io.lists' }); PCC.toast('Buscando MIDI, audio y fuentes NDI…'); };
    $('#gdtf').onclick = () => send({ cmd: 'export.gdtf' });
    $('#sHz').oninput = (e) => { S.show.safety.maxStrobeHz = +e.target.value; $('#sHzV').textContent = e.target.value + ' Hz'; edited({ quiet: true }); };
    $('#sBr').oninput = (e) => { S.show.safety.maxBrightness = +e.target.value; $('#sBrV').textContent = Math.round(e.target.value * 100) + ' %'; edited({ quiet: true }); };

    $('#vQ').value = vote.question; $('#vSecs').value = vote.seconds; $('#gTitle').value = gameTitle; $('#wTitle').value = wed.title; $('#wMin').value = wed.minutes;
    renderVoteForm();
  }

  function renderVoteForm() {
    const box = $('#vOpts');
    box.innerHTML = vote.options.map((o, i) => `<div class="optrow"><input data-i="${i}" value="${esc(o.label)}" aria-label="Opción ${i + 1}"><input type="color" data-c="${i}" value="${esc(o.color)}" aria-label="Color"><button class="ghost" data-x="${i}" aria-label="Quitar opción">✕</button></div>`).join('');
    for (const el of box.querySelectorAll('[data-i]')) el.oninput = () => (vote.options[+el.dataset.i].label = el.value);
    for (const el of box.querySelectorAll('[data-c]')) el.oninput = () => (vote.options[+el.dataset.c].color = el.value.toUpperCase());
    for (const el of box.querySelectorAll('[data-x]')) el.onclick = () => { if (vote.options.length > 2) { vote.options.splice(+el.dataset.x, 1); renderVoteForm(); } };
  }

  function renderInteraction() {
    const st = S.stat;
    // votación
    const v = st.vote;
    $('#vPill').innerHTML = v ? (v.open ? `<span class="pill run">ABIERTA${v.endsAt ? ' · ' + Math.max(0, Math.ceil((v.endsAt - st.now) / 1000)) + ' s' : ''}</span>` : '<span class="pill wait">CERRADA</span>') : '';
    const total = (st.voteTotal || []).reduce((a, b) => a + b, 0);
    $('#vResults').innerHTML = v ? v.options.map((o, i) => {
      const n = (st.voteTotal || [])[i] || 0;
      const pct = total ? Math.round((n / total) * 100) : 0;
      return `<div class="metric"><div class="l"><span>${esc(o.label)}${v.winner === i ? ' · ganó' : ''}</span><b>${n} · ${pct}%</b></div><div class="bar"><div style="width:${pct}%;background:${esc(o.color)}"></div></div></div>`;
    }).join('') + `<div class="dim small">${total} votos</div>` : '';
    // juego
    const noise = st.noise || {};
    const g = st.game;
    $('#gMeters').innerHTML = S.show.zones.map((z) => {
      const db = noise[z.id] || 0;
      const h = Math.max(0, Math.min(100, (db - 40) / 0.8));
      return `<div class="m"><div class="tube"><div style="width:100%;height:${h}%;background:${esc(z.color)}"></div></div><b>${esc(z.name)}${g && g.winner === z.id ? ' · ganó' : ''}</b><span class="mono dim small">${db ? Math.round(db) + ' dB' : '—'}</span></div>`;
    }).join('');
    $('#gStart').disabled = !!(g && g.active);
    $('#gStop').disabled = !(g && g.active);
    // boda
    const w = st.wedding || {};
    const left = w.countdownTo > 0 ? Math.max(0, (w.countdownTo - st.now) / 1000) : null;
    $('#wLeft').textContent = left == null ? '' : `${Math.floor(left / 60)}:${String(Math.floor(left % 60)).padStart(2, '0')}`;
    if (document.activeElement !== $('#wMsgs')) $('#wMsgs').checked = !!w.messagesOpen;
    if (document.activeElement !== $('#wCandles')) $('#wCandles').checked = !!w.candles;
  }

  function renderNotes() {
    const box = $('#wNotes');
    box.innerHTML = S.notes.length ? S.notes.slice().reverse().map((n) => `<div>${esc(n.text)}${n.from ? `<div class="dim small">— ${esc(n.from)}</div>` : ''}</div>`).join('') : '<span class="dim small">Todavía no hay mensajes.</span>';
  }

  const IO = [
    { k: 'artnet', name: 'Art-Net', fields: [['universe', 'Universo', 'num', 1, 32768], ['address', 'Dirección', 'num', 1, 512]] },
    { k: 'sacn', name: 'sACN (E1.31)', fields: [['universe', 'Universo', 'num', 1, 63999], ['address', 'Dirección', 'num', 1, 512]] },
    { k: 'osc', name: 'OSC', fields: [['port', 'Puerto', 'num', 1, 65535]] },
    { k: 'midi', name: 'MIDI', fields: [['port', 'Dispositivo', 'list:midi'], ['channel', 'Canal (0 = todos)', 'num', 0, 16], ['goNote', 'Nota GO', 'num', 0, 127], ['stopNote', 'Nota STOP', 'num', 0, 127]] },
    { k: 'ltc', name: 'Timecode LTC', fields: [['device', 'Entrada de audio', 'list:audio'], ['fps', 'Cuadros/s', 'sel', [24, 25, 30]]] },
    { k: 'ndi', name: 'Video NDI', fields: [['source', 'Fuente', 'list:ndi']] },
  ];

  function renderIo(force) {
    const box = $('#ioList');
    if (!force && box.contains(document.activeElement)) return;
    const io = S.show.io;
    const lists = S.lists || {};
    box.innerHTML = IO.map((d) => {
      const cfg = io[d.k];
      const f = d.fields.map(([key, label, type, a, b]) => {
        const val = cfg[key];
        if (type === 'num') return `<label class="f"><span>${label}</span><input type="number" data-io="${d.k}" data-key="${key}" min="${a}" max="${b}" value="${esc(val)}"></label>`;
        if (type === 'sel') return `<label class="f"><span>${label}</span><select data-io="${d.k}" data-key="${key}" data-num>${a.map((x) => `<option ${+val === x ? 'selected' : ''}>${x}</option>`).join('')}</select></label>`;
        const items = lists[type.split(':')[1]] || [];
        const opts = (key === 'source' ? [] : ['']).concat(items);
        if (val && !opts.includes(val)) opts.push(val);
        return `<label class="f wide"><span>${label}</span><select data-io="${d.k}" data-key="${key}">${opts.map((x) => `<option value="${esc(x)}" ${x === val ? 'selected' : ''}>${esc(x || 'El predeterminado / el primero')}</option>`).join('')}${!opts.length ? '<option value="">(ninguna encontrada)</option>' : ''}</select></label>`;
      }).join('');
      return `<div class="iorow" data-row="${d.k}">
        <div class="top"><span class="dot" id="dot-${d.k}"></span><div class="grow"><div class="name">${d.name}</div><div class="info" id="info-${d.k}"></div></div>
          <label class="switch"><input type="checkbox" data-en="${d.k}" ${cfg.enabled ? 'checked' : ''} aria-label="Activar ${d.name}"><span></span></label></div>
        <div class="cfg" ${cfg.enabled ? '' : 'hidden'}>${f}</div></div>`;
    }).join('') + `<div class="iorow"><div class="top"><span class="dot ok"></span><div class="grow"><div class="name">Servidor para los teléfonos</div><div class="info">Puerto <span id="srvPort"></span> · cambia al reiniciar el programa</div></div></div>
      <div class="cfg"><label class="f"><span>Puerto</span><input type="number" id="srvPortIn" min="1024" max="65535" value="${io.serverPort}"></label></div></div>`;
    for (const el of box.querySelectorAll('[data-en]')) el.onchange = () => { io[el.dataset.en].enabled = el.checked; edited({ quiet: true }); renderIo(true); if (el.checked) send({ cmd: 'io.lists' }); };
    for (const el of box.querySelectorAll('[data-key]')) el.onchange = el.oninput = () => {
      const c = io[el.dataset.io];
      c[el.dataset.key] = el.type === 'number' || el.dataset.num != null ? +el.value : el.value;
      edited({ quiet: true });
    };
    $('#srvPortIn').onchange = (e) => { io.serverPort = +e.target.value || 8080; edited({ quiet: true }); PCC.toast('El puerto nuevo se usa al volver a abrir el programa'); };
    renderIoStatus();
  }

  function renderIoStatus() {
    const st = S.stat;
    if (!st) return;
    for (const d of IO) {
      const s = st.io[d.k];
      const dot = $('#dot-' + d.k), info = $('#info-' + d.k);
      if (!dot) continue;
      const fresh = s.lastMs && st.now - s.lastMs < 3000;
      dot.className = 'dot ' + (s.error ? 'bad' : s.running ? 'ok' : '');
      info.innerHTML = s.error ? `<span class="bad">${esc(s.error)}</span>` : s.running ? `${esc(s.detail)}${s.packets ? ` · ${s.packets.toLocaleString('es-MX')} recibidos${fresh ? ' · <span class="ok">recibiendo</span>' : ''}` : ' · esperando datos'}` : 'Apagado';
    }
    if ($('#srvPort')) $('#srvPort').textContent = st.io.serverPort;
    const io = S.show.io;
    const z = S.show.zones.map((zz, i) => `${zz.name} ${(io.artnet.enabled ? io.artnet.address : io.sacn.address) + i * 8}`).join(' · ');
    $('#fxPatch').textContent = 'Parcheo: ' + z;
  }

  function renderSafety() {
    const s = S.show.safety;
    if (document.activeElement !== $('#sHz')) { $('#sHz').value = s.maxStrobeHz; $('#sHzV').textContent = s.maxStrobeHz + ' Hz'; }
    if (document.activeElement !== $('#sBr')) { $('#sBr').value = s.maxBrightness; $('#sBrV').textContent = Math.round(s.maxBrightness * 100) + ' %'; }
  }

  PCC.views.conexiones = {
    build,
    update(what, visible) {
      if (!S.show || !$('#ioList')) return;
      if (what === 'stat' && visible) { renderInteraction(); renderIoStatus(); }
      if (what === 'notes' || what === 'all') renderNotes();
      if (what === 'lists') renderIo(true);
      if (what === 'show' || what === 'all' || what === 'view') { renderIo(false); renderSafety(); if (S.stat) renderInteraction(); }
    },
  };
})();
