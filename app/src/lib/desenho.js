// ler() devolve { off, ledoff, win, wasd, caps, efeito, rgb (null = multicolorida), brilho }

const U = 50, G = 5, PAD = 22, TOP = .5;
import { criarGiro } from './giro.js';

const ns = 'http://www.w3.org/2000/svg';
const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;

// [rótulo, largura, código do navegador, cinza?]
const R0 = [['Esc',1,'Escape',1],['_leds',1],['F1',1,'F1'],['F2',1,'F2'],['F3',1,'F3'],['F4',1,'F4'],['_',.5],
            ['F5',1,'F5',1],['F6',1,'F6',1],['F7',1,'F7',1],['F8',1,'F8',1],['_',.5],['F9',1,'F9'],['F10',1,'F10'],['F11',1,'F11'],['F12',1,'F12'],['_',.25],['_screen',3]];
const MAIN = [
  [['`',1,'Backquote'],['1',1,'Digit1'],['2',1,'Digit2'],['3',1,'Digit3'],['4',1,'Digit4'],['5',1,'Digit5'],['6',1,'Digit6'],['7',1,'Digit7'],['8',1,'Digit8'],['9',1,'Digit9'],['0',1,'Digit0'],['-',1,'Minus'],['=',1,'Equal'],['⟵',2,'Backspace',1]],
  [['Tab',1.5,'Tab',1],['Q',1,'KeyQ'],['W',1,'KeyW'],['E',1,'KeyE'],['R',1,'KeyR'],['T',1,'KeyT'],['Y',1,'KeyY'],['U',1,'KeyU'],['I',1,'KeyI'],['O',1,'KeyO'],['P',1,'KeyP'],['[',1,'BracketLeft'],[']',1,'BracketRight'],['\\',1.5,'Backslash',1]],
  [['Caps',1.75,'CapsLock',1],['A',1,'KeyA'],['S',1,'KeyS'],['D',1,'KeyD'],['F',1,'KeyF'],['G',1,'KeyG'],['H',1,'KeyH'],['J',1,'KeyJ'],['K',1,'KeyK'],['L',1,'KeyL'],[';',1,'Semicolon'],["'",1,'Quote'],['Enter',2.25,'Enter']],
  [['Shift',2.25,'ShiftLeft',1],['Z',1,'KeyZ'],['X',1,'KeyX'],['C',1,'KeyC'],['V',1,'KeyV'],['B',1,'KeyB'],['N',1,'KeyN'],['M',1,'KeyM'],[',',1,'Comma'],['.',1,'Period'],['/',1,'Slash'],['Shift',2.75,'ShiftRight',1]],
  [['Ctrl',1.25,'ControlLeft',1],['Win',1.25,'MetaLeft',1],['Alt',1.25,'AltLeft',1],['',6.25,'Space'],['Alt',1.25,'AltRight',1],['Fn',1.25,'_fn',1],['☰',1.25,'ContextMenu',1],['Ctrl',1.25,'ControlRight',1]],
];
const NAV = [
  [['PrtSc','PrintScreen'],['ScrLk','ScrollLock'],['Pause','Pause']],
  [['Ins','Insert'],['Home','Home'],['PgUp','PageUp']],
  [['Del','Delete'],['End','End'],['PgDn','PageDown']],
  [null,['↑','ArrowUp'],null],
  [['←','ArrowLeft'],['↓','ArrowDown'],['→','ArrowRight']],
];
const WASD = { KeyW: '↑', KeyA: '←', KeyS: '↓', KeyD: '→' };
// setas como nas teclas de verdade (foto IMG_4500): ponta triangular cheia e haste curta e grossa.
// Ficam no alto e no centro, como todos os rótulos. Valor: o ângulo.
export const SETAS = { ArrowUp: 0, ArrowDown: 180, ArrowLeft: -90, ArrowRight: 90 };
export const SETA = 'M0 -5.5L5 .2H2V5.5H-2V.2H-5Z'; // apontando para cima, centrada em (0, 0)

// posição de cada tecla em unidades de tecla (largura total 18,25, 6 fileiras): miniaturas da seção Lighting
export function layoutTeclas() {
  const out = [];
  let x = 0;
  for (const [l, w, code] of R0) {
    if (l === '_' || l === '_leds' || l === '_screen') { x += w; continue; }
    out.push({ code, x, y: 0, w, l }); x += w;
  }
  MAIN.forEach((row, r) => { let x = 0; row.forEach(([l, w, code]) => { out.push({ code, x, y: r + 1 + TOP, w, l }); x += w; }); });
  NAV.forEach((row, r) => row.forEach((k, c) => { if (k) out.push({ code: k[1], x: 15.25 + c, y: r + 1 + TOP, w: 1, l: k[0] }); }));
  return out;
}
export const LARGURA = 18.25, ALTURA = 6 + TOP;

let clipN = 0; // ids únicos do recorte da tela (a Home e a Lighting têm cada uma um desenho)
function el(tag, attrs, parent) {
  const e = document.createElementNS(ns, tag);
  for (const k in attrs) e.setAttribute(k, attrs[k]);
  parent && parent.appendChild(e);
  return e;
}
function hueRgb(h) { const f = n => { const k = (n + h/30) % 12; return Math.round(255 * (.5 - .5*Math.max(-1, Math.min(k-3, 9-k, 1)))); }; return [f(0), f(8), f(4)]; }

// viva (prévia das cores, na Lighting e na Home): { cor: () => (k, t) → [r,g,b,a], lateral: () => (s, t) → [r,g,b,a], toque(k),
//   spill: true para manter também o brilho de fundo (Home) }.
// Com ela, cada tecla ganha um halo na cor do efeito simulado e as duas laterais acendem.
export function criarDesenho({ svg, spill, app, tela, ler, abrirTela, viva = null }) {
  const keys = {};
  const L = { base: 0, lit: true, ripples: [], raf: 0, W: 1, boot: 0 };
  const sctx = spill.getContext('2d');
  let s = ler();

  // rótulos no alto e no centro da tecla
  function addKey(x, y, w, label, code, gray) {
    const kw = w*U - G, kh = U - G;
    const g = el('g', { class: 'key' }, svg);
    g._cx = x + kw/2; g._cy = y + kh/2;
    if (viva) {
      const fila = y === PAD ? 0 : Math.round((y - PAD) / U - TOP);
      g._k = { x: (g._cx - PAD) / (18.25*U), y: fila / 5, fila, code, i: Object.keys(keys).length };
      g._glow = el('rect', { x: x-2.5, y: y-2.5, width: kw+5, height: kh+5, rx: 7, fill: '#000', opacity: 0 }, g);
    }
    const cap = el('rect', { class: 'cap', x, y, width: kw, height: kh, rx: 5, fill: gray ? '#cbd5e1' : '#ffffff', stroke: '#020617', 'stroke-width': 1.2 }, g);
    const fs = label.length > 2 ? 11 : 14;
    let t;
    if (code in SETAS) { // não SETAS[code]: o ângulo da ↑ é 0
      const pos = el('g', { transform: `translate(${x + kw/2} ${y + 14}) rotate(${SETAS[code]})` }, g);
      t = el('path', { class: 'lg', d: SETA, fill: '#020617' }, pos);
    } else {
      t = el('text', { class: 'lg', x: x + kw/2, y: y+19, 'text-anchor': 'middle', 'font-size': fs, 'font-weight': 600, fill: '#020617' }, g); t.textContent = label;
    }
    g._cap = cap; g._lg = t; g._gray = gray; g._label = label;
    if (WASD[code]) { const a = el('text', { class: 'lg hide', x: x + kw/2, y: y+19, 'text-anchor': 'middle', 'font-size': 15, 'font-weight': 600, fill: '#fff' }, g); a.textContent = WASD[code]; g._alt = a; }
    if (code === 'MetaLeft') g._strike = el('line', { class: 'strike', x1: x+7, y1: y+kh-8, x2: x+kw-7, y2: y+8, stroke: '#fff', 'stroke-width': 2.5, 'stroke-linecap': 'round' }, g);
    if (code) keys[code] = g;
  }

  const W = 18.25*U + PAD*2, H = (6 + TOP)*U + PAD*2;
  svg.setAttribute('viewBox', `0 0 ${W} ${H}`); L.W = W;
  el('rect', { x: 1, y: 1, width: W-2, height: H-2, rx: 16, fill: '#fff', stroke: '#020617', 'stroke-width': 2 }, svg);
  // luz lateral: um brilho que vaza pela borda de cada lado da carcaça, de trás (em cima) para a frente
  // (embaixo). Sem peças no desenho: apagada, o teclado é o original.
  // São faixas finas coladas na borda, desfocadas; vêm logo depois da carcaça, então as teclas e o knob
  // ficam por cima. Só o modo viva (Home e Lighting) as acende.
  const faixas = [];
  {
    const blur = 'luz-lat-' + (++clipN);
    el('feGaussianBlur', { stdDeviation: 3.5 }, el('filter', { id: blur, x: '-5%', y: '-5%', width: '110%', height: '110%' }, el('defs', {}, svg)));
    const brilho = el('g', { filter: `url(#${blur})` }, svg);
    const n = 24, LF = 6, y1 = 12, alt = (H - 2*y1) / n;
    for (const fx of [1, W - 1 - LF]) {
      for (let i = 0; i < n; i++) {
        const r = el('rect', { x: fx, y: y1 + i*alt, width: LF, height: alt + .5, fill: '#000', opacity: 0 }, brilho);
        faixas.push({ r, s: (i + .5) / n });
      }
    }
  }
  let x = PAD; const y0 = PAD;
  let screenImg, knob, knobPress, knobArc, knobTicks, knobTitle;
  for (const [l, w, code, gray] of R0) {
    if (l === '_') { x += w*U; continue; }
    if (l === '_leds') {
      ['C','W','bat'].forEach((n, i) => {
        // Medidas da foto IMG_4481 (altura do C = 1): bateria 1,27 × 0,87. Na foto as linhas ficam a cada 2,15;
        // aqui a cada 16 para caber na fileira F. Traço = haste da Arial (0,093 em).
        const CAP = 9, FS = CAP / .716, SW = FS * .093, VAO = 3.4, R = 3.5;
        const cy = y0 + 6 + i * 16;
        const ledG = el('g', {}, svg);
        el('title', {}, ledG).textContent = { C: 'Caps Lock light', W: 'Win lock light', bat: 'Battery light' }[n];
        el('circle', { class: 'led', id: 'led-'+n, cx: x+14, cy, r: R, fill: '#fff', stroke: '#020617', 'stroke-width': SW }, ledG);
        el('rect', { x: x+6, y: cy-8, width: 30, height: 16, fill: 'transparent' }, ledG);
        const ix = x + 14 + R + SW/2 + VAO;
        if (n !== 'bat') {
          // recuo lateral da Arial: C 0,049 em, W 0,008 em
          const t = el('text', { x: ix - FS * (n === 'C' ? .049 : .008), y: cy + CAP/2, 'font-family': 'Arial, Helvetica, sans-serif',
                                 'font-size': FS, 'font-weight': 400, fill: '#020617' }, svg);
          t.textContent = n;
        } else {
          const bw = CAP * .87, bh = CAP * 1.27, top = cy - bh/2, nub = bh * .1;
          el('rect', { x: ix + bw*.3, y: top, width: bw*.4, height: nub, rx: .3, fill: '#020617' }, svg);
          const by = top + nub + SW/2, bx = ix + SW/2, w2 = bw - SW, h2 = bh - nub - SW;
          el('rect', { x: bx, y: by, width: w2, height: h2, rx: .7, fill: 'none', stroke: '#020617', 'stroke-width': SW }, svg);
          const X = f => bx + w2*f, Y = f => by + h2*f;
          el('path', { d: `M${X(.74)} ${Y(.12)}L${X(.2)} ${Y(.58)}H${X(.48)}L${X(.28)} ${Y(.9)}L${X(.82)} ${Y(.42)}H${X(.54)}Z`, fill: '#020617' }, svg);
        }
      });
      x += w*U; continue;
    }
    if (l === '_screen') {
      // Proporções do teclado de verdade: tela de 2,5 × 1,5 cm, moldura preta de 0,5 cm dos lados e 0,25 cm
      // em cima e embaixo. A imagem fica em 240 × 135, como a miniatura da seção Screen, onde a câmera
      // (camera.js) pousa esta tela. Moldura com a altura e o centro do espaço antigo (1,95 U × U − G + 8),
      // para o knob não sair do lugar.
      const sw0 = 1.95*U, sh0 = U - G, LADO = .5 / 2.5, TOPO = .25 / 2.5;
      const sw = (sh0 + 8) / (135/240 + 2*TOPO), sh = sw * 135/240;
      const sx = x + (sw0 - sw) / 2, sy = y0 + (sh0 - sh) / 2;
      const mx = sx - LADO*sw, my = sy - TOPO*sw, mw = sw * (1 + 2*LADO), mh = sh + 2*TOPO*sw;
      const telaG = el('g', { class: 'tela-k' }, svg);
      const clip = 'scr-clip-' + (++clipN);
      el('rect', { x: sx, y: sy, width: sw, height: sh, rx: 1.5 }, el('clipPath', { id: clip }, telaG));
      el('rect', { class: 'tela-moldura', x: mx, y: my, width: mw, height: mh, rx: 6, fill: '#020617' }, telaG);
      const scr = el('g', { id: 'screenLink', role: 'link', tabindex: 0, 'aria-label': '240×135 screen: open the Screen section', style: 'cursor:pointer' }, telaG);
      el('title', {}, scr).textContent = '240×135 screen: open the Screen section';
      screenImg = el('image', { x: sx, y: sy, width: sw, height: sh, preserveAspectRatio: 'xMidYMid slice', href: tela, 'clip-path': `url(#${clip})`, style: 'image-rendering:pixelated; transition: opacity .4s' }, scr);
      el('rect', { class: 'scr-ring', x: mx-3, y: my-3, width: mw+6, height: mh+6, rx: 8, fill: 'none', stroke: '#020617', 'stroke-width': 2 }, scr);
      scr.addEventListener('click', abrirTela);
      scr.addEventListener('keydown', e => { if (e.key === 'Enter') abrirTela(); });
      // knob igual ao da seção Knob, em escala (lá o corpo tem raio 50): saia, corpo serrilhado que gira sem fim
      // e escala de 25 marcas em 270° (aberta embaixo) que acende com o volume; a escala não gira com o botão
      const kx = x + sw0 + .72*U, ky = y0 + sh0/2, KR = 19, E = KR / 50;
      const raio = (a, r) => [kx + r*Math.cos(a), ky + r*Math.sin(a)];
      knobArc = el('g', { class: 'knob-escala', opacity: 0, 'stroke-linecap': 'round' }, svg);
      knobTicks = Array.from({ length: 25 }, (_, i) => {
        const a = (-225 + i * 270 / 24) * Math.PI / 180, ponta = i === 0 || i === 24;
        const [x1, y1] = raio(a, (ponta ? 60 : 62) * E), [x2, y2] = raio(a, (ponta ? 72 : 69) * E);
        return el('line', { x1, y1, x2, y2 }, knobArc);
      });
      const knobG = el('g', {}, svg);
      knobTitle = el('title', {}, knobG); knobTitle.textContent = 'Rotary knob';
      knobPress = el('g', { class: 'knob-press' }, knobG);
      knobPress.style.transformOrigin = `${kx}px ${ky}px`;
      el('circle', { cx: kx, cy: ky + 1.5, r: KR, fill: '#cbd5e1', stroke: '#020617', 'stroke-width': 1.2 }, knobPress);
      knob = el('g', {}, knobPress);
      el('circle', { cx: kx, cy: ky, r: KR, fill: '#e2e8f0', stroke: '#020617', 'stroke-width': 1.2 }, knob);
      const serrilha = el('g', { stroke: '#94a3b8', 'stroke-width': .8, 'stroke-linecap': 'round' }, knob);
      for (let i = 0; i < 36; i++) {
        const a = i * 10 * Math.PI / 180, [x1, y1] = raio(a, 42 * E), [x2, y2] = raio(a, 47 * E);
        el('line', { x1, y1, x2, y2 }, serrilha);
      }
      knob.style.transformOrigin = `${kx}px ${ky}px`;
      continue;
    }
    addKey(x, y0, w, l, code, gray); x += w*U;
  }
  MAIN.forEach((row, r) => {
    let x = PAD; const y = PAD + (r + 1 + TOP)*U;
    row.forEach(([l, w, code, gray]) => { addKey(x, y, w, l, code, gray); x += w*U; });
  });
  NAV.forEach((row, r) => {
    const y = PAD + (r + 1 + TOP)*U;
    row.forEach((k, c) => { if (k) addKey(PAD + (15.25 + c)*U, y, 1, k[0], k[1], r < 3); });
  });
  const led = n => svg.querySelector('#led-' + n);

  function colorAt(x, t) {
    if (s.rgb) return s.rgb;
    return hueRgb((x / L.W) * 300 + (s.efeito === 'Fixo' || reduce ? 0 : t/1000*60));
  }
  function bootGain(k, t) {
    if (!L.boot) return 1;
    const p = (t - L.boot) / 900 - (k._cx / L.W) * .8;
    return Math.max(0, Math.min(1, p * 3));
  }
  function rawIntensity(k, t) {
    const o = L.base; if (!L.lit) return 0;
    if (reduce) return s.efeito === 'Ripple' ? o*.35 : o;
    const m = s.efeito, sec = t/1000;
    if (m === 'Respiração') return o * (.12 + .88 * (.5 - .5*Math.cos(2*Math.PI*sec/3)));
    if (m === 'Onda') return o * (.18 + .82 * (.5 + .5*Math.sin(2*Math.PI*(k._cx/L.W*1.2 - sec/2.4))));
    if (m === 'Ripple') {
      let v = o * .06;
      for (const r of L.ripples) {
        const d = Math.hypot(k._cx - r.x, (k._cy - r.y)*1.3), front = (t - r.t0) * .55, age = (t - r.t0)/1100;
        v += o * Math.exp(-((d - front)**2) / (2*38*38)) * Math.max(0, 1 - age);
      }
      return Math.min(1, v);
    }
    return o;
  }
  const intensity = (k, t) => rawIntensity(k, t) * bootGain(k, t);

  function drawSpill(t) {
    sctx.clearRect(0, 0, spill.width, spill.height);
    if (!L.lit) return;
    const a = app.getBoundingClientRect(), kb = svg.getBoundingClientRect();
    if (!kb.width) return;
    const sx = spill.width / a.width, sy = spill.height / a.height, k2 = kb.width / L.W;
    for (const code in keys) {
      const k = keys[code], c = colorAt(k._cx, t), i = intensity(k, t);
      if (i < .02) continue;
      const px = (kb.left - a.left + k._cx * k2) * sx, py = (kb.top - a.top + k._cy * k2) * sy;
      sctx.fillStyle = `rgba(${c.join(',')},${i})`; sctx.fillRect(px - 4, py - 2, 8, 7);
      sctx.fillStyle = `rgba(${c.join(',')},${i * .25})`; sctx.fillRect(px - 3, py + 5, 6, 8);
    }
  }
  function pintarViva(t) {
    const cor = viva.cor(), lat = viva.lateral(), seg = t / 1000;
    for (const code in keys) {
      const k = keys[code]; if (!k._glow) continue;
      const [r, g, b, a] = L.lit ? cor(k._k, seg) : [0, 0, 0, 0];
      k._glow.setAttribute('fill', `rgb(${r},${g},${b})`);
      k._glow.setAttribute('opacity', (a * bootGain(k, t)).toFixed(3));
    }
    for (const f of faixas) {
      const [r, g, b, a] = L.lit ? lat(f.s, seg) : [0, 0, 0, 0];
      f.r.setAttribute('fill', `rgb(${r},${g},${b})`);
      f.r.setAttribute('opacity', (a * .9).toFixed(3));
    }
  }
  function applyLight(t) {
    L.ripples = L.ripples.filter(r => t - r.t0 < 1300);
    if (L.boot && t - L.boot > 1800) L.boot = 0;
    if (viva) pintarViva(reduce ? 1200 : t);
    if (!viva || viva.spill) drawSpill(t);
  }
  // pausado (seção fora da tela): só pinta um quadro quando algo muda, sem animação contínua
  let pausado = false;
  function pausar(p) {
    pausado = p;
    if (p) { cancelAnimationFrame(L.raf); L.raf = 0; } else kick();
  }
  function loop(t) {
    if (pausado) { L.raf = 0; return; }
    applyLight(t);
    const moving = !reduce && (viva ? L.lit : L.lit && (s.efeito !== 'Fixo' || !s.rgb || L.ripples.length || L.boot));
    L.raf = moving ? requestAnimationFrame(loop) : 0;
  }
  const kick = () => { if (!L.raf && !pausado) L.raf = requestAnimationFrame(loop); };
  function ripple(code) { const k = keys[code]; if (!k || s.efeito !== 'Ripple' || reduce) return; L.ripples.push({ x: k._cx, y: k._cy, t0: performance.now() }); kick(); }

  function pintar() {
    s = ler();
    const lit = !s.ledoff && !s.off;
    const o = lit ? (0.25 + s.brilho * 0.1875) : 0;
    L.base = o; L.lit = lit;
    applyLight(performance.now()); kick();
    for (const code in keys) {
      const k = keys[code];
      const inv = (s.wasd && WASD[code]) || (code === 'MetaLeft' && s.win);
      k._cap.setAttribute('fill', inv ? '#020617' : (k._gray ? '#cbd5e1' : '#ffffff'));
      k._lg.setAttribute('fill', inv ? '#fff' : '#020617');
      if (k._alt) { k._lg.classList.toggle('hide', s.wasd); k._alt.classList.toggle('hide', !s.wasd); }
      if (k._strike) k._strike.classList.toggle('on', s.win);
    }
    led('W').setAttribute('fill', s.win && !s.off ? '#020617' : '#fff');
    led('C').setAttribute('fill', s.caps && !s.off ? '#020617' : '#fff');
    screenImg.style.opacity = s.off ? 0 : 1;
  }

  function afundar(codes, gap = 70) {
    if (reduce) return;
    codes.forEach((c, i) => setTimeout(() => { ripple(c); keys[c]?.classList.add('down'); setTimeout(() => keys[c]?.classList.remove('down'), 140); }, i*gap));
  }
  function piscar() {
    if (reduce || !L.lit) return;
    spill.classList.remove('blink'); void spill.offsetWidth; spill.classList.add('blink');
  }
  function ligar() { if (!reduce) { L.boot = performance.now(); kick(); } }

  const down = e => { const k = keys[e.code]; if (k) { k.classList.add('down'); if (!e.repeat) { ripple(e.code); if (viva && k._k) viva.toque?.(k._k); } } };
  const up = e => keys[e.code]?.classList.remove('down');
  // bloqueio de teclas: as teclas não chegam à janela; o app manda cada uma para o desenho
  function tecla(code, down) {
    const k = keys[code]; if (!k) return;
    if (down && !k.classList.contains('down')) { ripple(code); if (viva && k._k) viva.toque?.(k._k); }
    k.classList.toggle('down', down);
  }
  const soltar = () => { for (const c in keys) keys[c].classList.remove('down'); };
  // knob: gira a cada passo do botão físico, afunda no aperto e mostra o volume do que ele controla
  const giro = criarGiro(g => (knob.style.transform = `rotate(${g}deg)`));
  const girar = dir => giro.somar(dir > 0 ? 15 : -15);
  function apertar() {
    if (reduce) return;
    knobPress.classList.remove('down'); void knobPress.getBoundingClientRect(); knobPress.classList.add('down');
    setTimeout(() => knobPress.classList.remove('down'), 140);
  }
  function volume({ vol, mudo, nome }) {
    const tem = vol !== null && vol !== undefined && !s.off;
    knobArc.setAttribute('opacity', tem ? 1 : 0);
    const acesas = tem && vol ? Math.round(vol / 100 * 24) : -1;
    knobTicks.forEach((t, i) => t.classList.toggle('lit', i <= acesas));
    knobArc.classList.toggle('mudo', !!mudo);
    knobTitle.textContent = tem ? `Rotary knob: ${nome} ${mudo ? 'muted' : vol + '%'}` : `Rotary knob${nome && !s.off ? ': ' + nome : ''}`;
  }
  addEventListener('keydown', down); addEventListener('keyup', up);
  const ro = new ResizeObserver(() => applyLight(performance.now())); ro.observe(app);

  return {
    pintar, afundar, piscar, ligar, tecla, soltar, girar, apertar, volume, pausar, noKnob: t => knobPress.contains(t),
    destruir() {
      cancelAnimationFrame(L.raf); ro.disconnect(); giro.parar();
      removeEventListener('keydown', down); removeEventListener('keyup', up);
    },
  };
}
