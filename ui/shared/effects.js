// Motor de efectos de Pixel Crowd. El mismo código corre en cada teléfono (para calcular su
// color con su posición y la hora del servidor) y en la app del operador (vista previa).
(function (root) {
  'use strict';

  const KINDS = [
    { id: 'solid', name: 'Sólido', cat: 'Básico' },
    { id: 'wave', name: 'Ola', cat: 'Movimiento' },
    { id: 'pulse', name: 'Pulso al BPM', cat: 'Ritmo' },
    { id: 'radial', name: 'Pulso radial', cat: 'Movimiento' },
    { id: 'gradient', name: 'Degradado', cat: 'Básico' },
    { id: 'sparkle', name: 'Chispas', cat: 'Aleatorio' },
    { id: 'zones', name: 'Zonas por color', cat: 'Básico' },
    { id: 'sweep', name: 'Barrido', cat: 'Movimiento' },
    { id: 'rainbow', name: 'Arcoíris', cat: 'Movimiento' },
    { id: 'breathe', name: 'Respiración', cat: 'Ritmo' },
    { id: 'strobe', name: 'Estrobo', cat: 'Ritmo' },
    { id: 'candle', name: 'Velas', cat: 'Boda' },
    { id: 'text', name: 'Texto', cat: 'Contenido' },
    { id: 'image', name: 'Logo / imagen', cat: 'Contenido' },
    { id: 'video', name: 'Video NDI', cat: 'Entrada' },
  ];

  // Fuente de 5x7: 5 columnas por letra, bit 0 = renglón de arriba
  const FONT = {
    ' ': [0, 0, 0, 0, 0], '!': [0, 0, 0x5f, 0, 0], '"': [0, 7, 0, 7, 0], '#': [0x14, 0x7f, 0x14, 0x7f, 0x14],
    '$': [0x24, 0x2a, 0x7f, 0x2a, 0x12], '%': [0x23, 0x13, 0x08, 0x64, 0x62], '&': [0x36, 0x49, 0x55, 0x22, 0x50],
    "'": [0, 5, 3, 0, 0], '(': [0, 0x1c, 0x22, 0x41, 0], ')': [0, 0x41, 0x22, 0x1c, 0], '*': [0x08, 0x2a, 0x1c, 0x2a, 0x08],
    '+': [0x08, 0x08, 0x3e, 0x08, 0x08], ',': [0, 0x50, 0x30, 0, 0], '-': [8, 8, 8, 8, 8], '.': [0, 0x60, 0x60, 0, 0],
    '/': [0x20, 0x10, 0x08, 0x04, 0x02], '0': [0x3e, 0x51, 0x49, 0x45, 0x3e], '1': [0, 0x42, 0x7f, 0x40, 0],
    '2': [0x42, 0x61, 0x51, 0x49, 0x46], '3': [0x21, 0x41, 0x45, 0x4b, 0x31], '4': [0x18, 0x14, 0x12, 0x7f, 0x10],
    '5': [0x27, 0x45, 0x45, 0x45, 0x39], '6': [0x3c, 0x4a, 0x49, 0x49, 0x30], '7': [0x01, 0x71, 0x09, 0x05, 0x03],
    '8': [0x36, 0x49, 0x49, 0x49, 0x36], '9': [0x06, 0x49, 0x49, 0x29, 0x1e], ':': [0, 0x36, 0x36, 0, 0],
    ';': [0, 0x56, 0x36, 0, 0], '=': [0x14, 0x14, 0x14, 0x14, 0x14], '?': [0x02, 0x01, 0x51, 0x09, 0x06],
    '@': [0x32, 0x49, 0x79, 0x41, 0x3e], A: [0x7e, 0x11, 0x11, 0x11, 0x7e], B: [0x7f, 0x49, 0x49, 0x49, 0x36],
    C: [0x3e, 0x41, 0x41, 0x41, 0x22], D: [0x7f, 0x41, 0x41, 0x22, 0x1c], E: [0x7f, 0x49, 0x49, 0x49, 0x41],
    F: [0x7f, 0x09, 0x09, 0x01, 0x01], G: [0x3e, 0x41, 0x41, 0x51, 0x32], H: [0x7f, 0x08, 0x08, 0x08, 0x7f],
    I: [0, 0x41, 0x7f, 0x41, 0], J: [0x20, 0x40, 0x41, 0x3f, 0x01], K: [0x7f, 0x08, 0x14, 0x22, 0x41],
    L: [0x7f, 0x40, 0x40, 0x40, 0x40], M: [0x7f, 0x02, 0x04, 0x02, 0x7f], N: [0x7f, 0x04, 0x08, 0x10, 0x7f],
    'Ñ': [0x7a, 0x09, 0x11, 0x22, 0x79], O: [0x3e, 0x41, 0x41, 0x41, 0x3e], P: [0x7f, 0x09, 0x09, 0x09, 0x06],
    Q: [0x3e, 0x41, 0x51, 0x21, 0x5e], R: [0x7f, 0x09, 0x19, 0x29, 0x46], S: [0x46, 0x49, 0x49, 0x49, 0x31],
    T: [0x01, 0x01, 0x7f, 0x01, 0x01], U: [0x3f, 0x40, 0x40, 0x40, 0x3f], V: [0x1f, 0x20, 0x40, 0x20, 0x1f],
    W: [0x7f, 0x20, 0x18, 0x20, 0x7f], X: [0x63, 0x14, 0x08, 0x14, 0x63], Y: [0x03, 0x04, 0x78, 0x04, 0x03],
    Z: [0x61, 0x51, 0x49, 0x45, 0x43], '♥': [0x0c, 0x1e, 0x3c, 0x1e, 0x0c],
  };
  const ACCENTS = { 'Á': 'A', 'É': 'E', 'Í': 'I', 'Ó': 'O', 'Ú': 'U', 'Ü': 'U', '¡': '!', '¿': '?' };

  function hex(c) {
    if (Array.isArray(c)) return c;
    const s = String(c || '#000000').replace('#', '');
    if (s.length !== 6) return [0, 0, 0];
    return [parseInt(s.slice(0, 2), 16), parseInt(s.slice(2, 4), 16), parseInt(s.slice(4, 6), 16)];
  }
  const mix = (a, b, k) => [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
  const clamp = (v, a, b) => (v < a ? a : v > b ? b : v);
  const fract = (v) => v - Math.floor(v);
  // número pseudoaleatorio estable a partir de dos números
  function hash(a, b) {
    let h = Math.imul((a * 1e6) | 0, 0x27d4eb2d) ^ Math.imul(b | 0, 0x165667b1);
    h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d);
    h ^= h >>> 12;
    return (h >>> 0) / 4294967296;
  }
  function hsv(h, s, v) {
    const i = Math.floor(h * 6), f = h * 6 - i;
    const p = v * (1 - s), q = v * (1 - f * s), t = v * (1 - (1 - f) * s);
    const r = [[v, t, p], [q, v, p], [p, v, t], [p, q, v], [t, p, v], [v, p, q]][((i % 6) + 6) % 6];
    return [r[0] * 255, r[1] * 255, r[2] * 255];
  }

  function position(dir, x, y, seed) {
    switch (dir) {
      case 'rl': return 1 - x;
      case 'tb': return y;
      case 'bt': return 1 - y;
      case 'center': return Math.min(1, Math.hypot(x - 0.5, (y - 0.5) * 0.8) * 2);
      case 'random': return seed;
      default: return x;
    }
  }

  // Mapa de texto: arreglo de columnas (cada una con 7 bits)
  const textCache = {};
  function textCols(text) {
    if (textCache[text]) return textCache[text];
    const cols = [];
    for (const ch0 of String(text || '').toUpperCase()) {
      const ch = ACCENTS[ch0] || ch0;
      const g = FONT[ch] || FONT['?'];
      cols.push(...g, 0);
    }
    textCache[text] = cols;
    return cols;
  }

  const imgCache = new WeakMap();
  function imageData(img) {
    if (!img || !img.data) return null;
    let d = imgCache.get(img);
    if (!d) {
      const bin = atob(img.data);
      d = new Uint8Array(bin.length);
      for (let i = 0; i < bin.length; i++) d[i] = bin.charCodeAt(i);
      imgCache.set(img, d);
    }
    return d;
  }

  /**
   * Color de un efecto en un punto.
   * effect: { kind, params }   x, y: 0..1   t: ms del servidor
   * ctx: { bpm, beatAt, seed, zoneColor, safety }
   * Devuelve [r,g,b] (0..255) o null si el color lo manda el servidor (video).
   */
  function color(effect, x, y, t, ctx) {
    if (!effect) return [0, 0, 0];
    const p = effect.params || {};
    const A = hex(p.colorA || '#64C4FF');
    const B = hex(p.colorB || '#000000');
    const speed = p.speed == null ? 1 : +p.speed;
    const size = clamp(p.size == null ? 0.3 : +p.size, 0.02, 2);
    const ts = t / 1000;
    const seed = ctx.seed || 0;
    const maxHz = (ctx.safety && ctx.safety.maxStrobeHz) || 3;
    let c;
    switch (effect.kind) {
      case 'solid': c = A; break;
      case 'wave': {
        const pos = position(p.direction, x, y, seed);
        c = mix(B, A, 0.5 + 0.5 * Math.sin(2 * Math.PI * (pos / size - speed * ts)));
        break;
      }
      case 'pulse': {
        const beat = 60000 / clamp(ctx.bpm || 120, 30, 300);
        const ph = fract((t - (ctx.beatAt || 0)) / beat);
        c = mix(B, A, Math.exp(-ph * 5));
        break;
      }
      case 'radial': {
        const d = Math.hypot(x - 0.5, (y - 0.5) * 0.8);
        c = mix(B, A, 0.5 + 0.5 * Math.cos(2 * Math.PI * (d / size - speed * ts)));
        break;
      }
      case 'gradient': {
        const pos = position(p.direction, x, y, seed);
        c = mix(B, A, 0.5 + 0.5 * Math.cos(Math.PI * fract(pos + speed * ts * 0.05) * 2));
        if (!speed) c = mix(A, B, pos);
        break;
      }
      case 'sparkle': {
        const rate = Math.min(Math.max(speed, 0.1) * 4, maxHz * 2);
        const slot = Math.floor(ts * rate + seed * 997);
        c = hash(seed, slot) < size ? A : B;
        break;
      }
      case 'zones': c = ctx.zoneColor ? hex(ctx.zoneColor) : A; break;
      case 'sweep': {
        const pos = position(p.direction, x, y, seed);
        const head = fract(speed * ts * 0.25) * (1 + size) - size / 2;
        const d = Math.abs(pos - head);
        c = mix(B, A, clamp(1 - d / (size / 2), 0, 1));
        break;
      }
      case 'rainbow': {
        const pos = position(p.direction, x, y, seed);
        c = hsv(fract(pos / Math.max(size * 3, 0.1) - speed * ts * 0.2), 0.85, 1);
        break;
      }
      case 'breathe': c = mix(B, A, 0.5 - 0.5 * Math.cos(2 * Math.PI * ts * speed * 0.25)); break;
      case 'strobe': {
        const hz = clamp(speed * 2, 0.2, maxHz);
        c = fract(ts * hz) < 0.5 ? A : B;
        break;
      }
      case 'candle': {
        const f = 0.75 + 0.12 * Math.sin(ts * 7.1 + seed * 50) + 0.08 * Math.sin(ts * 13.3 + seed * 91) + 0.05 * Math.sin(ts * 23.7 + seed * 17);
        c = mix([0, 0, 0], p.colorA ? A : [255, 150, 60], clamp(f, 0, 1));
        break;
      }
      case 'text': {
        const cols = textCols(p.text || '');
        const visible = 6 * 7; // 7 letras a lo ancho del venue
        const total = cols.length + visible;
        const off = speed ? (ts * speed * 8) % total : -(visible - cols.length) / 2;
        const col = Math.floor(x * visible + off) - (speed ? visible : 0);
        const row = Math.floor(((y - 0.18) / 0.64) * 7);
        const bits = col >= 0 && col < cols.length ? cols[col] : 0;
        c = row >= 0 && row < 7 && (bits >> row) & 1 ? A : B;
        break;
      }
      case 'image': {
        const img = p.image;
        const d = imageData(img);
        if (!d) { c = B; break; }
        const ix = clamp(Math.floor(x * img.w), 0, img.w - 1);
        const iy = clamp(Math.floor(y * img.h), 0, img.h - 1);
        const i = (iy * img.w + ix) * 3;
        c = [d[i], d[i + 1], d[i + 2]];
        break;
      }
      case 'video': return null;
      default: c = A;
    }
    // estrobo encima de cualquier efecto (canal 8 del DMX)
    if (p.strobe > 0) {
      const hz = clamp(p.strobe * maxHz, 0.2, maxHz);
      if (fract(ts * hz) >= 0.5) c = [0, 0, 0];
    }
    return c;
  }

  /** Brillo máximo de seguridad y redondeo */
  function finish(c, safety) {
    const k = safety && safety.maxBrightness != null ? safety.maxBrightness : 1;
    return [clamp(Math.round(c[0] * k), 0, 255), clamp(Math.round(c[1] * k), 0, 255), clamp(Math.round(c[2] * k), 0, 255)];
  }

  /**
   * El efecto que le toca a un lugar según el estado vivo: DMX de su zona, luego cue de su zona,
   * luego el general.
   */
  function pick(live, zone) {
    if (!live) return null;
    if (live.blackout) return { key: 'blackout', effect: { kind: 'solid', params: { colorA: '#000000' } }, at: 0, fade: 0.15 };
    if (live.dmx && zone && live.dmx[zone]) return { key: 'dmx:' + zone, effect: live.dmx[zone], at: 0, fade: 0.05, dmx: true };
    const a = (live.active && ((zone && live.active[zone]) || live.active['*'])) || null;
    if (!a) return null;
    return { key: (zone && live.active[zone] ? zone : '*') + '@' + a.at, effect: a.effect, at: a.at, fade: a.fade };
  }

  root.PCCFX = { KINDS, color, finish, pick, hex, mix, hash };
})(typeof window !== 'undefined' ? window : globalThis);
