// Tables in PROTOCOL.md §4 and §5. The effect simulation (Lighting section preview and thumbnails)
// is an approximation made by eye: it shows the idea of each effect, not the keyboard's exact frame.

const MODOS = {
  1: 'Static', 2: 'Breathing', 3: 'Neon', 4: 'Wave', 5: 'Ripple', 6: 'Starlight', 7: 'Snake', 8: 'Shadow',
  9: 'Converge', 10: 'Sine wave', 11: 'Kaleidoscope', 12: 'Line wave', 13: 'Per-key color', 14: 'Laser',
  15: 'Circle wave', 16: 'Dazzle', 17: 'Rain', 18: 'Meteor', 19: 'Fade on press', 20: 'Music',
  21: 'Screen color', 22: 'Music', 23: 'Train', 24: 'Fireworks', 66: 'Per-key animation',
};

const EFEITO = { 2: 'Respiração', 3: 'Onda', 4: 'Onda', 6: 'Onda', 7: 'Onda', 9: 'Onda', 10: 'Onda', 11: 'Onda', 12: 'Onda',
                 14: 'Onda', 15: 'Onda', 16: 'Onda', 17: 'Onda', 18: 'Onda', 5: 'Ripple', 8: 'Ripple', 19: 'Ripple' };

// low nibble of the option: 0–6 palette, 7 = RGB from bytes 5–7, 8 = multicolor
const PALETA = [['Red', [239, 68, 68]], ['Yellow', [234, 179, 8]], ['Green', [34, 197, 94]], ['Teal', [20, 184, 166]],
                ['Light blue', [56, 189, 248]], ['Blue', [37, 99, 235]], ['Purple', [147, 51, 234]]];

function nomeRgb([r, g, b]) {
  const max = Math.max(r, g, b), min = Math.min(r, g, b);
  if (max < 24) return 'Black';
  if (max - min < max * 0.18) return 'White';
  const d = max - min;
  let h = max === r ? ((g - b) / d) % 6 : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  h = (h * 60 + 360) % 360;
  if (h < 15 || h >= 335) return 'Red';
  if (h < 40) return 'Orange';
  if (h < 70) return 'Yellow';
  if (h < 160) return 'Green';
  if (h < 190) return 'Cyan';
  if (h < 255) return 'Blue';
  if (h < 290) return 'Purple';
  return 'Pink';
}
export { nomeRgb };

export function lerLuz(l) {
  const tipo = l.opcao & 15;
  let nome, rgb;
  if (tipo === 8) { nome = 'Multicolor'; rgb = null; }
  else if (tipo === 7) { rgb = daLed(l.rgb); nome = nomeRgb(rgb); }
  else if (PALETA[tipo]) { [nome, rgb] = PALETA[tipo]; }
  else { rgb = daLed(l.rgb); nome = nomeRgb(rgb); }
  // per-key drawing and animation don't have a single color: the name says which it is, and the swatch is multicolor
  if (l.modo === 13) return { modo: `Drawing ${((l.opcao >> 4) & 3) + 1}`, efeito: 'Fixo', nome: '', rgb: null, brilho: Math.min(4, l.brilho) };
  if (l.modo === 66) return { modo: 'Animation', efeito: 'Onda', nome: '', rgb: null, brilho: Math.min(4, l.brilho) };
  return { modo: MODOS[l.modo] || `Mode ${l.modo}`, efeito: EFEITO[l.modo] || 'Fixo', nome, rgb, brilho: Math.min(4, l.brilho) };
}

// ---------------- Lighting section ----------------

// ---------- color on screen × color on the LED ----------
// The LED has no brightness correction (gamma) like a monitor: a 68 out of 255, dark on screen, lights the LED at ~27%
// and mixes white into the color. That is why RGB going to the keyboard goes through paraLed, and what comes back through daLed.
// led: the RGB the swatches send when sending in RGB (music, side strip, drawings). Provisional: these are
// guesses to get close to the factory color (nibble), whose RGB was never measured. Checked by eye on
// 2026-12-03: red 255,0,0 in Music and in the drawing matches the factory red of Static. The others don't.
const LED = [[255, 0, 0], [255, 150, 0], [0, 255, 0], [0, 255, 150], [0, 160, 255], [0, 0, 255], [150, 0, 255]];
const GAMA = 2.2;

// swatch colors: the keyboard's 7 factory colors (same order as the nibble) and the user's white
export const CORES = [...PALETA.map(([nome, rgb], i) => ({ nome, rgb, led: LED[i], nibble: i })),
                      { nome: 'White', rgb: [255, 255, 255], led: [255, 255, 255], nibble: null }];

const mesma = (a, b) => a[0] === b[0] && a[1] === b[1] && a[2] === b[2];
// screen color → LED RGB: a known swatch goes with its value; the rest, with gamma
export function paraLed(rgb) {
  const c = CORES.find(c => mesma(c.rgb, rgb));
  return c ? [...c.led] : rgb.map(v => Math.round(255 * Math.pow(v / 255, GAMA)));
}
// LED RGB → screen color (the inverse)
// The firmware lowers gray/white (R = G = B) above B4 to B4 B4 B4 (PROTOCOL.md §4): that is the brightest
// white the keyboard lights, so it shows as White
export function daLed(rgb) {
  if (rgb[0] === rgb[1] && rgb[1] === rgb[2] && rgb[0] >= 0xB4) return [255, 255, 255];
  const c = CORES.find(c => mesma(c.led, rgb));
  return c ? [...c.rgb] : rgb.map(v => Math.round(255 * Math.pow(v / 255, 1 / GAMA)));
}

// cor: accepts a color; vel: has speed; dir: directions (high nibble); reage: needs a key press
export const EFEITOS = [
  // the K86 has no off mode: "Off" is brightness 0 on the current effect (PROTOCOL.md §4)
  { m: 'off', nome: 'Off', desligado: true },
  { m: 1, nome: 'Static', cor: true },
  { m: 2, nome: 'Breathing', cor: true, vel: true },
  { m: 3, nome: 'Neon', vel: true },
  { m: 4, nome: 'Wave', cor: true, vel: true, dir: ['Right', 'Left', 'Down', 'Up'] },
  { m: 5, nome: 'Ripple', cor: true, vel: true, reage: true },
  { m: 6, nome: 'Starlight', cor: true, vel: true },
  { m: 7, nome: 'Snake', cor: true, vel: true, dir: ['Zigzag', 'Around'] },
  { m: 8, nome: 'Shadow', cor: true, vel: true, reage: true },
  { m: 9, nome: 'Converge', cor: true, vel: true },
  { m: 10, nome: 'Sine wave', cor: true, vel: true },
  { m: 11, nome: 'Kaleidoscope', cor: true, vel: true, dir: ['Outward', 'Inward'] },
  { m: 12, nome: 'Line wave', cor: true, vel: true, dir: ['Right', 'Left'] },
  { m: 14, nome: 'Laser', cor: true, vel: true, reage: true },
  { m: 15, nome: 'Circle wave', cor: true, vel: true, dir: ['Counterclockwise', 'Clockwise'] },
  { m: 16, nome: 'Dazzle', cor: true, vel: true },   // the official app writes color (7) or multicolor (8) on Dazzle
  { m: 17, nome: 'Rain', cor: true, vel: true },
  { m: 18, nome: 'Meteor', cor: true, vel: true },
  { m: 19, nome: 'Fade on press', cor: true, vel: true, reage: true },
  { m: 20, nome: 'Music', cor: true, musica: true },
  // drawings (mode 13) and per-key animation (mode 66) together in one item: what the user paints, not a ready-made effect
  { m: 'custom', nome: 'Custom', custom: true },
];
export const efeitoDe = m => EFEITOS.find(e => e.m === (m === 22 ? 20 : m === 13 || m === 66 ? 'custom' : m));

// music styles (high nibble): PROTOCOL.md §6
export const ESTILOS = ['Standing', 'Falling', 'Crossed'];

// side strip, cmd 8 (PROTOCOL.md §5): speed is direct (4 = fastest)
export const LATERAIS = [
  { m: 0, nome: 'Off' },
  { m: 1, nome: 'Static', cor: true },
  { m: 2, nome: 'Breathing', cor: true, vel: true },
  { m: 3, nome: 'Neon', vel: true },
  { m: 4, nome: 'Wave', cor: true, vel: true, dir: ['Back to front', 'Front to back'] },
  { m: 5, nome: 'Snake', cor: true, vel: true },
];
export const lateralDe = m => LATERAIS.find(e => e.m === m);

// the main light's speed is reversed: 0 = fastest. Provisional: the real order has not
// been measured yet (PROTOCOL.md §4, vel_rampa.py test); for now it is 4 − speed, from 0 to 4.
export const velTela = bruta => 4 - Math.min(4, bruta);
export const velBruta = tela => 4 - tela;

// side strip palette through Fn + V (nibble 0–6), approximate: PROTOCOL.md §5
const PALETA_LATERAL = [[239, 68, 68], [249, 115, 22], [234, 179, 8], [34, 197, 94], [6, 182, 212], [37, 99, 235], [217, 70, 239]];

// light color: [r,g,b] or null (multicolor); a palette nibble becomes the swatch's RGB.
// Music: nibble 4 = chosen color, 0 = multicolor (PROTOCOL.md §6).
export function corDe(l, lateral = false) {
  const t = l.opcao & 15;
  if (t === 8) return null;
  if (lateral) return t < 7 ? PALETA_LATERAL[t] : daLed(l.rgb);
  if (efeitoDe(l.modo)?.musica) return t === 0 ? null : daLed(l.rgb);
  if (t < 7) return PALETA[t][1];
  return daLed(l.rgb);
}

export function hueRgb(h) { const f = n => { const k = (n + h/30) % 12; return Math.round(255 * (.5 - .5*Math.max(-1, Math.min(k-3, 9-k, 1)))); }; return [f(0), f(8), f(4)]; }

// stable pseudo-random number per key
function rnd(n) { const x = Math.sin(n * 127.1 + 311.7) * 43758.5453; return x - Math.floor(x); }
const VEL = [.35, .55, .8, 1.1, 1.5];
const sino = (d, l) => Math.exp(-(d * d) / (2 * l * l));

// Main light scene. cfg: { m, vel (0–4 on screen), dir, rgb (null = multicolor), brilho (0–4),
// desenho ({ code: [r,g,b] }), barras (32 from 0 to 6) }. toques(): [{ x, y, code, t0 }] in seconds.
// Returns cor(k, t) → [r, g, b, a], with k = { x, y (0–1), code, i, fila (0–5) }.
// the two scenes of what is on the keyboard now (keys and side strip), as the Lighting preview builds them;
// Home uses them to paint its drawing with the same colors
export function cenasAgora(luz, lat, L, toques = () => []) {
  const lateralApagada = [20, 21, 22].includes(luz.modo); // music and screen color turn the side strip off (PROTOCOL.md §5)
  return {
    teclas: cena({ m: luz.modo, vel: velTela(luz.vel), dir: luz.opcao >> 4, rgb: corDe(luz), brilho: luz.brilho,
                   desenho: L.desenhos[(luz.opcao >> 4) & 3], anim: L.anim, get barras() { return L.barras; } }, toques),
    lateral: cenaLateral({ m: lateralApagada ? 0 : lat.modo, vel: Math.min(4, lat.vel), dir: lat.opcao >> 4, rgb: corDe(lat, true), brilho: lat.brilho }),
  };
}

export function cena(cfg, toques = () => []) {
  const sp = VEL[cfg.vel ?? 2] ?? .8, multi = !cfg.rgb, dir = cfg.dir ?? 0;
  const brilho = Math.pow((cfg.brilho ?? 4) / 4, .8);
  const c = h => (multi ? hueRgb(((h % 360) + 360) % 360) : cfg.rgb);
  const efeito = (k, t) => {
    const T = t * sp, { x, y } = k;
    switch (cfg.m) {
      case 1: return [c(x * 300), 1];
      case 2: return [multi ? hueRgb(Math.floor(T / 3) * 60 % 360) : cfg.rgb, .08 + .92 * (.5 - .5 * Math.cos(2 * Math.PI * T / 3))];
      case 3: return [hueRgb(T * 40 % 360), 1];
      case 4: {
        const p = [x - T * .4, x + T * .4, y - T * .4, y + T * .4][dir] ?? x;
        return multi ? [c(p * 360), 1] : [cfg.rgb, .15 + .85 * (.5 + .5 * Math.sin(2 * Math.PI * p * 1.2))];
      }
      case 5: case 14: {
        let a = .04;
        for (const r of toques()) {
          const age = t - r.t0; if (age < 0 || age > 1.6) continue;
          const front = age * .9 * sp;
          if (cfg.m === 5) a += sino(Math.hypot(x - r.x, (y - r.y) * .4) - front, .04) * (1 - age / 1.6);
          else if (Math.abs(y - r.y) < .08) a += sino(Math.abs(x - r.x) - front * 1.4, .03) * (1 - age / 1.6);
        }
        return [c(x * 300 + t * 40), Math.min(1, a)];
      }
      case 6: return [multi ? hueRgb(rnd(k.i) * 360) : cfg.rgb, Math.pow(Math.max(0, Math.sin(2 * Math.PI * (T * .5 + rnd(k.i)))), 6)];
      case 7: {
        let s;
        if (dir === 1) s = (Math.atan2((y - .5) * .4, x - .5) / (2 * Math.PI) + .5) * 6;
        else s = k.fila + (k.fila % 2 ? 1 - x : x);
        const d = ((T * .8) % 6) - s, dd = d < 0 ? d + 6 : d;
        return [c(s * 60), dd < .7 ? 1 - dd / .7 : 0];
      }
      case 8: case 19: {
        let a = 0;
        for (const r of toques()) {
          if (r.code !== k.code) continue;
          const age = t - r.t0; if (age >= 0) a = Math.max(a, Math.exp(-age * 2 * sp));
        }
        return cfg.m === 8 ? [c(x * 300), a] : [c(x * 300), 1 - a];
      }
      case 9: {
        const p = (T * .5) % 1, d = Math.min(Math.abs(x - p * .5), Math.abs(1 - x - p * .5));
        return [c(p * 360), .08 + sino(d, .05)];
      }
      case 10: {
        const yl = .5 + .35 * Math.sin(2 * Math.PI * (x * 1.5 - T * .5));
        return [c(x * 360), .05 + sino(y - yl, .12)];
      }
      case 11: {
        const r = Math.hypot(x - .5, (y - .5) * .4), p = r * 3 + (dir === 1 ? T * .6 : -T * .6);
        return multi ? [c(p * 360), 1] : [cfg.rgb, .2 + .8 * (.5 + .5 * Math.sin(2 * Math.PI * p))];
      }
      case 12: {
        const p = ((T * .45) % 1.2) - .1, px = dir === 1 ? 1 - p : p;
        return [c(T * 60), .08 + sino(x - px, .04)];
      }
      case 13: { const v = cfg.desenho?.[k.code]; return v ? [daLed(v), v[0] + v[1] + v[2] > 0 ? 1 : 0] : [[148, 163, 184], .25]; } // L.desenhos stores the LED RGB; black = key off
      case 15: {
        const a = Math.atan2((y - .5) * .4, x - .5) / (2 * Math.PI) + .5, p = a + (dir === 1 ? -T * .3 : T * .3);
        const f = ((p % 1) + 1) % 1;
        return multi ? [c(p * 360), 1] : [cfg.rgb, .15 + .85 * f * f * f];
      }
      case 16: {
        // each key changes color (multicolor) or intensity (one color) in jumps
        const r = rnd(k.i + Math.floor(T * 2) * 131);
        return multi ? [hueRgb(r * 360), 1] : [cfg.rgb, .15 + .85 * r];
      }
      case 17: {
        const col = Math.floor(x * 18), drop = ((T * .7 + rnd(col)) % 1) * 1.3 - .15, d = drop - y;
        return [c(col * 20), d >= 0 ? Math.exp(-d * 6) * (d < .5 ? 1 : 0) : sino(d, .04)];
      }
      case 18: {
        const head = ((T * .5 + rnd(k.fila * 7)) % 1) * 1.4 - .2, d = head - x;
        return [c(head * 300), d >= 0 && d < .28 ? 1 - d / .28 : 0];
      }
      case 20: case 22: {
        const b = cfg.barras?.[Math.min(31, Math.floor(x * 32))] ?? 0;
        return [c(x * 300), 5 - k.fila < b ? 1 : 0];
      }
      case 66: {
        // the animation saved in the app (LED RGB, like animacao.json); without it, random colors
        const q = cfg.anim?.quadros;
        if (!q?.length) return [hueRgb(rnd(k.i * 3 + Math.floor(t * 2)) * 360), .9];
        const v = q[Math.floor(t * 100 / (cfg.anim.pausa || 50)) % q.length]?.[k.code];
        return v ? [daLed(v), v[0] + v[1] + v[2] > 0 ? 1 : 0] : [[0, 0, 0], 0];
      }
      default: return [[148, 163, 184], .3];
    }
  };
  return (k, t) => { const [rgb, a] = efeito(k, t); return [rgb[0], rgb[1], rgb[2], Math.max(0, Math.min(1, a)) * brilho]; };
}

// Side strip scene: cor(s, t) with s = 0 (back) … 1 (front).
export function cenaLateral(cfg) {
  const sp = VEL[cfg.vel ?? 2] ?? .8, multi = !cfg.rgb, ligada = cfg.m > 0 && (cfg.brilho ?? 4) > 0;
  const c = h => (multi ? hueRgb(((h % 360) + 360) % 360) : cfg.rgb);
  return (s, t) => {
    if (!ligada) return [0, 0, 0, 0];
    const T = t * sp;
    let rgb, a = 1;
    switch (cfg.m) {
      case 1: rgb = c(s * 240); break;
      case 2: rgb = c(Math.floor(T / 3) * 60); a = .08 + .92 * (.5 - .5 * Math.cos(2 * Math.PI * T / 3)); break;
      case 3: rgb = hueRgb(T * 40 % 360); break;
      case 4: { const p = cfg.dir === 1 ? s - T * .5 : s + T * .5; rgb = c(p * 360); if (!multi) a = .15 + .85 * (.5 + .5 * Math.sin(2 * Math.PI * p)); break; }
      case 5: { const d = ((T * .6) % 1.4) - (1 - s); rgb = c(s * 200); a = d >= 0 && d < .35 ? 1 - d / .35 : 0; break; }
      default: rgb = [148, 163, 184];
    }
    return [rgb[0], rgb[1], rgb[2], a];
  };
}

// A single clock for all of the section's animations: ~30 frames per second, stopped when nothing draws.
const desenhos = new Set();
let raf = 0, ultimo = 0;
const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
function tique(ms) {
  raf = desenhos.size ? requestAnimationFrame(tique) : 0;
  if (ms - ultimo < 32) return;
  ultimo = ms;
  for (const f of desenhos) f(ms / 1000);
}
// with reduced motion, draws once at a fixed instant and does not animate
export function animar(f) {
  if (reduce) { f(1.2); return { parar() {}, agora() { f(1.2); } }; }
  desenhos.add(f);
  if (!raf) raf = requestAnimationFrame(tique);
  return { parar() { desenhos.delete(f); }, agora() { f(performance.now() / 1000); } };
}
