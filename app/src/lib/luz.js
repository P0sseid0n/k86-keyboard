// Tabelas em PROTOCOL.md §4 e §5. A simulação dos efeitos (prévia e miniaturas da seção Lighting)
// é uma aproximação feita a olho: mostra a ideia de cada efeito, não o quadro exato do teclado.

const MODOS = {
  1: 'Static', 2: 'Breathing', 3: 'Neon', 4: 'Wave', 5: 'Ripple', 6: 'Starlight', 7: 'Snake', 8: 'Shadow',
  9: 'Converge', 10: 'Sine wave', 11: 'Kaleidoscope', 12: 'Line wave', 13: 'Per-key color', 14: 'Laser',
  15: 'Circle wave', 16: 'Dazzle', 17: 'Rain', 18: 'Meteor', 19: 'Fade on press', 20: 'Music',
  21: 'Screen color', 22: 'Music', 23: 'Train', 24: 'Fireworks', 66: 'Per-key animation',
};

const EFEITO = { 2: 'Respiração', 3: 'Onda', 4: 'Onda', 6: 'Onda', 7: 'Onda', 9: 'Onda', 10: 'Onda', 11: 'Onda', 12: 'Onda',
                 14: 'Onda', 15: 'Onda', 16: 'Onda', 17: 'Onda', 18: 'Onda', 5: 'Ripple', 8: 'Ripple', 19: 'Ripple' };

// nibble baixo da opção: 0–6 paleta, 7 = RGB dos bytes 5–7, 8 = multicolorida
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
  // desenho e animação por tecla não têm uma cor só: o nome diz qual é, e a amostra fica multicolorida
  if (l.modo === 13) return { modo: `Drawing ${((l.opcao >> 4) & 3) + 1}`, efeito: 'Fixo', nome: '', rgb: null, brilho: Math.min(4, l.brilho) };
  if (l.modo === 66) return { modo: 'Animation', efeito: 'Onda', nome: '', rgb: null, brilho: Math.min(4, l.brilho) };
  return { modo: MODOS[l.modo] || `Mode ${l.modo}`, efeito: EFEITO[l.modo] || 'Fixo', nome, rgb, brilho: Math.min(4, l.brilho) };
}

// ---------------- Seção Lighting ----------------

// ---------- cor na tela × cor no LED ----------
// O LED não tem a correção de brilho (gama) do monitor: um 68 de 255, escuro na tela, acende o LED a ~27%
// e mistura branco na cor. Por isso o que vai em RGB para o teclado passa por paraLed, e o que volta dele por daLed.
// led: o RGB que as amostras mandam quando o envio é em RGB (música, lateral, desenhos). Provisório: são
// suposições para chegar perto da cor de fábrica (nibble), que nunca teve o RGB medido. Conferido a olho em
// 03/12/2026: o vermelho 255,0,0 na Music e no desenho fica igual ao vermelho de fábrica do Static. As outras, não.
const LED = [[255, 0, 0], [255, 150, 0], [0, 255, 0], [0, 255, 150], [0, 160, 255], [0, 0, 255], [150, 0, 255]];
const GAMA = 2.2;

// cores da amostra: as 7 de fábrica do teclado (mesma ordem do nibble) e o branco do estado do usuário
export const CORES = [...PALETA.map(([nome, rgb], i) => ({ nome, rgb, led: LED[i], nibble: i })),
                      { nome: 'White', rgb: [255, 255, 255], led: [255, 255, 255], nibble: null }];

const mesma = (a, b) => a[0] === b[0] && a[1] === b[1] && a[2] === b[2];
// cor da tela → RGB do LED: amostra conhecida vai com o valor dela; o resto, com gama
export function paraLed(rgb) {
  const c = CORES.find(c => mesma(c.rgb, rgb));
  return c ? [...c.led] : rgb.map(v => Math.round(255 * Math.pow(v / 255, GAMA)));
}
// RGB do LED → cor da tela (o inverso)
// O firmware rebaixa o cinza/branco (R = G = B) acima de B4 para B4 B4 B4 (PROTOCOL.md §4): esse é o branco
// mais forte que o teclado acende, então aparece como White
export function daLed(rgb) {
  if (rgb[0] === rgb[1] && rgb[1] === rgb[2] && rgb[0] >= 0xB4) return [255, 255, 255];
  const c = CORES.find(c => mesma(c.led, rgb));
  return c ? [...c.rgb] : rgb.map(v => Math.round(255 * Math.pow(v / 255, 1 / GAMA)));
}

// cor: aceita cor; vel: tem velocidade; dir: direções (nibble alto); reage: precisa de tecla apertada
export const EFEITOS = [
  // o K86 não tem modo desligado: "Off" é o brilho 0 no efeito atual (PROTOCOL.md §4)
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
  { m: 16, nome: 'Dazzle', cor: true, vel: true },   // o app oficial grava cor (7) ou multicolorida (8) no Dazzle
  { m: 17, nome: 'Rain', cor: true, vel: true },
  { m: 18, nome: 'Meteor', cor: true, vel: true },
  { m: 19, nome: 'Fade on press', cor: true, vel: true, reage: true },
  { m: 20, nome: 'Music', cor: true, musica: true },
  // desenhos (modo 13) e animação por tecla (modo 66) juntos num item: o que a pessoa pinta, não efeito pronto
  { m: 'custom', nome: 'Custom', custom: true },
];
export const efeitoDe = m => EFEITOS.find(e => e.m === (m === 22 ? 20 : m === 13 || m === 66 ? 'custom' : m));

// estilos da música (nibble alto): PROTOCOL.md §6
export const ESTILOS = ['Standing', 'Falling', 'Crossed'];

// luz lateral, cmd 8 (PROTOCOL.md §5): a velocidade é direta (4 = mais rápida)
export const LATERAIS = [
  { m: 0, nome: 'Off' },
  { m: 1, nome: 'Static', cor: true },
  { m: 2, nome: 'Breathing', cor: true, vel: true },
  { m: 3, nome: 'Neon', vel: true },
  { m: 4, nome: 'Wave', cor: true, vel: true, dir: ['Back to front', 'Front to back'] },
  { m: 5, nome: 'Snake', cor: true, vel: true },
];
export const lateralDe = m => LATERAIS.find(e => e.m === m);

// a velocidade da luz principal vai ao contrário: 0 = mais rápida. Provisório: a ordem real ainda
// não foi medida (PROTOCOL.md §4, teste vel_rampa.py); por ora vale 4 − velocidade, de 0 a 4.
export const velTela = bruta => 4 - Math.min(4, bruta);
export const velBruta = tela => 4 - tela;

// paleta da lateral pelo Fn + V (nibble 0–6), aproximada: PROTOCOL.md §5
const PALETA_LATERAL = [[239, 68, 68], [249, 115, 22], [234, 179, 8], [34, 197, 94], [6, 182, 212], [37, 99, 235], [217, 70, 239]];

// cor da luz: [r,g,b] ou null (multicolorida); nibble de paleta vira o RGB da amostra.
// Música: nibble 4 = cor escolhida, 0 = multicolorida (PROTOCOL.md §6).
export function corDe(l, lateral = false) {
  const t = l.opcao & 15;
  if (t === 8) return null;
  if (lateral) return t < 7 ? PALETA_LATERAL[t] : daLed(l.rgb);
  if (efeitoDe(l.modo)?.musica) return t === 0 ? null : daLed(l.rgb);
  if (t < 7) return PALETA[t][1];
  return daLed(l.rgb);
}

export function hueRgb(h) { const f = n => { const k = (n + h/30) % 12; return Math.round(255 * (.5 - .5*Math.max(-1, Math.min(k-3, 9-k, 1)))); }; return [f(0), f(8), f(4)]; }

// número pseudoaleatório estável por chave
function rnd(n) { const x = Math.sin(n * 127.1 + 311.7) * 43758.5453; return x - Math.floor(x); }
const VEL = [.35, .55, .8, 1.1, 1.5];
const sino = (d, l) => Math.exp(-(d * d) / (2 * l * l));

// Cena da luz principal. cfg: { m, vel (0–4 da tela), dir, rgb (null = multicolorida), brilho (0–4),
// desenho ({ código: [r,g,b] }), barras (32 de 0 a 6) }. toques(): [{ x, y, code, t0 }] em segundos.
// Devolve cor(k, t) → [r, g, b, a], com k = { x, y (0–1), code, i, fila (0–5) }.
// as duas cenas do que está no teclado agora (teclas e lateral), como a prévia da Lighting monta;
// a Home usa para pintar o desenho dela com as mesmas cores
export function cenasAgora(luz, lat, L, toques = () => []) {
  const lateralApagada = [20, 21, 22].includes(luz.modo); // música e cor da tela apagam a lateral (PROTOCOL.md §5)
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
      case 13: { const v = cfg.desenho?.[k.code]; return v ? [daLed(v), v[0] + v[1] + v[2] > 0 ? 1 : 0] : [[148, 163, 184], .25]; } // L.desenhos guarda o RGB do LED; preto = tecla apagada
      case 15: {
        const a = Math.atan2((y - .5) * .4, x - .5) / (2 * Math.PI) + .5, p = a + (dir === 1 ? -T * .3 : T * .3);
        const f = ((p % 1) + 1) % 1;
        return multi ? [c(p * 360), 1] : [cfg.rgb, .15 + .85 * f * f * f];
      }
      case 16: {
        // cada tecla troca de cor (multicolorida) ou de intensidade (uma cor) aos saltos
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
        // a animação guardada no app (RGB do LED, como o animacao.json); sem ela, cores soltas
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

// Cena da luz lateral: cor(s, t) com s = 0 (atrás) … 1 (frente).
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

// Um só relógio para todas as animações da seção: ~30 quadros por segundo, parado quando nada desenha.
const desenhos = new Set();
let raf = 0, ultimo = 0;
const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
function tique(ms) {
  raf = desenhos.size ? requestAnimationFrame(tique) : 0;
  if (ms - ultimo < 32) return;
  ultimo = ms;
  for (const f of desenhos) f(ms / 1000);
}
// com reduced motion, desenha uma vez num instante fixo e não anima
export function animar(f) {
  if (reduce) { f(1.2); return { parar() {}, agora() { f(1.2); } }; }
  desenhos.add(f);
  if (!raf) raf = requestAnimationFrame(tique);
  return { parar() { desenhos.delete(f); }, agora() { f(performance.now() / 1000); } };
}
