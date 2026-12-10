// "Câmera" da troca de seção: um só teclado viaja de uma seção à outra e o resto da página
// só aparece e some com fade, sem se mover.
// Cada seção olha para um pedaço do desenho do K86 (Home e Lighting: o teclado inteiro; Knob: o botão;
// Screen: a tela). Na troca, uma cópia do desenho sai do lugar dele na seção de origem e pousa no lugar
// da seção de destino; enquanto isso, os desenhos de verdade das duas páginas ficam escondidos.
// Na Screen e no Knob a cópia fica: por trás da página, com a tela (ou o knob) sob a peça da página e o resto
// do teclado bem apagado. Em Keys e Macros (ainda sem desenho) ela fica no centro, apagada, com um rascunho
// tracejado das teclas; no Backup ela pousa acesa e pequena no alto, ao lado do título (o retrato do que
// vai ser salvo), e reage: sobe numa onda ao salvar, afunda ao restaurar, apaga e acende após um reset.
// Ao sair, é essa mesma cópia que volta a acender e voa.
//
// Enquadramento = onde o desenho estaria na tela nessa seção: ponto = (x + s·u, y + s·v), com (u, v)
// nas coordenadas do svg do desenho (as mesmas na Home e na Lighting, que usam o criarDesenho).

const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
// Troca de seção: 420 ms com entrada e saída suaves (280 ms ficou rápido demais para acompanhar o teclado).
// O mergulho no editor da Screen é raro e tem significado: mais longo ainda.
const DUR = 420, CURVA = 'cubic-bezier(.45,0,.15,1)';
const DUR_MERGULHO = 560, CURVA_MERGULHO = 'cubic-bezier(.45,0,.15,1)';
const APAGADO = .02; // o teclado em volta da tela (Screen), do knob (Knob), e inteiro em Keys e Macros
const RASCUNHO = .14; // o tracejado das teclas em Keys e Macros
const FICA = ['tela', 'knob', 'teclas', 'macros', 'backup']; // seções em que o teclado fica por trás da página
const TODO_APAGADO = ['teclas', 'macros'];
// opacidade de cada parte da cópia numa seção: 'tela', 'knob', 'resto', mais
// 'moldura' (a borda preta da tela, dentro do grupo 'tela'), pela metade na Screen, e
// 'rascunho' (o tracejado por cima), só em Keys e Macros
function nivel(sec, parte) {
  if (parte === 'moldura') return sec === 'tela' ? .5 : 1;
  if (parte === 'rascunho') return sec === 'teclas' || sec === 'macros' ? RASCUNHO : 0;
  if (TODO_APAGADO.includes(sec)) return APAGADO;
  // Screen e Knob: só a peça da seção acesa; nas outras (Home, Lighting, Backup) o teclado todo aceso
  return (sec === 'tela' || sec === 'knob') && parte !== sec ? APAGADO : 1;
}

// enquadramento de um svg do desenho já na tela
function doSvg(svg) {
  const m = svg?.getScreenCTM?.();
  if (!m || !svg.getBoundingClientRect().width) return null;
  return { s: m.a, x: m.e, y: m.f, el: svg, svg };
}

// um pedaço do desenho (coordenadas do svg) posto sobre um ponto da tela, com a largura dada;
// com a altura também, cobre a caixa inteira (o pedaço pode ter outra proporção)
function sobre(reg, alvo, largura, el, altura = 0) {
  const s = Math.max(largura / reg.w, altura / (reg.h || 1));
  return { s, x: alvo.x - s * reg.cx, y: alvo.y - s * reg.cy, el };
}

function regioes(ref) {
  const vb = ref.viewBox.baseVal;
  const corpo = ref.querySelector('.knob-press > g > circle'); // corpo do knob (a saia é o 1º círculo)
  const t = ref.querySelector('#screenLink image')?.getBBox();
  const r = n => +corpo.getAttribute(n);
  return {
    vb,
    knob: corpo && { cx: r('cx'), cy: r('cy'), w: r('r') * 2 },
    tela: t && { cx: t.x + t.width / 2, cy: t.y + t.height / 2, w: t.width, h: t.height },
  };
}

// enquadramentos sem peça na página: ponto do desenho (fração do viewBox) no centro da página, com zoom
// relativo ao tamanho do desenho na Home. Keys e Macros são lugares onde o teclado pousa; Knob, Screen e
// Backup só caem aqui sem a peça (desconectado, editor aberto), e aí o teclado vai até lá e some.
const IMAGINARIO = {
  teclas: { u: .5, v: .5, z: .8 },  // no centro, um pouco menor
  macros: { u: .5, v: .5, z: .8 },  // no mesmo lugar: entre Keys e Macros o teclado não anda
  backup: { u: .5, v: .5, z: .55 }, // a câmera se afasta (só sem o lugar do retrato)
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
    // no svg da seção Knob (viewBox 12 12 156 156) o corpo tem raio 50, centro em (90, 88)
    if (a?.width) {
      const k = a.width / 156;
      return sobre(R.knob, { x: a.left + 78 * k, y: a.top + 76 * k }, 100 * k, art);
    }
    return imaginario(R.knob.cx, R.knob.cy, IMAGINARIO.knob.z);
  }
  if (sec === 'tela') {
    if (!R.tela) return null;
    // editor aberto: a tela do desenho fica sob o contorno de 240 × 135 da prévia (a mesma conta do
    // geometria() da Tela.svelte: 74% do palco, centrado). Sem esconder nada: a prévia vai por cima.
    const palco = pg.querySelector('.palco')?.getBoundingClientRect();
    if (palco?.width) {
      const k = Math.min(palco.width * .74 / 240, palco.height * .74 / 135);
      return sobre(R.tela, { x: palco.left + palco.width / 2, y: palco.top + palco.height / 2 }, 240 * k, null, 135 * k);
    }
    const th = pg.querySelector('.thumb.principal') ?? pg.querySelector('.lugares .thumb');
    const a = th?.getBoundingClientRect();
    // a tela do desenho tem a proporção da miniatura (240 × 135); cobrir garante o encaixe mesmo se arredondar
    if (a?.width) return sobre(R.tela, { x: a.left + a.width / 2, y: a.top + a.height / 2 }, a.width, th, a.height);
    return imaginario(R.tela.cx, R.tela.cy, IMAGINARIO.tela.z);
  }
  if (sec === 'backup') {
    // o lugar do retrato, ao lado do título: o teclado inteiro cabe nele, centrado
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

// posição da cópia (svg de vb.width × vb.height px, origem no canto) dentro de uma caixa da tela
const pos = (F, vb, caixa, sx = 0, sy = 0) =>
  `translate(${F.x - caixa.left + sx + F.s * vb.x}px, ${F.y - caixa.top + sy + F.s * vb.y}px) scale(${F.s})`;

// cópia do desenho, sem foco nem ids repetidos, em três grupos para apagar cada um: a tela, o knob e o resto;
// por cima, o rascunho: as mesmas formas só em contorno tracejado (estilo .rascunho no app.css)
function copiar(fonte) {
  const vb = fonte.viewBox.baseVal;
  const copia = fonte.cloneNode(true);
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
    tela: [copia.querySelector('.tela-k')].filter(Boolean), // a tela com a moldura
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

// a cópia que ficou por trás da página sai dela (para voar ou sumir)
function tomarFundo() {
  const f = fundo; fundo = null;
  if (!f) return null;
  f.obs.disconnect();
  f.caixa.remove();
  pararOnda(f);
  if (f.img && f.href) f.img.setAttribute('href', f.href); // a tela volta a mostrar o GIF de sempre
  if (f.partes.moldura) f.partes.moldura.style.transition = ''; // transição de CSS passaria por cima do voo
  return f;
}

// Screen trocou de vista (galeria ↔ editor): a câmera mergulha na tela do teclado até o contorno da prévia,
// ou sai dela de volta à miniatura principal. Chame logo depois do tick() que montou a vista nova.
// imagem: o que a tela do desenho mostra no caminho (a do item aberto, ou a da miniatura principal na volta).
// No caminho o teclado passa por cima da página e a peça de destino (a prévia ou a miniatura) fica escondida
// até ele chegar: um só objeto se move, sem a imagem aparecer duas vezes.
export function reenquadrar(imagem) {
  const f = fundo;
  if (f?.sec !== 'tela') return;
  if (imagem && f.img) f.img.setAttribute('href', imagem);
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

// ondas do retrato do Backup, tecla a tecla da esquerda para a direita:
// 'sobe' (salvou), 'afunda' (restaurou) e 'apaga' (o teclado avisou um reset de fábrica).
// Os deslocamentos são em unidades do desenho: no retrato (~40% do tamanho) 8 viram uns 3 px.
// Se a cópia ainda estiver voando para o Backup, a onda roda quando ela pousar.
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

// a cópia pousa e fica por trás da página, rolando com ela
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
  // animar: a página trocou de vista (galeria ↔ editor da Screen) e a câmera vai até o lugar novo
  const ajustar = (animar = false) => {
    caixa.style.height = `${pg.scrollHeight}px`;
    let F = null;
    try { F = enquadrar(sec, pg, contexto(main, ref)); } catch {}
    // sem a peça da página (galeria vazia, arquivo que não abriu, teclado desconectado) o teclado some
    if (!F || F.imaginario) { copia.style.opacity = 0; return; }
    copia.style.opacity = '';
    // no editor (a prévia sobre a tela do desenho) a moldura fica preta inteira; na galeria, pela metade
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
  fundo = { copia, partes, vb, caixa, obs, sec, pg, ajustar, img, href: img?.getAttribute('href') };
  if (sec === 'backup' && ondaPendente) onda(fundo, ondaPendente);
}

// Caminho da cópia de A a B, em amostras: o centro do teclado anda num arco suave (para cima, 15% da
// distância) e o zoom é geométrico (cada passo multiplica a escala pelo mesmo tanto, como uma câmera).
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

// voo interrompido por outra troca: a cópia fica onde estava e o próximo voo parte dali
let meioVoo = null;
const opac = el => +getComputedStyle(el).opacity;

// encerra o voo em andamento. Os desenhos de verdade voltam e as páginas ficam no estado das classes;
// a cópia, se ainda estiver no ar, fica parada na pose atual para o próximo voo (pousar → voar).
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

// tenta voar de uma seção à outra; devolve false para a troca usar o deslize de sempre.
// Chame com `esconde` ainda visível e `mostra` já sem as classes out-* (e com transition: none).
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
  // interrompido: parte da pose em que a cópia parou (o transform dela é relativo à caixa do main)
  let A = A0;
  if (meio) {
    const m = new DOMMatrix(meio.transform), vb = meio.peca.vb;
    A = { s: m.a, x: m.e + P.left - m.a * vb.x, y: m.f + P.top - m.a * vb.y, el: A0?.el, svg: A0?.svg };
  }
  if (!A || !B) return desistir();

  const opc = { duration: DUR, easing: CURVA };
  const anims = [], els = [esconde, mostra], escondidos = [];

  // páginas: só fade, paradas no lugar (o transform: none segura o out-* que a que sai acabou de ganhar).
  // Interrompido: cada página parte da opacidade em que estava.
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
  // a página que ainda sumia no voo interrompido termina de sumir, rápido
  for (const [el, o] of meio?.paginas ?? []) {
    if (el === esconde || el === mostra || o < .02) continue;
    el.style.transition = 'none'; els.push(el);
    anims.push(el.animate([{ transform: 'none', opacity: o }, { transform: 'none', opacity: 0 }], { duration: 150, easing: 'linear' }));
  }

  // o teclado: a cópia que estava no ar, a que estava atrás da página, ou uma nova do desenho da origem
  // (ou do destino, ou da Home). Fica por baixo das páginas: o que é da página passa por cima dele.
  let peca = null;
  if (meio || !(A.imaginario && B.imaginario)) {
    peca = meio?.peca ?? ficou ?? copiar(A.svg ?? B.svg ?? ref);
    if (meio) ficou?.copia.remove();
    const { copia, partes, vb } = peca;
    Object.assign(copia.style, { transition: '', zIndex: '' });
    main.insertBefore(copia, main.querySelector('.page'));
    // o desenho real de cada lado fica escondido enquanto a cópia ocupa o lugar dele
    for (const el of [A.el, B.el]) if (el) { el.style.visibility = 'hidden'; escondidos.push(el); }
    const o0 = meio ? meio.opacidade : A.imaginario ? 0 : 1, o1 = B.imaginario ? 0 : 1;
    const op = t => A.imaginario ? Math.min(1, t / .6)
      : B.imaginario ? (t < .35 ? o0 : o0 * (1 - (t - .35) / .65))
      : o0 + (o1 - o0) * Math.min(1, t / .3);
    copia.style.opacity = '';
    anims.push(copia.animate(caminho(A, B, vb).map(({ t, F }) => ({ offset: t, transform: pos(F, vb, P), opacity: op(t) })),
      { ...opc, fill: 'forwards' }));
    for (const [p, el] of Object.entries(partes)) {
      // sem peça na página (A ou B imaginário) a cópia vai e vem acesa, como na Home
      const r0 = meio ? meio.partes[p] : nivel(ficou?.sec ?? (A.imaginario ? 'inicio' : de), p);
      const r1 = nivel(B.imaginario ? 'inicio' : para, p);
      el.style.opacity = r1; // sem animação (Screen ↔ Knob: o resto fica apagado), já fica no valor certo
      if (Math.abs(r0 - r1) > .001) anims.push(el.animate([{ opacity: r0 }, { opacity: r1 }], { ...opc, fill: 'forwards' }));
    }
  } else ficou?.copia.remove();

  const copia = peca?.copia;
  const este = { anims, els, escondidos, copia, peca };
  voo = este;
  Promise.all(anims.map(a => a.finished)).then(() => {
    if (voo !== este) return;
    // pousou: o desenho de verdade volta por baixo e a cópia se desfaz num fade curto
    // (na Lighting as cores ao vivo podem diferir um pouco da Home)
    escondidos.forEach(el => (el.style.visibility = ''));
    els.forEach(el => (el.style.transition = ''));
    if (copia && FICA.includes(para) && !B.imaginario) {
      assentar(peca, para, mostra, main, ref); // já põe transform e opacidade nela; as animações podem sair
      anims.forEach(a => a.cancel());
      voo = null;
      return;
    }
    anims.forEach(a => a.effect.target !== copia && a.cancel()); // a da cópia segura a pose final (fill)
    if (copia && !B.imaginario) {
      const saida = copia.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 140, easing: 'linear', fill: 'forwards' });
      este.anims = [saida, ...anims.filter(a => a.effect.target === copia)]; este.escondidos = []; este.els = [];
      saida.finished.then(() => { if (voo === este) { copia.remove(); voo = null; } }, () => {});
    } else { copia?.remove(); voo = null; }
  }, () => {});
  return true;
}
