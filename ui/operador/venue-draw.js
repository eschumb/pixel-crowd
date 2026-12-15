// Dibujo del venue: butacas, mesas y escenario, coloreados por el efecto en vivo, por un efecto de
// prueba, por zona o por la calidad de conexión de cada teléfono.
(function () {
  'use strict';
  const { S, FX } = PCC;
  const cache = new WeakMap();

  /** Lista de lugares del venue (misma cuenta que el núcleo). */
  function places(show) {
    let p = cache.get(show);
    if (p) return p;
    p = [];
    for (const s of show.venue.sections) {
      for (let r = 0; r < s.rows; r++) {
        for (let c = 0; c < s.cols; c++) {
          const key = `${s.id}:${r}:${c}`;
          const z = show.venue.seatZones[key];
          p.push({ key, sec: s, r, c, x: s.x + ((c + 0.5) / s.cols) * s.w, y: s.y + ((r + 0.5) / s.rows) * s.h, zone: z != null ? z : s.zone });
        }
      }
    }
    for (const t of show.venue.tables) p.push({ key: 'mesa:' + t.id, table: t, x: t.x, y: t.y, zone: t.zone });
    cache.set(show, p);
    return p;
  }
  function invalidate() { if (S.show) cache.delete(S.show); }

  function geom(canvas, aspect) {
    const dpr = window.devicePixelRatio || 1;
    const W = canvas.clientWidth || 600;
    const H = Math.round(W * (aspect || 0.52));
    if (canvas.width !== Math.round(W * dpr) || canvas.height !== Math.round(H * dpr)) {
      canvas.width = Math.round(W * dpr);
      canvas.height = Math.round(H * dpr);
      canvas.style.height = H + 'px';
    }
    const pad = 14;
    return { dpr, W, H, pad, sx: (x) => pad + x * (W - 2 * pad), sy: (y) => pad + y * (H - 2 * pad), ux: (px) => (px - pad) / (W - 2 * pad), uy: (py) => (py - pad) / (H - 2 * pad) };
  }

  function rgb(c, a) { return a == null ? `rgb(${c[0] | 0},${c[1] | 0},${c[2] | 0})` : `rgba(${c[0] | 0},${c[1] | 0},${c[2] | 0},${a})`; }

  function videoSample(x, y) {
    const v = S.video;
    if (!v) return [0, 0, 0];
    if (!v._bytes) { const b = atob(v.data); v._bytes = new Uint8Array(b.length); for (let i = 0; i < b.length; i++) v._bytes[i] = b.charCodeAt(i); }
    const ix = Math.min(v.w - 1, Math.max(0, Math.floor(x * v.w))), iy = Math.min(v.h - 1, Math.max(0, Math.floor(y * v.h)));
    const i = (iy * v.w + ix) * 3;
    return [v._bytes[i], v._bytes[i + 1], v._bytes[i + 2]];
  }

  /**
   * opts.mode: live | effect | zones | heat
   * opts.effect, opts.zones (filtro para 'effect'), opts.selected (clave de butaca), opts.selSection, opts.paintZone
   */
  function draw(canvas, opts) {
    if (!S.show) return null;
    const g = geom(canvas, opts.aspect);
    const ctx = canvas.getContext('2d');
    ctx.setTransform(g.dpr, 0, 0, g.dpr, 0, 0);
    ctx.clearRect(0, 0, g.W, g.H);
    const show = S.show;
    // escenario
    const st = show.venue.stage;
    ctx.fillStyle = 'rgba(255,255,255,0.12)';
    roundRect(ctx, g.sx(st.x), g.sy(st.y), st.w * (g.W - 2 * g.pad), st.h * (g.H - 2 * g.pad), 14);
    ctx.fill();
    ctx.fillStyle = 'rgba(255,255,255,0.7)';
    ctx.font = '600 11px ' + getComputedStyle(document.body).fontFamily;
    ctx.textAlign = 'center';
    ctx.textBaseline = 'middle';
    ctx.fillText('E S C E N A R I O', g.sx(st.x + st.w / 2), g.sy(st.y + st.h / 2));

    const t = PCC.serverNow();
    const safety = show.safety;
    const live = S.stat ? S.stat.live : null;
    const fxctx = { bpm: live ? live.bpm : 120, beatAt: live ? live.beatAt : 0, safety };
    const zcolor = {};
    for (const z of show.zones) zcolor[z.id] = FX.hex(z.color);
    const list = places(show);
    const zf = opts.zones && opts.zones.length ? new Set(opts.zones) : null;

    for (const p of list) {
      let c, a = 1;
      if (opts.mode === 'zones' || opts.mode === 'heat') {
        c = zcolor[p.zone] || [90, 90, 100];
        a = opts.mode === 'heat' ? 0.22 : (opts.paintZone && p.zone !== opts.paintZone ? 0.45 : 1);
      } else {
        let eff = null;
        if (opts.mode === 'effect') eff = !zf || zf.has(p.zone) ? opts.effect : null;
        else if (live) { const pk = FX.pick(live, p.zone); eff = pk ? pk.effect : null; }
        if (eff) {
          const seed = FX.hash(p.x * 7.13, (p.y * 1e4) | 0);
          c = FX.color(eff, p.x, p.y, t, { ...fxctx, seed, zoneColor: show.zones.find((z) => z.id === p.zone)?.color });
          if (c === null) c = videoSample(p.x, p.y);
          c = FX.finish(c, safety);
        } else c = [26, 28, 40];
      }
      ctx.fillStyle = rgb(c, a);
      if (p.table) {
        const r = Math.max(8, g.W * 0.018);
        ctx.beginPath(); ctx.arc(g.sx(p.x), g.sy(p.y), r, 0, Math.PI * 2); ctx.fill();
        ctx.fillStyle = 'rgba(255,255,255,0.85)';
        ctx.fillText(p.table.name, g.sx(p.x), g.sy(p.y) + r + 9);
        if (opts.selTable === p.table.id) { ctx.strokeStyle = '#fff'; ctx.lineWidth = 2; ctx.stroke(); }
      } else {
        const cw = (p.sec.w * (g.W - 2 * g.pad)) / p.sec.cols, ch = (p.sec.h * (g.H - 2 * g.pad)) / p.sec.rows;
        const r = Math.max(1, Math.min(cw, ch) * 0.38);
        if (opts.mode === 'zones' || opts.mode === 'heat') {
          ctx.fillRect(g.sx(p.x) - r, g.sy(p.y) - r, r * 2, r * 2);
        } else {
          ctx.beginPath(); ctx.arc(g.sx(p.x), g.sy(p.y), r, 0, Math.PI * 2); ctx.fill();
        }
        if (opts.selected === p.key) { ctx.strokeStyle = '#fff'; ctx.lineWidth = 2; ctx.strokeRect(g.sx(p.x) - r - 2, g.sy(p.y) - r - 2, r * 2 + 4, r * 2 + 4); }
      }
    }
    // marco de la sección elegida
    if (opts.selSection) {
      const s = show.venue.sections.find((x) => x.id === opts.selSection);
      if (s) { ctx.strokeStyle = 'rgba(150,215,255,0.9)'; ctx.lineWidth = 2; ctx.setLineDash([6, 4]); ctx.strokeRect(g.sx(s.x) - 3, g.sy(s.y) - 3, s.w * (g.W - 2 * g.pad) + 6, s.h * (g.H - 2 * g.pad) + 6); ctx.setLineDash([]); }
    }
    // mapa de calor: un punto por teléfono conectado, del color de su latencia
    if (opts.mode === 'heat') {
      for (const h of S.heat || []) {
        const r = h[2];
        ctx.fillStyle = r <= 0 ? '#9aa0ae' : r < 90 ? '#2FD696' : r < 200 ? '#E0A030' : '#E0574C';
        ctx.beginPath(); ctx.arc(g.sx(h[0]), g.sy(h[1]), 3.2, 0, Math.PI * 2); ctx.fill();
      }
    }
    return g;
  }

  function roundRect(ctx, x, y, w, h, r) {
    ctx.beginPath();
    ctx.moveTo(x + r, y); ctx.arcTo(x + w, y, x + w, y + h, r); ctx.arcTo(x + w, y + h, x, y + h, r);
    ctx.arcTo(x, y + h, x, y, r); ctx.arcTo(x, y, x + w, y, r); ctx.closePath();
  }

  /** Lugar bajo el puntero (butaca o mesa) */
  function hit(canvas, ev) {
    if (!S.show) return null;
    const g = geom(canvas);
    const rect = canvas.getBoundingClientRect();
    const px = ev.clientX - rect.left, py = ev.clientY - rect.top;
    const ux = g.ux(px), uy = g.uy(py);
    let best = null, bd = Infinity;
    for (const p of places(S.show)) {
      const d = (p.x - ux) ** 2 + (p.y - uy) ** 2;
      if (d < bd) { bd = d; best = p; }
    }
    const sec = S.show.venue.sections.find((s) => ux >= s.x && ux <= s.x + s.w && uy >= s.y && uy <= s.y + s.h) || null;
    return { place: Math.sqrt(bd) < 0.03 ? best : null, section: sec, x: ux, y: uy };
  }

  /** Repite el dibujo mientras la vista esté visible */
  function loop(fn) {
    let on = false;
    const tick = () => { if (!on) return; fn(); requestAnimationFrame(tick); };
    return { start() { if (!on) { on = true; requestAnimationFrame(tick); } }, stop() { on = false; } };
  }

  window.PCCVenue = { draw, hit, places, invalidate, loop };
})();
