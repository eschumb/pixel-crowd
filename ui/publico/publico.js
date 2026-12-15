// Página del público: cada teléfono es un pixel. Se sincroniza con el reloj del servidor y calcula
// su propio color con su lugar en el venue, así miles de teléfonos cambian juntos.
(function () {
  'use strict';
  const FX = window.PCCFX;
  const $ = (id) => document.getElementById(id);
  const store = {
    get(k) { try { return JSON.parse(localStorage.getItem('pcc.' + k)); } catch (_) { return null; } },
    set(k, v) { try { localStorage.setItem('pcc.' + k, JSON.stringify(v)); } catch (_) { /* sin almacenamiento */ } },
  };

  let id = store.get('id');
  if (!id) { id = (crypto.randomUUID ? crypto.randomUUID() : String(Math.random()).slice(2) + Date.now()).replace(/[^a-zA-Z0-9-]/g, ''); store.set('id', id); }
  const seed = (parseInt(id.replace(/[^0-9a-f]/gi, '').slice(0, 8), 16) || 1) / 4294967296;

  // ---------------------------------------------------------------- estado
  let ws = null, info = null, you = null, live = null;
  let bpm = { bpm: 120, at: 0 }, vote = null, game = null, wedding = null;
  let offset = null; // hora del servidor = performance.now() + offset
  const samples = [];
  let rtt = 0, lit = false, px = null, calib = null, lastSeen = 0, retry = 500;
  let cur = null, from = [0, 0, 0], shown = [0, 0, 0], lastKey = '';

  const serverNow = () => performance.now() + (offset || 0);

  // lugar pedido por el QR (?b=sección:fila:columna, ?m=mesa, ?z=zona) o guardado
  function placeFromUrl() {
    const q = new URLSearchParams(location.search);
    if (q.get('b')) return { kind: 'butaca', key: q.get('b') };
    if (q.get('m')) return { kind: 'mesa', id: q.get('m') };
    if (q.get('z')) return { kind: 'zona', id: q.get('z') };
    return null;
  }
  let wanted = placeFromUrl() || store.get('place');

  // ---------------------------------------------------------------- conexión
  function send(o) { if (ws && ws.readyState === 1) ws.send(JSON.stringify(o)); }

  function connect() {
    const proto = location.protocol === 'https:' ? 'wss://' : 'ws://';
    ws = new WebSocket(proto + location.host + '/ws');
    ws.onopen = () => {
      retry = 500;
      send({ t: 'hello', id, place: wanted });
      burst(8);
    };
    ws.onmessage = (e) => { lastSeen = performance.now(); onMessage(JSON.parse(e.data)); };
    ws.onclose = () => { status('Reconectando…', true); setTimeout(connect, retry); retry = Math.min(retry * 2, 5000); };
    ws.onerror = () => { try { ws.close(); } catch (_) { /* ya cerrado */ } };
  }

  function burst(n) { for (let i = 0; i < n; i++) setTimeout(() => send({ t: 'p', c: performance.now() }), i * 90); }

  // Sincronía: con las muestras de menor ida y vuelta se calcula la diferencia de relojes
  function onPong(m) {
    const now = performance.now();
    const r = now - m.c;
    samples.push({ r, off: m.s - (m.c + r / 2) });
    if (samples.length > 24) samples.shift();
    const best = samples.slice().sort((a, b) => a.r - b.r).slice(0, 5);
    const off = best.reduce((s, x) => s + x.off, 0) / best.length;
    rtt = best[0].r;
    // los saltos chicos se suavizan para no ver brincos
    offset = offset == null || Math.abs(off - offset) > 50 ? off : offset + (off - offset) * 0.3;
  }

  function onMessage(m) {
    switch (m.t) {
      case 'q': onPong(m); break;
      case 'welcome':
        info = m.info; you = m.you; live = m.live; bpm = m.bpm || bpm;
        vote = m.vote; game = m.game; wedding = m.wedding;
        if (offset == null) offset = m.now - performance.now();
        afterYou(true);
        renderPanels();
        break;
      case 'you':
        you = m.you;
        if (!m.ok) $('joinError').textContent = 'No encontramos ese lugar. Revisa los datos o elige tu zona.';
        afterYou(false);
        break;
      case 'info': info = m.info; fillForms(); break;
      case 'live': live = m; break;
      case 'bpm': bpm = m; break;
      case 'px': px = m.c; break;
      case 'vote': vote = m.vote; renderPanels(); break;
      case 'game': game = m.game; renderPanels(); break;
      case 'wedding': wedding = m.wedding; renderPanels(); break;
      case 'calib': calib = m; break;
      case 'demo':
        // el programa está en modo demostración y ya tiene el máximo de teléfonos
        $('join').hidden = false; $('start').hidden = true;
        for (const f of ['seatForm', 'tableForm', 'zoneForm', 'camForm', 'useZone']) $(f).hidden = true;
        $('eventName').textContent = 'Show lleno';
        document.querySelector('#join .lead').textContent = `Este show está en modo de prueba y ya tiene ${m.max} teléfonos conectados. Gracias por tu interés.`;
        break;
    }
  }

  // ---------------------------------------------------------------- unirse
  function fillForms() {
    if (!info) return;
    $('eventName').textContent = info.name || 'Sé parte del show';
    const v = info.venue || {};
    const sec = $('fSection');
    sec.innerHTML = '';
    for (const s of v.sections || []) sec.add(new Option(s.name, s.id));
    const fillRows = () => {
      const s = (v.sections || []).find((x) => x.id === sec.value);
      const r = $('fRow');
      r.innerHTML = '';
      if (!s) return;
      for (const l of s.rowLabels) r.add(new Option(l, l));
      $('fSeat').placeholder = `${s.firstSeat}–${s.firstSeat + s.cols - 1}`;
    };
    sec.onchange = fillRows;
    fillRows();
    const t = $('fTable');
    t.innerHTML = '';
    for (const x of v.tables || []) t.add(new Option(x.name, x.id));
    const zb = $('zoneButtons');
    zb.innerHTML = '';
    for (const z of info.zones || []) {
      const b = document.createElement('button');
      b.type = 'button';
      const i = document.createElement('i');
      i.style.background = z.color;
      b.append(i, document.createTextNode(z.name));
      b.onclick = () => choose({ kind: 'zona', id: z.id });
      zb.append(b);
    }
  }

  function showJoin(forceZone) {
    fillForms();
    const mode = forceZone ? 'zona' : (info && info.venue.mode) || 'zona';
    $('seatForm').hidden = mode !== 'butaca' || !(info.venue.sections || []).length;
    $('tableForm').hidden = mode !== 'mesa' || !(info.venue.tables || []).length;
    $('camForm').hidden = mode !== 'camara';
    $('zoneForm').hidden = !(mode === 'zona' || ($('seatForm').hidden && $('tableForm').hidden && $('camForm').hidden));
    $('useZone').hidden = !$('zoneForm').hidden;
    $('join').hidden = false;
    $('start').hidden = true;
  }

  function choose(place) {
    wanted = place;
    store.set('place', place);
    $('joinError').textContent = '';
    send({ t: 'place', place });
  }

  $('seatForm').onsubmit = (e) => {
    e.preventDefault();
    choose({ kind: 'butaca', section: $('fSection').value, row: $('fRow').value, seat: $('fSeat').value });
  };
  $('tableOk').onclick = () => choose({ kind: 'mesa', id: $('fTable').value });
  $('useZone').onclick = () => showJoin(true);
  $('camOk').onclick = () => { $('join').hidden = true; showStart(); };

  function afterYou(first) {
    const placed = you && you.place;
    const camMode = info && info.venue.mode === 'camara';
    if (placed || (camMode && first && store.get('started'))) {
      $('join').hidden = true;
      if (!lit) showStart(); else renderPanels();
    } else if (!lit) {
      showJoin(false);
    }
    $('menuPlace').textContent = placed ? you.place.label : 'Sin lugar asignado';
  }

  function showStart() {
    $('placeLabel').textContent = you && you.place ? you.place.label : '';
    $('start').hidden = false;
  }

  $('startBtn').onclick = async () => {
    lit = true;
    store.set('started', true);
    document.body.classList.add('lit');
    $('start').hidden = true;
    try { await document.documentElement.requestFullscreen({ navigationUI: 'hide' }); } catch (_) { /* iPhone no lo permite */ }
    keepAwake();
    renderPanels();
  };

  // ---------------------------------------------------------------- pantalla siempre encendida
  let lock = null;
  async function keepAwake() {
    try {
      if ('wakeLock' in navigator) { lock = await navigator.wakeLock.request('screen'); return; }
    } catch (_) { /* sin permiso: se usa el video */ }
    try { await $('awake').play(); } catch (_) { /* nada más que hacer */ }
  }
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible' && lit) { keepAwake(); burst(4); }
  });

  // ---------------------------------------------------------------- dibujo
  const pixel = $('pixel');
  let lastCss = '';
  let lastBeat = -1;

  function frame() {
    requestAnimationFrame(frame);
    if (!lit) return;
    const t = serverNow();
    let c = [0, 0, 0];
    const zone = you && you.place ? you.place.zone : null;
    const x = you && you.place ? you.place.x : 0.5;
    const y = you && you.place ? you.place.y : 0.5;
    const safety = (info && info.safety) || { maxStrobeHz: 3, maxBrightness: 0.85 };

    if (calib && t >= calib.at - 50) {
      c = calibColor(t);
    } else {
      if (calib) calib = null;
      let p = FX.pick(live, zone);
      // velas de la boda: si el operador las pidió, encima de todo
      if (wedding && wedding.candles && !(live && live.blackout)) p = { key: 'velas', effect: { kind: 'candle', params: {} }, at: 0, fade: 1 };
      if (p) {
        if (p.key !== lastKey) { from = shown.slice(); lastKey = p.key; cur = p; }
        cur = p;
        const zc = zone && info ? (info.zones.find((z) => z.id === zone) || {}).color : null;
        const ctx = { bpm: bpm.bpm, beatAt: bpm.at, seed, zoneColor: zc, safety };
        let n = FX.color(p.effect, x, y, t, ctx);
        if (n === null) n = px || [0, 0, 0];
        const k = p.fade > 0 ? Math.min(1, Math.max(0, (t - p.at) / (p.fade * 1000))) : t >= p.at ? 1 : 0;
        c = t < p.at ? from : FX.mix(from, n, k);
        // vibración en cada golpe
        if (p.effect.params && p.effect.params.vibrate && navigator.vibrate) {
          const beat = Math.floor((t - bpm.at) / (60000 / bpm.bpm));
          if (beat !== lastBeat) { lastBeat = beat; navigator.vibrate(35); }
        }
      }
      c = FX.finish(c, safety);
    }
    shown = c;
    const css = `rgb(${c[0] | 0},${c[1] | 0},${c[2] | 0})`;
    if (css !== lastCss) { pixel.style.backgroundColor = css; lastCss = css; }
    tickCountdown(t);
  }

  // Calibración por cámara: destello, pausa y los 12 bits del código (1 = encendido)
  function calibColor(t) {
    const d = t - calib.at;
    if (d < 0) return [0, 0, 0];
    if (d < calib.sync) return [255, 255, 255];
    const e = d - calib.sync - calib.gap;
    if (e < 0) return [0, 0, 0];
    const bit = Math.floor(e / calib.bit);
    if (bit >= 12) { if (bit > 14) calib = null; return [0, 0, 0]; }
    return (calib.code >> (11 - bit)) & 1 ? [255, 255, 255] : [0, 0, 0];
  }

  // ---------------------------------------------------------------- votación, juego y boda
  function renderPanels() {
    if (!lit) return;
    // votación
    const vp = $('vote');
    if (vote) {
      vp.hidden = false;
      $('voteQ').textContent = vote.question;
      const box = $('voteOptions');
      box.innerHTML = '';
      const mine = store.get('vote:' + vote.question);
      vote.options.forEach((o, i) => {
        const b = document.createElement('button');
        b.type = 'button';
        b.textContent = o.label;
        b.style.background = o.color;
        b.disabled = !vote.open;
        if (mine === i) b.classList.add('chosen');
        b.onclick = () => { send({ t: 'vote', option: i }); store.set('vote:' + vote.question, i); renderPanels(); navigator.vibrate && navigator.vibrate(20); };
        box.append(b);
      });
      $('voteState').textContent = vote.open
        ? (mine != null ? 'Tu voto quedó. Puedes cambiarlo mientras esté abierta.' : 'Toca tu opción')
        : vote.winner != null ? `Ganó: ${vote.options[vote.winner].label}` : 'Votación cerrada';
      if (!vote.open) setTimeout(() => { if (vote && !vote.open) $('vote').hidden = true; }, 6000);
    } else vp.hidden = true;

    // juego de ruido
    const gp = $('game');
    if (game && game.active) {
      gp.hidden = false;
      $('gameTitle').textContent = game.title || '¿Qué zona hace más ruido?';
      $('gameState').textContent = window.isSecureContext ? '' : 'Toca el botón lo más rápido que puedas';
      $('micBtn').hidden = !window.isSecureContext || micOn;
      $('cheerBtn').hidden = window.isSecureContext && micOn;
    } else if (game && !game.active) {
      gp.hidden = false;
      const z = game.winner && info ? (info.zones.find((x) => x.id === game.winner) || {}).name : null;
      $('gameState').textContent = z ? `¡Ganó ${z}!` : 'Terminó el juego';
      $('micBtn').hidden = true;
      $('cheerBtn').hidden = true;
      stopNoise();
      setTimeout(() => { if (game && !game.active) gp.hidden = true; }, 6000);
    } else { gp.hidden = true; stopNoise(); }

    // boda
    $('noteOpen').hidden = !(wedding && wedding.messagesOpen) || !$('notes').hidden;
    if (!(wedding && wedding.messagesOpen)) $('notes').hidden = true;
  }

  function tickCountdown(t) {
    const cd = $('countdown');
    if (wedding && wedding.countdownTo > 0) {
      const left = Math.max(0, wedding.countdownTo - t) / 1000;
      cd.hidden = false;
      $('cdTitle').textContent = wedding.title || '';
      const m = Math.floor(left / 60), s = Math.floor(left % 60);
      const txt = left > 0 ? `${m}:${String(s).padStart(2, '0')}` : '¡Ya!';
      if ($('cdTime').textContent !== txt) $('cdTime').textContent = txt;
    } else if (!cd.hidden) cd.hidden = true;
  }

  // nivel de ruido con el micrófono (necesita https) o tocando la pantalla
  let micOn = false, audioCtx = null, analyser = null, micStream = null, noiseTimer = null, taps = [];
  $('micBtn').onclick = async () => {
    try {
      micStream = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: false } });
      audioCtx = audioCtx || new AudioContext();
      analyser = audioCtx.createAnalyser();
      analyser.fftSize = 2048;
      audioCtx.createMediaStreamSource(micStream).connect(analyser);
      micOn = true;
      renderPanels();
      startNoise();
    } catch (_) {
      $('gameState').textContent = 'No se pudo usar el micrófono. Toca el botón para hacer ruido.';
      $('cheerBtn').hidden = false;
      $('micBtn').hidden = true;
    }
  };
  $('cheerBtn').onclick = () => { taps.push(performance.now()); startNoise(); };
  function startNoise() {
    if (noiseTimer) return;
    const buf = new Float32Array(2048);
    noiseTimer = setInterval(() => {
      let v;
      if (micOn && analyser) {
        analyser.getFloatTimeDomainData(buf);
        let s = 0;
        for (let i = 0; i < buf.length; i++) s += buf[i] * buf[i];
        v = Math.max(0, 20 * Math.log10(Math.sqrt(s / buf.length) + 1e-9) + 100); // dB aproximados
      } else {
        const now = performance.now();
        taps = taps.filter((x) => now - x < 1000);
        v = Math.min(120, 40 + taps.length * 9);
      }
      $('gameMeter').style.width = Math.min(100, Math.max(0, (v - 40) / 0.8)) + '%';
      send({ t: 'noise', v });
    }, 200);
  }
  function stopNoise() {
    if (noiseTimer) { clearInterval(noiseTimer); noiseTimer = null; }
    if (micStream) { micStream.getTracks().forEach((t) => t.stop()); micStream = null; micOn = false; }
  }

  $('noteOpen').onclick = () => { $('notes').hidden = false; $('noteOpen').hidden = true; $('noteState').textContent = ''; };
  $('noteClose').onclick = () => { $('notes').hidden = true; renderPanels(); };
  $('noteSend').onclick = () => {
    const text = $('noteText').value.trim();
    if (!text) return;
    send({ t: 'note', text, from: $('noteFrom').value.trim() });
    $('noteText').value = '';
    $('noteState').textContent = '¡Gracias! Tu mensaje llegó.';
  };

  // ---------------------------------------------------------------- menú y estado
  $('menuBtn').onclick = () => { $('menu').hidden = false; };
  $('menuClose').onclick = () => { $('menu').hidden = true; };
  $('changePlace').onclick = () => { $('menu').hidden = true; lit = false; document.body.classList.remove('lit'); showJoin(false); };

  let statusTimer = null;
  function status(text, sticky) {
    const s = $('status');
    s.textContent = text;
    s.classList.add('show');
    clearTimeout(statusTimer);
    if (!sticky) statusTimer = setTimeout(() => s.classList.remove('show'), 2500);
  }

  // estadísticas al servidor y resincronía
  setInterval(async () => {
    let battery = null;
    try { if (navigator.getBattery) battery = (await navigator.getBattery()).level; } catch (_) { /* no disponible */ }
    send({ t: 'stat', rtt: Math.round(rtt), battery });
    burst(3);
    if (ws && ws.readyState === 1) $('status').classList.remove('show');
  }, 5000);

  connect();
  requestAnimationFrame(frame);
})();
