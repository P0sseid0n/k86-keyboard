// Section-change "camera": a single keyboard travels from one section to the other while the rest of the page
// only fades in and out, without moving.
// Each section looks at a piece of the K86 drawing (Home and Lighting: the whole keyboard; Knob: the knob;
// Screen: the screen). On a change, a copy of the drawing leaves its place in the source section and lands on the
// place in the target section; meanwhile the real drawings of both pages stay hidden.
// On Screen and Knob the copy stays: behind the page, with the screen (or the knob) under the page's piece and the rest
// of the keyboard very dim. On Keys and Macros (no drawing yet) it stays in the center, dimmed, with a dashed
// sketch of the keys; on Backup it lands lit and small at the top, next to the title (the snapshot of what
// will be saved), and reacts: rises in a wave on save, sinks on restore, goes dark and lights up after a reset.
// When leaving, it is this same copy that lights up again and flies.
//
// Framing = where the drawing would be on screen in that section: point = (x + s·u, y + s·v), with (u, v)
// in the drawing's svg coordinates (the same on Home and Lighting, which use criarDesenho).

const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
// Section change: 420 ms with smooth ease in and out (280 ms was too fast to follow the keyboard).
// Diving into the Screen editor is rare and meaningful: even longer.
const DUR = 420, CURVA = 'cubic-bezier(.45,0,.15,1)';
const DUR_MERGULHO = 560, CURVA_MERGULHO = 'cubic-bezier(.45,0,.15,1)';
const APAGADO = .02; // the keyboard around the screen (Screen), the knob (Knob), and all of it on Keys and Macros
const RASCUNHO = .14; // the dashed keys on Keys and Macros
const FICA = ['tela', 'knob', 'teclas', 'macros', 'backup']; // sections where the keyboard stays behind the page
const TODO_APAGADO = ['teclas', 'macros'];
// opacity of each part of the copy in a section: 'tela', 'knob', 'resto', plus
// 'moldura' (the screen's black frame, inside the 'tela' group), at half on Screen, and
// 'rascunho' (the dashed sketch on top), only on Keys and Macros
function nivel(sec, parte) {
  if (parte === 'moldura') return sec === 'tela' ? .5 : 1;
  if (parte === 'rascunho') return sec === 'teclas' || sec === 'macros' ? RASCUNHO : 0;
  if (TODO_APAGADO.includes(sec)) return APAGADO;
  // Screen and Knob: only the section's piece lit; on the others (Home, Lighting, Backup) the whole keyboard lit
  return (sec === 'tela' || sec === 'knob') && parte !== sec ? APAGADO : 1;
}

// framing of a drawing svg already on screen
function doSvg(svg) {
  const m = svg?.getScreenCTM?.();
  if (!m || !svg.getBoundingClientRect().width) return null;
  return { s: m.a, x: m.e, y: m.f, el: svg, svg };
}

// a piece of the drawing (svg coordinates) placed over a point on screen, with the given width;
// with the height too, it covers the whole box (the piece may have another aspect ratio)
function sobre(reg, alvo, largura, el, altura = 0) {
  const s = Math.max(largura / reg.w, altura / (reg.h || 1));
  return { s, x: alvo.x - s * reg.cx, y: alvo.y - s * reg.cy, el };
}

function regioes(ref) {
  const vb = ref.viewBox.baseVal;
  const corpo = ref.querySelector('.knob-press > g > circle'); // knob body (the skirt is the 1st circle)
  const t = ref.querySelector('#screenLink image')?.getBBox();
  const r = n => +corpo.getAttribute(n);
  return {
    vb,
    knob: corpo && { cx: r('cx'), cy: r('cy'), w: r('r') * 2 },
    tela: t && { cx: t.x + t.width / 2, cy: t.y + t.height / 2, w: t.width, h: t.height },
  };
}

// framings without a piece on the page: drawing point (fraction of the viewBox) at the page center, with zoom
// relative to the drawing's size on Home. Keys and Macros are places where the keyboard lands; Knob, Screen and
// Backup only fall here without the piece (disconnected, editor open), and then the keyboard goes there and disappears.
const IMAGINARIO = {
  teclas: { u: .5, v: .5, z: .8 },  // in the center, a little smaller
  macros: { u: .5, v: .5, z: .8 },  // same place: between Keys and Macros the keyboard does not move
  backup: { u: .5, v: .5, z: .55 }, // the camera pulls back (only without the snapshot's place)
  knob: { z: 3 },
  tela: { z: 2.5 },
};

function contexto(main, ref) {
  const P = main.getBoundingClientRect();
  const R = regioes(ref);
  const casa = doSvg(ref);
  return { P, R, base: casa ? casa.s : P.width * .8 / R.vb.width };
}

function enquadrar(sec, pg, { P, R, base }) {
  const imaginario = (u, v, z, pousa = false) => {
    const s = base * z;
    return { s, x: P.left + P.width / 2 - s * u, y: P.top + P.height / 2 - s * v, imaginario: !pousa };
  };
  if (sec === 'inicio') return doSvg(pg.querySelector('#kb'));
  if (sec === 'luz') return doSvg(pg.querySelector('.kb-luz'));
  if (sec === 'knob') {
    if (!R.knob) return null;
    const art = pg.querySelector('.knob-art');
    const a = art?.getBoundingClientRect();
    // in the Knob section's svg (viewBox 12 12 156 156) the body has radius 50, center at (90, 88)
    if (a?.width) {
      const k = a.width / 156;
      return sobre(R.knob, { x: a.left + 78 * k, y: a.top + 76 * k }, 100 * k, art);
    }
    return imaginario(R.knob.cx, R.knob.cy, IMAGINARIO.knob.z);
  }
  if (sec === 'tela') {
    if (!R.tela) return null;
    // editor open: the drawing's screen sits under the 240 × 135 outline of the preview (the same math as
    // geometria() in Tela.svelte: 74% of the stage, centered). Nothing is hidden: the preview goes on top.
    const palco = pg.querySelector('.palco')?.getBoundingClientRect();
    if (palco?.width) {
      const k = Math.min(palco.width * .74 / 240, palco.height * .74 / 135);
      return sobre(R.tela, { x: palco.left + palco.width / 2, y: palco.top + palco.height / 2 }, 240 * k, null, 135 * k);
    }
    const th = pg.querySelector('.thumb.principal') ?? pg.querySelector('.lugares .thumb');
    const a = th?.getBoundingClientRect();
    // the drawing's screen has the thumbnail's aspect ratio (240 × 135); covering ensures the fit even with rounding
    if (a?.width) return sobre(R.tela, { x: a.left + a.width / 2, y: a.top + a.height / 2 }, a.width, th, a.height);
    return imaginario(R.tela.cx, R.tela.cy, IMAGINARIO.tela.z);
  }
  if (sec === 'backup') {
    // the snapshot's place, next to the title: the whole keyboard fits in it, centered
    const lugar = pg.querySelector('.kb-backup');
    const a = lugar?.getBoundingClientRect();
    if (a?.width) {
      const { vb } = R, s = Math.min(a.width / vb.width, a.height / vb.height);
      return sobre({ cx: vb.x + vb.width / 2, cy: vb.y + vb.height / 2, w: vb.width }, { x: a.left + a.width / 2, y: a.top + a.height / 2 }, s * vb.width, lugar);
    }
    const i = IMAGINARIO.backup;
    return imaginario(R.vb.x + i.u * R.vb.width, R.vb.y + i.v * R.vb.height, i.z);
  }
  const i = IMAGINARIO[sec];
  return i ? imaginario(R.vb.x + i.u * R.vb.width, R.vb.y + i.v * R.vb.height, i.z, true) : null;
}

// position of the copy (svg of vb.width × vb.height px, origin at the corner) inside a box on screen
const pos = (F, vb, caixa, sx = 0, sy = 0) =>
  `translate(${F.x - caixa.left + sx + F.s * vb.x}px, ${F.y - caixa.top + sy + F.s * vb.y}px) scale(${F.s})`;

// copy of the drawing, without focus or repeated ids, in three groups so each can be dimmed: the screen, the knob and the rest;
// on top, the sketch: the same shapes as dashed outlines only (.rascunho style in app.css)
function copiar(fonte) {
  const vb = fonte.viewBox.baseVal;
  const copia = fonte.cloneNode(true);
  // cloneNode doesn't copy what a canvas has drawn: without this, the screen flies blank (a flash of the
  // black frame) until telaViva.js paints the copy on its next tick
  const telas = fonte.querySelectorAll('canvas'), copias = copia.querySelectorAll('canvas');
  telas.forEach((cv, i) => { try { copias[i]?.getContext('2d')?.drawImage(cv, 0, 0); } catch {} });
  for (const a of ['id', 'class', 'role', 'aria-label']) copia.removeAttribute(a);
  copia.setAttribute('aria-hidden', 'true');
  copia.setAttribute('width', vb.width); copia.setAttribute('height', vb.height);
  copia.querySelectorAll('[tabindex]').forEach(el => el.removeAttribute('tabindex'));
  Object.assign(copia.style, {
    position: 'absolute', left: 0, top: 0, pointerEvents: 'none', transformOrigin: '0 0',
    filter: 'drop-shadow(0 6px 10px rgba(15,23,42,.08))', maxHeight: 'none',
  });
  const scr = copia.querySelector('#screenLink');
  scr?.removeAttribute('id');
  const de = {
    tela: [copia.querySelector('.tela-k')].filter(Boolean), // the screen with its frame
    knob: [copia.querySelector('.knob-escala'), copia.querySelector('.knob-press')?.parentElement].filter(Boolean),
  };
  const g = () => document.createElementNS('http://www.w3.org/2000/svg', 'g');
  const partes = { resto: g(), tela: g(), knob: g() };
  for (const el of [...copia.children]) {
    const p = de.tela.includes(el) ? 'tela' : de.knob.includes(el) ? 'knob' : 'resto';
    partes[p].appendChild(el);
  }
  copia.append(partes.resto, partes.tela, partes.knob);
  const moldura = copia.querySelector('.tela-moldura');
  if (moldura) partes.moldura = moldura;
  const rascunho = g();
  rascunho.setAttribute('class', 'rascunho');
  for (const p of [partes.resto, partes.tela, partes.knob]) rascunho.appendChild(p.cloneNode(true));
  rascunho.querySelectorAll('[id], [class]').forEach(el => { el.removeAttribute('id'); el.removeAttribute('class'); });
  copia.append(rascunho);
  partes.rascunho = rascunho;
  return { copia, partes, vb };
}

let voo = null, fundo = null, ondaPendente = false;

// the copy that stayed behind the page leaves it (to fly or disappear)
function tomarFundo() {
  const f = fundo; fundo = null;
  if (!f) return null;
  f.obs.disconnect();
  f.caixa.remove();
  pararOnda(f);
  // the screen shows what the keyboard shows again (telaViva.js paints the canvas)
  if (f.img) { if (f.href) f.img.setAttribute('href', f.href); else f.img.removeAttribute('href'); }
  if (f.cv) f.cv.style.visibility = '';
  if (f.partes.moldura) f.partes.moldura.style.transition = ''; // a CSS transition would override the flight
  return f;
}

// Screen changed view (gallery ↔ editor): the camera dives into the keyboard's screen up to the preview outline,
// or comes back out of it to the main thumbnail. Call right after the tick() that mounted the new view.
// imagem: what the drawing's screen shows on the way (the open item's, or the main thumbnail's on the way back).
// On the way the keyboard passes over the page and the target piece (the preview or the thumbnail) stays hidden
// until it arrives: a single object moves, without the image appearing twice.
export function reenquadrar(imagem) {
  const f = fundo;
  if (f?.sec !== 'tela') return;
  // in the editor the screen shows the open item, not what is on the keyboard
  const editor = !!f.pg.querySelector('.palco');
  if (imagem && f.img) f.img.setAttribute('href', imagem);
  if (f.cv) f.cv.style.visibility = editor && imagem ? 'hidden' : '';
  const anim = f.ajustar(true);
  if (!anim) return;
  const alvo = f.pg.querySelector('.palco') ?? f.pg.querySelector('.thumb.principal') ?? f.pg.querySelector('.lugares .thumb');
  f.caixa.style.zIndex = 2;
  if (alvo) alvo.style.visibility = 'hidden';
  anim.finished.catch(() => {}).finally(() => {
    f.caixa.style.zIndex = -1;
    if (alvo) alvo.style.visibility = '';
  });
}

// waves of the Backup snapshot, key by key from left to right:
// 'sobe' (saved), 'afunda' (restored) and 'apaga' (the keyboard reported a factory reset).
// Offsets are in drawing units: in the snapshot (~40% of the size) 8 becomes about 3 px.
// If the copy is still flying to Backup, the wave runs when it lands.
const ONDAS = {
  sobe: { quadros: [{ transform: 'none' }, { transform: 'translateY(-8px) scale(1.05)', offset: .35 }, { transform: 'none' }], dur: 420 },
  afunda: { quadros: [{ transform: 'none' }, { transform: 'translateY(5px) scale(.94)', offset: .3 }, { transform: 'none' }], dur: 360 },
  apaga: { quadros: [{ opacity: 1 }, { opacity: .12, offset: .3 }, { opacity: .12, offset: .6 }, { opacity: 1 }], dur: 700 },
};
export function pedirOnda(tipo = 'apaga') {
  if (reduce) return;
  if (fundo?.sec === 'backup') onda(fundo, tipo); else ondaPendente = tipo;
}
function onda(f, tipo) {
  ondaPendente = false;
  pararOnda(f);
  const teclas = [...f.partes.resto.querySelectorAll(':scope > .key')];
  if (!teclas.length) return;
  const xs = teclas.map(t => t.getBBox().x), x0 = Math.min(...xs), dx = Math.max(...xs) - x0 || 1;
  const { quadros, dur } = ONDAS[tipo];
  const anims = teclas.map((t, i) => t.animate(quadros, { duration: dur, delay: 700 * (xs[i] - x0) / dx, easing: 'ease-in-out' }));
  f.onda = anims;
  Promise.all(anims.map(a => a.finished)).then(() => { if (f.onda === anims) f.onda = null; }, () => {});
}
function pararOnda(f) {
  f.onda?.forEach(a => a.cancel());
  f.onda = null;
}

// the copy lands and stays behind the page, scrolling with it
function assentar({ copia, partes, vb }, sec, pg, main, ref) {
  const caixa = document.createElement('div');
  Object.assign(caixa.style, { position: 'absolute', left: 0, top: 0, width: '100%', overflow: 'hidden', zIndex: -1, pointerEvents: 'none' });
  caixa.setAttribute('aria-hidden', 'true');
  const conteudo = pg.firstElementChild;
  pg.prepend(caixa);
  caixa.appendChild(copia);
  for (const [p, el] of Object.entries(partes)) el.style.opacity = nivel(sec, p);
  copia.style.transition = 'opacity .2s';
  if (partes.moldura) partes.moldura.style.transition = 'opacity .4s';
  // animate: the page changed view (gallery ↔ Screen editor) and the camera goes to the new place
  const ajustar = (animar = false) => {
    caixa.style.height = `${pg.scrollHeight}px`;
    let F = null;
    try { F = enquadrar(sec, pg, contexto(main, ref)); } catch {}
    // without the page's piece (empty gallery, file that did not open, keyboard disconnected) the keyboard disappears
    if (!F || F.imaginario) { copia.style.opacity = 0; return; }
    copia.style.opacity = '';
    // in the editor (the preview over the drawing's screen) the frame is fully black; in the gallery, at half
    if (partes.moldura) partes.moldura.style.opacity = sec === 'tela' && pg.querySelector('.palco') ? 1 : nivel(sec, 'moldura');
    const antes = copia.style.transform, agora = pos(F, vb, pg.getBoundingClientRect(), pg.scrollLeft, pg.scrollTop);
    copia.style.transform = agora;
    if (animar && antes && antes !== agora && !reduce)
      return copia.animate([{ transform: antes }, { transform: agora }], { duration: DUR_MERGULHO, easing: CURVA_MERGULHO });
  };
  ajustar();
  const obs = new ResizeObserver(() => ajustar());
  obs.observe(pg); if (conteudo) obs.observe(conteudo);
  const img = copia.querySelector('.tela-k image');
  const cv = copia.querySelector('.tela-k canvas');
  fundo = { copia, partes, vb, caixa, obs, sec, pg, ajustar, img, cv, href: img?.getAttribute('href') };
  if (sec === 'backup' && ondaPendente) onda(fundo, ondaPendente);
}

// Path of the copy from A to B, in samples: the keyboard center moves along a smooth arc (upward, 15% of the
// distance) and the zoom is geometric (each step multiplies the scale by the same amount, like a camera).
function caminho(A, B, vb, n = 10) {
  const u = vb.x + vb.width / 2, v = vb.y + vb.height / 2;
  const ca = { x: A.x + A.s * u, y: A.y + A.s * v }, cb = { x: B.x + B.s * u, y: B.y + B.s * v };
  const dx = cb.x - ca.x, dy = cb.y - ca.y, d = Math.hypot(dx, dy);
  let px = -dy, py = dx;
  if (py > 0) { px = -px; py = -py; }
  const k = d > 24 ? .15 / (Math.hypot(px, py) || 1) * d : 0;
  const c = { x: (ca.x + cb.x) / 2 + px * k, y: (ca.y + cb.y) / 2 + py * k };
  return Array.from({ length: n + 1 }, (_, i) => {
    const t = i / n, a = (1 - t) ** 2, b = 2 * t * (1 - t), e = t * t;
    const sc = A.s * Math.pow(B.s / A.s, t);
    return { t, F: { s: sc, x: a * ca.x + b * c.x + e * cb.x - sc * u, y: a * ca.y + b * c.y + e * cb.y - sc * v } };
  });
}

// flight interrupted by another change: the copy stays where it was and the next flight starts from there
let meioVoo = null;
const opac = el => +getComputedStyle(el).opacity;

// ends the flight in progress. The real drawings come back and the pages stay in the state of their classes;
// the copy, if still in the air, stops at its current pose for the next flight (pousar → voar).
export function pousar() {
  if (!voo) return;
  const v = voo; voo = null;
  meioVoo?.peca.copia.remove(); meioVoo = null;
  if (v.peca && v.copia?.isConnected) {
    const transform = getComputedStyle(v.copia).transform, opacidade = opac(v.copia);
    const partes = Object.fromEntries(Object.entries(v.peca.partes).map(([p, el]) => [p, opac(el)]));
    const paginas = new Map(v.els.map(el => [el, opac(el)]));
    v.anims.forEach(a => a.cancel());
    Object.assign(v.copia.style, { transform, opacity: opacidade });
    for (const [p, el] of Object.entries(v.peca.partes)) el.style.opacity = partes[p];
    meioVoo = { peca: v.peca, transform, opacidade, partes, paginas };
  } else {
    v.anims.forEach(a => a.cancel());
    v.copia?.remove();
  }
  v.escondidos.forEach(el => (el.style.visibility = ''));
  v.els.forEach(el => (el.style.transition = ''));
}

// tries to fly from one section to another; returns false so the change uses the usual slide.
// Call with `esconde` still visible and `mostra` already without the out-* classes (and with transition: none).
export function voar({ de, para, esconde, mostra, ref, main }) {
  const ficou = tomarFundo(), meio = meioVoo;
  meioVoo = null;
  if (para !== 'backup') ondaPendente = false;
  const desistir = () => { ficou?.copia.remove(); meio?.peca.copia.remove(); return false; };
  if (reduce || !ref) return desistir();
  let ctx;
  try { ctx = contexto(main, ref); } catch { return desistir(); }
  const { P } = ctx;
  const A0 = enquadrar(de, esconde, ctx), B = enquadrar(para, mostra, ctx);
  // interrupted: start from the pose where the copy stopped (its transform is relative to the main box)
  let A = A0;
  if (meio) {
    const m = new DOMMatrix(meio.transform), vb = meio.peca.vb;
    A = { s: m.a, x: m.e + P.left - m.a * vb.x, y: m.f + P.top - m.a * vb.y, el: A0?.el, svg: A0?.svg };
  }
  if (!A || !B) return desistir();

  const opc = { duration: DUR, easing: CURVA };
  const anims = [], els = [esconde, mostra], escondidos = [];

  // pages: fade only, standing still (transform: none holds the out-* the leaving page just got).
  // Interrupted: each page starts from the opacity it had.
  const de0 = el => meio?.paginas.get(el);
  if (esconde !== mostra) {
    esconde.style.transition = 'none';
    anims.push(esconde.animate([
      { transform: 'none', opacity: de0(esconde) ?? 1, offset: 0 },
      { transform: 'none', opacity: 0, offset: .45 },
      { transform: 'none', opacity: 0, offset: 1 },
    ], opc));
  }
  mostra.style.transition = 'none';
  const m0 = de0(mostra) ?? 0;
  const fade = esconde === mostra || m0 > .05
    ? [{ opacity: m0, offset: 0 }, { opacity: 1, offset: 1 }]
    : [{ opacity: 0, offset: 0 }, { opacity: 0, offset: .35 }, { opacity: 1, offset: 1 }];
  anims.push(mostra.animate(fade.map(k => ({ ...k, transform: 'none' })), opc));
  // the page that was still fading out in the interrupted flight finishes fading, quickly
  for (const [el, o] of meio?.paginas ?? []) {
    if (el === esconde || el === mostra || o < .02) continue;
    el.style.transition = 'none'; els.push(el);
    anims.push(el.animate([{ transform: 'none', opacity: o }, { transform: 'none', opacity: 0 }], { duration: 150, easing: 'linear' }));
  }

  // the keyboard: the copy that was in the air, the one behind the page, or a new one from the source drawing
  // (or the target's, or Home's). It stays below the pages: what belongs to the page goes over it.
  let peca = null;
  if (meio || !(A.imaginario && B.imaginario)) {
    peca = meio?.peca ?? ficou ?? copiar(A.svg ?? B.svg ?? ref);
    if (meio) ficou?.copia.remove();
    const { copia, partes, vb } = peca;
    Object.assign(copia.style, { transition: '', zIndex: '' });
    main.insertBefore(copia, main.querySelector('.page'));
    // the real drawing on each side stays hidden while the copy takes its place
    for (const el of [A.el, B.el]) if (el) { el.style.visibility = 'hidden'; escondidos.push(el); }
    const o0 = meio ? meio.opacidade : A.imaginario ? 0 : 1, o1 = B.imaginario ? 0 : 1;
    const op = t => A.imaginario ? Math.min(1, t / .6)
      : B.imaginario ? (t < .35 ? o0 : o0 * (1 - (t - .35) / .65))
      : o0 + (o1 - o0) * Math.min(1, t / .3);
    copia.style.opacity = '';
    anims.push(copia.animate(caminho(A, B, vb).map(({ t, F }) => ({ offset: t, transform: pos(F, vb, P), opacity: op(t) })),
      { ...opc, fill: 'forwards' }));
    for (const [p, el] of Object.entries(partes)) {
      // without a piece on the page (imaginary A or B) the copy comes and goes lit, as on Home
      const r0 = meio ? meio.partes[p] : nivel(ficou?.sec ?? (A.imaginario ? 'inicio' : de), p);
      const r1 = nivel(B.imaginario ? 'inicio' : para, p);
      el.style.opacity = r1; // no animation (Screen ↔ Knob: the rest stays dim), it is already at the right value
      if (Math.abs(r0 - r1) > .001) anims.push(el.animate([{ opacity: r0 }, { opacity: r1 }], { ...opc, fill: 'forwards' }));
    }
  } else ficou?.copia.remove();

  const copia = peca?.copia;
  const este = { anims, els, escondidos, copia, peca };
  voo = este;
  Promise.all(anims.map(a => a.finished)).then(() => {
    if (voo !== este) return;
    // landed: the real drawing comes back underneath and the copy dissolves with a short fade
    // (on Lighting the live colors may differ a little from Home)
    escondidos.forEach(el => (el.style.visibility = ''));
    els.forEach(el => (el.style.transition = ''));
    if (copia && FICA.includes(para) && !B.imaginario) {
      assentar(peca, para, mostra, main, ref); // already sets transform and opacity on it; the animations can go
      anims.forEach(a => a.cancel());
      voo = null;
      return;
    }
    anims.forEach(a => a.effect.target !== copia && a.cancel()); // the copy's holds the final pose (fill)
    if (copia && !B.imaginario) {
      const saida = copia.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 140, easing: 'linear', fill: 'forwards' });
      este.anims = [saida, ...anims.filter(a => a.effect.target === copia)]; este.escondidos = []; este.els = [];
      saida.finished.then(() => { if (voo === este) { copia.remove(); voo = null; } }, () => {});
    } else { copia?.remove(); voo = null; }
  }, () => {});
  return true;
}
