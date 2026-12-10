<script>
  import { onMount, tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { S, ui } from './k86.svelte.js';
  import Ack from './Ack.svelte';
  import TelaAnimada from './TelaAnimada.svelte';
  import { flip } from 'svelte/animate';
  import { surgir, chegar, flipDur, ease, abrir as abrirAltura } from './movimento.js';
  import { reenquadrar } from './camera.js';
  import { W, H, MAX_QUADROS, tempoQuadro, areaEnvio as medirArea, decodificar, ajustePadrao, desenhar, quadroFinal, miniatura, codificar, estimar, duracao } from './tela.js';

  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const cabo = $derived(S.conn === 'cabo');
  const LUGAR = ['GIF', 'Image 1', 'Image 2', 'Image 3', 'Image 4', 'Image 5'];
  const SEM_CABO = $derived(S.conn === 'off'
    ? 'Connect the keyboard with the USB cable to send.'
    : 'Images only go over the USB cable. Plug it in and set the switch on the back to USB.');

  // ---------- galeria ----------
  let itens = $state([]);
  let reg = $state({ lugares: [], principal: null });
  let vista = $state('galeria');
  let aviso = $state(null);                // { texto, erro?, desfazer? }
  let menu = $state(null), menuTeclado = $state(false);
  let editando = $state(null), nomeNovo = $state(''), campo = $state();
  let apagado = null;
  let limpar = $state(false), limpando = $state(false), ackLimpar = $state(null);
  let importando = $state(false);

  const lugaresDe = id => reg.lugares.flatMap((l, i) => (l.item === id && l.estado === 'cheio' ? [i] : []));
  function meta(it) {
    const v = [it.tipo === 'gif' ? `GIF · ${it.quadros} frames` : 'Image'];
    const em = lugaresDe(it.id);
    if (em.length) v.push(em.length === 1 ? `In ${LUGAR[em[0]]}` : 'On the keyboard');
    return v.join(' · ');
  }
  const desconhecidos = $derived(reg.lugares.some(l => l.estado === '?'));

  async function carregar() {
    const r = await invoke('tela_listar').catch(() => null);
    if (r) { itens = r.itens; reg = r.registro; }
  }

  function avisar(texto, extra = {}) { aviso = { texto, ...extra }; }

  // prévia ajustada logo depois de importar, para o cartão não ficar vazio
  async function preparar(it) {
    try {
      const buf = await invoke('tela_arquivo', { id: it.id });
      const { quadros: q, duracoes } = await decodificar(new Uint8Array(buf), it.ext);
      const a = ajustePadrao(q.length, duracoes);
      const campos = { tipo: q.length > 1 ? 'gif' : 'imagem', quadros: q.length, ajuste: a, miniatura: await miniatura(q[0], a) };
      q.forEach(b => b.close());
      return (await invoke('tela_mudar', { id: it.id, campos })) ?? it;
    } catch {
      return null;
    }
  }

  async function importar() {
    if (importando) return;
    importando = true; aviso = null;
    const r = await invoke('tela_importar').catch(() => null);
    if (r?.cancelado) { importando = false; return; }
    const prontos = [], ruins = [];
    for (const it of r?.itens ?? []) {
      const p = await preparar(it);
      if (p) prontos.push(p);
      else { ruins.push(it.nome); invoke('tela_apagar', { id: it.id }); }
    }
    importando = false;
    await carregar();
    if (ruins.length) avisar(`Couldn’t open ${ruins.join(', ')}. The file may be damaged.`, { erro: true });
    else if (r?.erro) avisar(r.erro, { erro: true });
    else if (!r) avisar('Couldn’t open the files.', { erro: true });
    // um arquivo só: o próximo passo é ajustar e enviar
    if (prontos.length === 1 && !ruins.length) abrir(prontos[0]);
  }

  // ---------- menu ⋯ (mesma receita do Backup) ----------
  async function abrirMenu(id, porTecla) {
    menu = menu === id ? null : id; menuTeclado = porTecla;
    if (menu) { await tick(); document.querySelector(`#tm-${id} [role=menuitem]`)?.focus(); }
  }
  function fecharMenu(focar = true) {
    const id = menu; menu = null;
    if (focar && id) document.getElementById(`tmb-${id}`)?.focus();
  }
  function teclaMenu(e) {
    const it = [...e.currentTarget.querySelectorAll('[role=menuitem]')];
    const i = it.indexOf(document.activeElement);
    if (e.key === 'ArrowDown') it[(i + 1) % it.length].focus();
    else if (e.key === 'ArrowUp') it[(i - 1 + it.length) % it.length].focus();
    else if (e.key === 'Home') it[0].focus();
    else if (e.key === 'End') it[it.length - 1].focus();
    else if (e.key === 'Escape') fecharMenu();
    else if (e.key === 'Tab') { fecharMenu(false); return; }
    else return;
    e.preventDefault();
  }

  async function renomear(it) {
    fecharMenu(false);
    editando = it.id; nomeNovo = it.nome;
    await tick(); campo?.select();
  }
  async function salvarNome(it) {
    if (editando !== it.id) return;
    editando = null;
    const nome = nomeNovo.trim();
    if (!nome || nome === it.nome) return;
    const r = await invoke('tela_mudar', { id: it.id, campos: { nome } }).catch(() => null);
    if (r) itens = itens.map(x => (x.id === it.id ? r : x));
    else avisar('Couldn’t rename it.', { erro: true });
  }

  // some na hora e só vai ao disco depois de 6 s, para dar tempo de desfazer
  function confirmarApagar() {
    if (!apagado) return;
    clearTimeout(apagado.t);
    invoke('tela_apagar', { id: apagado.it.id }).catch(() => {});
    apagado = null;
  }
  function apagar(it) {
    fecharMenu(false);
    confirmarApagar();
    itens = itens.filter(x => x.id !== it.id);
    apagado = { it, t: setTimeout(() => { confirmarApagar(); if (aviso?.apagou) aviso = null; }, 6000) };
    avisar(`Deleted ${it.nome} from the gallery.`, { apagou: true, desfazer: () => {
      if (!apagado) return;
      clearTimeout(apagado.t);
      itens = [...itens, apagado.it].sort((a, b) => b.criado - a.criado);
      apagado = null; aviso = null;
    } });
  }
  function desfazer() { const f = aviso?.desfazer; aviso = null; f?.(); }

  // ---------- limpar e enviar de volta ----------
  // O teclado só sabe apagar tudo (cmd 172). Para "apagar um", o app limpa e reenvia os que a pessoa deixou marcados.
  let devolver = $state({});               // lugar → true (enviar de volta)
  let fase = $state(null);                 // null | { etapa: 'limpando' } | { etapa: 'enviando', i, de, nome }

  // o que cada lugar tem e se dá para enviar de volta (precisa estar na galeria)
  const voltaveis = $derived(reg.lugares.map((l, i) => {
    const item = l.estado === 'cheio' && l.item ? itens.find(x => x.id === l.item) : null;
    const ajuste = item ? (l.ajuste ?? item.ajuste) : null;
    const n = item ? (i === 0 ? (ajuste ? ajuste.fim - ajuste.ini + 1 : item.quadros) : 1) : 0;
    return { i, l, item, ajuste, seg: item ? estimar(n, ajuste?.area ?? W * H) : 0 };
  }));
  // só entra na lista o que o app conhece: vazios e não sabidos ficam de fora
  const listados = $derived(voltaveis.filter(v => v.l.estado === 'cheio'));
  const escolhidos = $derived(voltaveis.filter(v => v.item && devolver[v.i]));
  const tempoLimpar = $derived(duracao(15 + escolhidos.reduce((t, v) => t + v.seg + 0.5, 0)));

  function abrirLimpar() {
    if (limpar) { limpar = false; return; }
    devolver = Object.fromEntries(voltaveis.filter(v => v.item).map(v => [v.i, true]));
    limpar = true;
  }

  async function reenviar(v) {
    const buf = await invoke('tela_arquivo', { id: v.item.id });
    const d = await decodificar(new Uint8Array(buf), v.item.ext);
    const a = { ...ajustePadrao(d.quadros.length, d.duracoes), ...(v.ajuste ?? {}) };
    a.fim = Math.min(a.fim, d.quadros.length - 1); a.ini = Math.min(a.ini, a.fim);
    try {
      if (v.i === 0 && a.fim === a.ini) return { ok: false, erro: 'The GIF needs at least 2 frames.' };
      const c = codificar(v.i, d.quadros, a);
      ui.tela = { feito: 0, total: c.quadros };
      areaEnvio = (c.rect[2] - c.rect[0]) * (c.rect[3] - c.rect[1]);
      const r = await invoke('tela_enviar', c.corpo);
      if (r?.ok) {
        const mini = await miniatura(d.quadros[a.ini], a);
        reg = await invoke('tela_registrar', { lugar: v.i, item: v.item.id, nome: v.item.nome, quadros: c.quadros, miniatura: mini, ajuste: { ...a, area: areaEnvio } });
      }
      return r;
    } finally {
      d.quadros.forEach(b => b.close());
    }
  }

  async function limparTela() {
    if (!cabo || limpando) return;
    // a página principal é a última gravada: a que era principal vai por último, para continuar principal
    const lista = [...escolhidos].sort((a, b) => (a.i === reg.principal) - (b.i === reg.principal));
    limpando = true; ui.travado = true; ui.ocupado = true; aviso = null;
    ackLimpar = { fase: 'sending', show: true };
    fase = { etapa: 'limpando' };
    let ok = false, erro = null;
    const r = await invoke('tela_limpar').catch(() => null);
    if (r?.ok) {
      reg = r.registro; ok = true;
      for (const [k, v] of lista.entries()) {
        fase = { etapa: 'enviando', i: k + 1, de: lista.length, nome: v.item.nome };
        const e = await reenviar(v).catch(() => null);
        if (!e?.ok) { ok = false; erro = `Cleared, but ${v.item.nome} didn’t go back. ${e?.erro ?? 'The keyboard didn’t respond.'} Send it again from the gallery.`; break; }
      }
    } else erro = r?.erro ?? 'The keyboard didn’t respond.';
    limpando = false; ui.travado = false; ui.ocupado = false; ui.tela = null; fase = null;
    if (erro) avisar(erro, { erro: true });
    const f = ok ? 'ok' : 'fail';
    ackLimpar = { fase: f, show: true };
    // o check aparece no próprio botão; depois a confirmação se fecha
    setTimeout(() => { ackLimpar = { fase: f, show: false }; if (ok) limpar = false; }, 1500);
  }

  // ---------- editor ----------
  let it = $state(null);                   // item aberto
  let carregando = $state(false), erroAbrir = $state(false);
  let quadros = [];                        // ImageBitmap de cada quadro (fora do $state)
  let n = $state(0);
  let aj = $state(null);
  let alvo = $state(1);                    // lugar 1..5 para imagem fixa
  let quadro = $state(0);                  // quadro mostrado na prévia
  let tocando = $state(!reduce);
  let cabeca = $state(null);               // posição contínua da agulha enquanto toca
  let enviando = $state(false), resultado = $state(null), ackEnvio = $state(null);
  let areaEnvio = W * H;

  const ehGif = $derived(n > 1);
  const lugarEnvio = $derived(ehGif ? 0 : alvo);
  const mantidos = $derived(aj ? aj.fim - aj.ini + 1 : 0);
  const estimativa = $derived(duracao(estimar(ehGif ? mantidos : 1)));

  function descreverLugar(i) {
    const l = reg.lugares[i];
    if (!l || l.estado === '?') return 'Replaces whatever is there now';
    if (l.estado === 'vazio') return 'Empty now';
    return l.item === it?.id ? 'Already holds this one' : `Replaces ${l.nome}`;
  }

  function sugerirAlvo() {
    const ls = reg.lugares;
    const mesmo = ls.findIndex((l, i) => i > 0 && l.item === it.id);
    if (mesmo > 0) return mesmo;
    const vazio = ls.findIndex((l, i) => i > 0 && l.estado === 'vazio');
    return vazio > 0 ? vazio : 1;
  }

  async function abrir(item) {
    if (enviando) return;
    fecharMenu(false);
    it = item; vista = 'editor'; carregando = true; erroAbrir = false; resultado = null; aviso = null;
    quadros.forEach(b => b.close()); quadros = []; n = 0; aj = null;
    await tick();
    reenquadrar(item.miniatura); // a câmera mergulha na tela do teclado até a prévia
    document.getElementById('edTitulo')?.focus();
    try {
      const buf = await invoke('tela_arquivo', { id: item.id });
      const d = await decodificar(new Uint8Array(buf), item.ext);
      if (it?.id !== item.id) { d.quadros.forEach(b => b.close()); return; }
      quadros = d.quadros; n = quadros.length;
      const a = { ...ajustePadrao(n, d.duracoes), ...(item.ajuste ?? {}) };
      a.fim = Math.min(a.fim, n - 1); a.ini = Math.min(a.ini, a.fim);
      if (n > 1 && a.fim === a.ini) a.ini = Math.max(0, a.fim - 1);
      atrasoOriginal = ajustePadrao(n, d.duracoes).atraso;
      area = W * H;
      aj = a; quadro = a.ini; alvo = sugerirAlvo();
    } catch {
      erroAbrir = true;
    }
    carregando = false;
  }

  let salvarT;
  function salvarDepois() {
    clearTimeout(salvarT);
    salvarT = setTimeout(salvarAjuste, 500);
  }
  async function salvarAjuste() {
    clearTimeout(salvarT);
    if (!it || !aj || !quadros.length) return;
    const campos = { ajuste: $state.snapshot(aj), miniatura: await miniatura(quadros[aj.ini], aj) };
    const r = await invoke('tela_mudar', { id: it.id, campos }).catch(() => null);
    if (r) itens = itens.map(x => (x.id === r.id ? r : x));
  }

  async function voltar() {
    if (enviando) return;
    const id = it?.id;
    await salvarAjuste();
    vista = 'galeria'; it = null; resultado = null;
    await tick();
    reenquadrar(reg.lugares[reg.principal]?.miniatura); // e sai dela de volta à miniatura principal
    (document.getElementById(`card-${id}`) ?? document.getElementById('tlTitulo'))?.focus({ focusVisible: false });
  }

  function mudar(campos) {
    Object.assign(aj, campos);
    resultado = null;
    salvarDepois();
  }

  function girar(d) { mudar({ giro: (aj.giro + d + 360) % 360, x: 0, y: 0 }); }
  function centralizar() { mudar({ x: 0, y: 0, zoom: 1 }); }

  // ---------- prévia ----------
  let palco = $state(), tela = $state(), faixa = $state(), caixaFaixa = $state();
  let tamPalco = $state({ w: 0, h: 0 }), tamFaixa = $state(0);
  const fim = new OffscreenCanvas(W, H);

  function geometria() {
    const { w, h } = tamPalco;
    const k = Math.min((w * 0.74) / W, (h * 0.74) / H);
    return { k, ox: (w - W * k) / 2, oy: (h - H * k) / 2 };
  }

  function pintar() {
    if (!tela || !aj || !quadros.length || !tamPalco.w) return;
    const dpr = devicePixelRatio || 1;
    const { w, h } = tamPalco;
    if (tela.width !== Math.round(w * dpr)) { tela.width = Math.round(w * dpr); tela.height = Math.round(h * dpr); }
    const ctx = tela.getContext('2d');
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    const bmp = quadros[quadro] ?? quadros[0];
    const { k, ox, oy } = geometria();
    // o que fica de fora, apagado; dentro, o resultado de verdade em 240×135
    ctx.globalAlpha = 0.28; ctx.imageSmoothingEnabled = true;
    desenhar(ctx, bmp, aj, k, ox, oy);
    ctx.globalAlpha = 1;
    quadroFinal(bmp, aj, fim);
    ctx.imageSmoothingEnabled = k < 2;
    ctx.drawImage(fim, ox, oy, W * k, H * k);
    ctx.lineWidth = 2; ctx.strokeStyle = '#020617';
    ctx.strokeRect(ox - 1, oy - 1, W * k + 2, H * k + 2);
  }

  function pintarFaixa() {
    if (!faixa || !aj || n < 2 || !tamFaixa) return;
    const dpr = devicePixelRatio || 1, hF = 44;
    faixa.width = Math.round(tamFaixa * dpr); faixa.height = hF * dpr;
    const ctx = faixa.getContext('2d');
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    // miniaturas no formato da tela (240×135), tantas quantas cabem, amostradas ao longo do GIF
    const m = Math.max(1, Math.min(n, Math.floor(tamFaixa / ((W * hF) / H + 2))));
    const cw = tamFaixa / m, k = Math.max(hF / H, cw / W), mw = W * k;
    ctx.clearRect(0, 0, tamFaixa, hF);
    for (let j = 0; j < m; j++) {
      const i = Math.min(n - 1, Math.floor(((j + 0.5) / m) * n));
      const x = j * cw;
      ctx.save();
      ctx.beginPath(); ctx.rect(x + 1, 0, cw - 2, hF); ctx.clip();
      ctx.fillStyle = '#000'; ctx.fillRect(x, 0, cw, hF);
      desenhar(ctx, quadros[i], aj, k, x + cw / 2 - mw / 2, (hF - H * k) / 2);
      ctx.restore();
    }
  }

  $effect(() => {
    aj?.x; aj?.y; aj?.zoom; aj?.modo; aj?.giro; quadro; tamPalco.w; tamPalco.h; carregando;
    pintar();
  });
  $effect(() => {
    aj?.modo; aj?.giro; aj?.zoom; aj?.x; aj?.y; tamFaixa; n; carregando;
    pintarFaixa();
  });

  // GIF tocando dentro do trecho escolhido, na velocidade escolhida
  $effect(() => {
    if (!tocando || !ehGif || !aj || vista !== 'editor') return;
    let ultimo = performance.now(), raf;
    const passo = agora => {
      const dt = tempoQuadro(aj.atraso, area); // a prévia toca no ritmo real do teclado
      if (agora - ultimo >= dt) {
        ultimo += dt * Math.floor((agora - ultimo) / dt);
        if (agora - ultimo > dt) ultimo = agora;
        quadro = quadro >= aj.fim || quadro < aj.ini ? aj.ini : quadro + 1;
      }
      // a agulha anda dentro do quadro, sem pular de um para o outro
      cabeca = quadro + Math.min(1, (agora - ultimo) / dt);
      raf = requestAnimationFrame(passo);
    };
    raf = requestAnimationFrame(passo);
    return () => { cancelAnimationFrame(raf); cabeca = null; };
  });

  // arrastar para posicionar, roda para aproximar
  let arraste = $state(null);
  function apertar(e) {
    if (!aj || enviando) return;
    arraste = { x: e.clientX, y: e.clientY, ax: aj.x, ay: aj.y };
    e.currentTarget.setPointerCapture(e.pointerId);
  }
  function mover(e) {
    if (!arraste) return;
    const { k } = geometria();
    aj.x = Math.round(arraste.ax + (e.clientX - arraste.x) / k);
    aj.y = Math.round(arraste.ay + (e.clientY - arraste.y) / k);
  }
  function soltar() { if (arraste) { arraste = null; mudar({}); } }
  function roda(e) {
    if (!aj || enviando) return;
    e.preventDefault();
    mudar({ zoom: Math.min(4, Math.max(1, +(aj.zoom * Math.pow(1.1, -e.deltaY / 100)).toFixed(2))) });
  }
  function teclaPalco(e) {
    if (!aj || enviando) return;
    const p = e.shiftKey ? 10 : 1;
    const m = { ArrowLeft: [-p, 0], ArrowRight: [p, 0], ArrowUp: [0, -p], ArrowDown: [0, p] }[e.key];
    if (m) mudar({ x: aj.x + m[0], y: aj.y + m[1] });
    else if (e.key === '+' || e.key === '=') mudar({ zoom: Math.min(4, +(aj.zoom + 0.1).toFixed(2)) });
    else if (e.key === '-') mudar({ zoom: Math.max(1, +(aj.zoom - 0.1).toFixed(2)) });
    else if (e.key === '0') centralizar();
    else return;
    e.preventDefault();
  }

  // ---------- trecho do GIF ----------
  function mudarIni(v) {
    v = Math.max(0, Math.min(Math.round(v), aj.fim - 1));
    if (v === aj.ini) return;
    const fim = Math.min(aj.fim, v + MAX_QUADROS - 1);
    mudar({ ini: v, fim }); manterQuadro();
  }
  function mudarFim(v) {
    v = Math.min(n - 1, Math.max(Math.round(v), aj.ini + 1));
    if (v === aj.fim) return;
    const ini = Math.max(aj.ini, v - MAX_QUADROS + 1);
    mudar({ ini, fim: v }); manterQuadro();
  }
  // a reprodução segue de onde está; só volta para dentro se o quadro ficou fora do trecho
  function manterQuadro() {
    if (quadro < aj.ini || quadro > aj.fim) quadro = aj.ini;
  }

  // arrastar uma alça (ou clicar na faixa para ver um quadro)
  let alca = $state(null);
  let posAlca = $state(0);                 // borda da alça em arraste, de 0 a 1, sem degraus
  function quadroEm(e) {
    const r = caixaFaixa.getBoundingClientRect();
    return Math.max(0, Math.min(n - 1, Math.floor(((e.clientX - r.left) / r.width) * n)));
  }
  function apertarAlca(e, qual) {
    if (enviando) return;
    e.preventDefault(); e.stopPropagation();
    alca = qual; posAlca = qual === 'ini' ? aj.ini / n : (aj.fim + 1) / n; e.currentTarget.focus();
    e.currentTarget.setPointerCapture(e.pointerId);
  }
  function moverAlca(e) {
    if (!alca) return;
    const r = caixaFaixa.getBoundingClientRect();
    let f = (e.clientX - r.left) / r.width;
    // a alça acompanha o ponteiro; o trecho muda quando ela passa da metade de um quadro
    if (alca === 'ini') { f = Math.max(0, Math.min(f, aj.fim / n)); posAlca = f; mudarIni(Math.round(f * n)); }
    else { f = Math.min(1, Math.max(f, (aj.ini + 2) / n)); posAlca = f; mudarFim(Math.round(f * n) - 1); }
  }
  function soltarAlca() { alca = null; }
  const bIni = $derived(aj ? (alca === 'ini' ? posAlca : aj.ini / n) : 0);
  const bFim = $derived(aj ? (alca === 'fim' ? posAlca : (aj.fim + 1) / n) : 1);
  function clicarFaixa(e) {
    if (enviando || alca) return;
    e.preventDefault();
    const q = quadroEm(e);
    quadro = Math.max(aj.ini, Math.min(aj.fim, q));
    tocando = false;
  }
  function teclaAlca(e, qual) {
    const p = e.shiftKey ? 10 : 1, v = qual === 'ini' ? aj.ini : aj.fim;
    const novo = { ArrowLeft: v - p, ArrowDown: v - p, ArrowRight: v + p, ArrowUp: v + p, Home: 0, End: n - 1 }[e.key];
    if (novo === undefined) return;
    e.preventDefault();
    if (qual === 'ini') mudarIni(novo); else mudarFim(novo);
  }

  // velocidade: mais à direita é mais rápido. O número é o que o teclado toca de verdade:
  // o atraso mandado (10–255 ms) mais o tempo que ele leva para desenhar o quadro (depende da área)
  let area = $state(W * H);
  let areaT;
  $effect(() => {
    if (!aj || !ehGif || !quadros.length) return;
    aj.modo; aj.zoom; aj.x; aj.y; aj.giro; aj.ini; aj.fim;
    clearTimeout(areaT);
    areaT = setTimeout(() => { if (aj && quadros.length) area = medirArea(quadros, aj); }, 400);
  });
  const fpsDe = atraso => 1000 / tempoQuadro(atraso, area);
  const fmtFps = f => (f < 10 ? f.toFixed(1) : String(Math.round(f)));
  const fps = $derived(aj ? fpsDe(aj.atraso) : 10);
  let atrasoOriginal = $state(100);
  // o controle anda pelo atraso ao contrário (direita = menos atraso)
  function mudarVel(v) { mudar({ atraso: 265 - +v }); }

  // ---------- envio ----------
  const restante = $derived.by(() => {
    if (!ui.tela) return '';
    const falta = ui.tela.total - ui.tela.feito;
    return duracao(estimar(Math.max(1, falta), areaEnvio) - 0.5);
  });

  async function enviar() {
    if (!cabo || enviando || !aj) return;
    const lugar = lugarEnvio, item = it;
    enviando = true; ui.travado = true; ui.ocupado = true; resultado = null; aviso = null;
    ui.tela = { feito: 0, total: ehGif ? mantidos : 1 };
    ackEnvio = { fase: 'sending', show: true };
    await tick();
    let r;
    try {
      const c = codificar(lugar, quadros, aj);
      areaEnvio = (c.rect[2] - c.rect[0]) * (c.rect[3] - c.rect[1]);
      r = await invoke('tela_enviar', c.corpo);
      if (r?.ok) {
        const mini = await miniatura(quadros[aj.ini], aj);
        reg = await invoke('tela_registrar', { lugar, item: item.id, nome: item.nome, quadros: c.quadros, miniatura: mini, ajuste: { ...$state.snapshot(aj), area: areaEnvio } });
        salvarAjuste();
      }
    } catch (e) {
      r = { ok: false, erro: null };
    }
    enviando = false; ui.travado = false; ui.ocupado = false; ui.tela = null;
    resultado = r?.ok ? { ok: true } : { ok: false, texto: r?.erro ?? 'The keyboard didn’t respond. Check the cable and send again.' };
    const fase = r?.ok ? 'ok' : 'fail';
    ackEnvio = { fase, show: true };
    setTimeout(() => (ackEnvio = { fase, show: false }), 1500);
  }

  // ---------- montagem ----------
  onMount(() => {
    carregar();
    const fora = e => { if (menu && !e.target.closest('.menu-caixa')) fecharMenu(false); };
    document.addEventListener('pointerdown', fora);
    return () => { document.removeEventListener('pointerdown', fora); confirmarApagar(); quadros.forEach(b => b.close()); };
  });

  $effect(() => {
    if (!palco) return;
    const ro = new ResizeObserver(([e]) => (tamPalco = { w: e.contentRect.width, h: e.contentRect.height }));
    ro.observe(palco);
    return () => ro.disconnect();
  });
  $effect(() => {
    if (!caixaFaixa) return;
    const ro = new ResizeObserver(([e]) => (tamFaixa = e.contentRect.width));
    ro.observe(caixaFaixa);
    return () => ro.disconnect();
  });
</script>

<svelte:window onkeydown={e => { if (vista === 'editor' && e.key === 'Escape' && !enviando && !e.target.closest?.('input, .menu')) { e.preventDefault(); voltar(); } }} />

{#if vista === 'galeria'}
  <div class="flex flex-col gap-8" in:surgir={{ y: 0 }}>
    <h1 id="tlTitulo" tabindex="-1" class="text-[20px] font-semibold focus:outline-none">Screen</h1>

    <!-- O que o app mandou para cada lugar do teclado -->
    <section aria-labelledby="tlNoTeclado">
      <h2 id="tlNoTeclado" class="mb-3 text-[15px] font-semibold">On the keyboard</h2>
      <ul class="lugares">
        {#each reg.lugares as l, i}
          {@const item = l.item ? itens.find(x => x.id === l.item) : null}
          {@const principal = reg.principal === i}
          <li class="flex min-w-0 flex-col gap-2">
            {#if item}
              <button type="button" class="thumb" class:principal aria-label="Edit {item.nome}" disabled={enviando} onclick={() => abrir(item)}>
                {#if i === 0 && l.ajuste}
                  {#key l.quando}<TelaAnimada {item} ajuste={l.ajuste} miniatura={l.miniatura} />{/key}
                {:else}<img src={l.miniatura} alt="">{/if}
              </button>
            {:else}
              <div class="thumb" class:principal class:vazio={l.estado === 'vazio'} class:incerto={l.estado === '?'} aria-hidden="true">
                {#if l.estado === 'cheio'}<img src={l.miniatura} alt="">
                {:else if l.estado === '?'}<span class="interroga">?</span>{/if}
              </div>
            {/if}
            <div class="legenda min-w-0 text-[13px] leading-[18px]">
              <p class="truncate"><span class="font-semibold">{LUGAR[i]}</span>
                <span class="text-slate-600">· {l.estado === 'cheio' ? l.nome : l.estado === 'vazio' ? 'Empty' : 'Unknown'}</span></p>
              {#if principal}<p class="font-semibold">Main page</p>{/if}
            </div>
          </li>
        {/each}
      </ul>
      {#if desconhecidos}
        <p class="mt-3 text-[13px] text-slate-600">Unknown: sent before this app, or by another one. The keyboard can’t send its images back.</p>
      {/if}
    </section>

    <!-- Galeria -->
    <section aria-labelledby="tlGaleria">
      <div class="mb-3 flex items-center justify-between gap-4">
        <h2 id="tlGaleria" class="text-[15px] font-semibold">Gallery</h2>
        <button type="button" class="btn" disabled={importando} onclick={importar}><svg class="imp" viewBox="0 0 16 16" aria-hidden="true"><path d="M8 2.5V10M5.2 7.3L8 10l2.8-2.7M3 9v3.5a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1V9"/></svg>{importando ? 'Importing…' : 'Import…'}</button>
      </div>

      <div class="reveal" class:on={!!aviso}><div>
        <!-- aviso no formato do aviso de reset do Backup; erro com borda vermelha -->
        <div class="aviso mb-4" class:erro={aviso?.erro} role={aviso?.erro ? 'alert' : 'status'} aria-live="polite">
          {#if aviso?.erro}
            <svg class="mt-0.5 h-5 w-5 flex-none text-red-600" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M10 2.8l8 14H2z"/><path d="M10 8v4M10 14.6v.1"/></svg>
          {:else}
            <svg class="mt-0.5 h-5 w-5 flex-none" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="10" cy="10" r="7.5"/><path d="M10 9v4.5M10 6.4v.1"/></svg>
          {/if}
          <p class="min-w-0 flex-1 text-[15px]">{aviso?.texto ?? ''}</p>
          <div class="flex flex-none items-center gap-4">
            {#if aviso?.desfazer}<button type="button" class="lnk py-0" onclick={desfazer}>Undo</button>{/if}
            <button type="button" class="fechar" aria-label="Dismiss" onclick={() => (aviso = null)}>
              <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8"/></svg>
            </button>
          </div>
        </div>
      </div></div>

      {#if !itens.length}
        <p class="border-y border-slate-200 py-4 text-[15px] text-slate-700" transition:abrirAltura={{ duration: 260 }}>No images yet. Import a GIF or a picture to put it on the keyboard’s screen.</p>
      {:else}
        <ul class="galeria" transition:abrirAltura={{ duration: 260 }}>
          {#each itens as g (g.id)}
            <li class="flex min-w-0 flex-col gap-2" in:chegar animate:flip={{ duration: flipDur, easing: ease }}>
              <button type="button" id="card-{g.id}" class="thumb" aria-label="Edit {g.nome}" onclick={() => abrir(g)}>
                {#if g.miniatura}<img src={g.miniatura} alt="">{/if}
              </button>
              <div class="flex items-start justify-between gap-1">
                <div class="min-w-0 flex-1">
                  {#if editando === g.id}
                    <input bind:this={campo} bind:value={nomeNovo} class="nome" maxlength="60" aria-label="Name"
                           onkeydown={e => { if (e.key === 'Enter') salvarNome(g); if (e.key === 'Escape') { editando = null; document.getElementById(`tmb-${g.id}`)?.focus(); } }}
                           onblur={() => salvarNome(g)}>
                  {:else}
                    <p class="truncate text-[15px] font-semibold leading-[20px]">{g.nome}</p>
                  {/if}
                  <p class="truncate text-[13px] text-slate-600">{meta(g)}</p>
                </div>
                <div class="menu-caixa relative -mr-2 -mt-1.5">
                  <button type="button" id="tmb-{g.id}" class="dots" aria-label="More for {g.nome}" aria-haspopup="menu"
                          aria-expanded={menu === g.id} onclick={e => abrirMenu(g.id, e.detail === 0)}>
                    <svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="3.5" cy="8" r="1.3"/><circle cx="8" cy="8" r="1.3"/><circle cx="12.5" cy="8" r="1.3"/></svg>
                  </button>
                  <div id="tm-{g.id}" class="menu" class:open={menu === g.id} class:kb={menuTeclado} role="menu" tabindex="-1"
                       aria-labelledby="tmb-{g.id}" onkeydown={teclaMenu}>
                    <button type="button" role="menuitem" tabindex="-1" onclick={() => renomear(g)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10.5 2.8l2.7 2.7-7.4 7.4H3.1v-2.7z"/></svg>Rename</button>
                    <button type="button" role="menuitem" tabindex="-1" class="perigo" onclick={() => apagar(g)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.5 4.5h11M6 4.5V3h4v1.5M4 4.5l.7 9h6.6l.7-9"/></svg>Delete</button>
                  </div>
                </div>
              </div>
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    <!-- Limpar a tela do teclado: a única ação destrutiva da tela, em vermelho -->
    <section aria-label="Clear the keyboard screen" class="flex flex-col border-t border-slate-200 pt-6">
      <div class="flex flex-wrap items-center gap-x-3 gap-y-1">
        <button type="button" class="lnk apagar" disabled={!cabo || limpando} aria-expanded={limpar} aria-controls="tlLimpar"
                onclick={abrirLimpar}>
          <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M3.5 5.5h13M8 5.5V3.8h4v1.7M5.5 5.5l.8 10.7h7.4l.8-10.7M8.5 8.5v5M11.5 8.5v5"/></svg>
          Clear the keyboard screen…
        </button>
        <p class="text-[13px] text-slate-600">{cabo ? 'Erases the GIF and the images, then sends back the ones you keep.' : SEM_CABO}</p>
      </div>
      <div class="reveal" class:on={limpar && cabo}><div>
        <div id="tlLimpar" class="flex max-w-[720px] flex-col gap-4 pt-4" inert={!limpar}>
          <p class="text-[15px]"><span class="font-semibold text-red-700">This can’t be undone on the keyboard.</span>
            The keyboard can only erase everything at once, so the app sends back what you keep checked.</p>

          {#if listados.length}
          <fieldset disabled={limpando}>
            <legend class="mb-1 text-[15px] font-semibold">Send back after clearing</legend>
            <ul class="volta">
              {#each listados as v}
                <li>
                  <label class="flex items-center gap-3 py-2" class:cursor-pointer={!!v.item} class:text-slate-500={!v.item}>
                    <input type="checkbox" class="cb" checked={!!v.item && !!devolver[v.i]} disabled={!v.item}
                           onchange={e => (devolver[v.i] = e.currentTarget.checked)}>
                    <span class="mini" class:sem={!v.item} aria-hidden="true">{#if v.l.estado === 'cheio'}<img src={v.l.miniatura} alt="">{/if}</span>
                    <span class="min-w-0 flex-1 truncate text-[15px]"><span class="font-semibold">{LUGAR[v.i]}</span>
                      · {v.l.nome}</span>
                    <span class="flex-none text-[13px] text-slate-600 tabular">
                      {#if v.item}About {duracao(v.seg)}{:else}Not in the gallery{/if}
                    </span>
                  </label>
                </li>
              {/each}
            </ul>
          </fieldset>
          {/if}

          {#if fase}
            <div role="status" aria-live="polite" class="flex flex-col gap-2">
              <span class="text-[15px] font-semibold tabular">
                {#if fase.etapa === 'limpando'}Clearing the screen…
                {:else}Sending back {fase.i} of {fase.de}: {fase.nome}{#if ui.tela?.total > 1} · frame {Math.min(ui.tela.total, ui.tela.feito + 1)} of {ui.tela.total}{/if}{/if}
              </span>
              <p class="text-[13px] text-slate-600">Keep the cable plugged in. The other sections open again when it’s done.</p>
            </div>
          {/if}

          <div class="flex items-center gap-4">
            <button type="button" class="btn danger com-ack min-w-[164px]" disabled={limpando} onclick={limparTela}>
              {limpando ? 'Clearing…' : escolhidos.length ? `Clear and send back ${escolhidos.length}` : 'Clear everything'}<span class="btn-ack"><Ack a={ackLimpar} /></span>
            </button>
            <button type="button" class="lnk" disabled={limpando} onclick={() => (limpar = false)}>Cancel</button>
            <span class="ml-auto text-[13px] text-slate-600 tabular">About {tempoLimpar}</span>
          </div>
        </div>
      </div></div>
    </section>
  </div>

{:else}
  <!-- Editor -->
  <div class="flex flex-col gap-6" in:surgir={{ y: 0, duration: 420 }}>
    <div class="flex min-w-0 items-center gap-2">
      <button type="button" id="edVoltar" class="voltar" aria-label="Back to the gallery" disabled={enviando} onclick={voltar}>
        <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M12.5 4.5L7 10l5.5 5.5"/></svg>
      </button>
      <h1 id="edTitulo" tabindex="-1" class="truncate text-[20px] font-semibold focus:outline-none">{it?.nome}</h1>
    </div>

    {#if erroAbrir}
      <p class="text-[15px]">This file couldn’t be opened. It may be damaged, or in a format the app can’t read.</p>
    {:else}
      <div class="editor">
        <!-- prévia: dentro do contorno, o que o teclado vai mostrar; arrastar e setas movem (superfície 2D, por isso "application") -->
        <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
        <div class="flex min-w-0 flex-col gap-3">
        <div bind:this={palco} class="palco" class:pegando={!!arraste} tabindex={carregando ? -1 : 0} role="application"
             aria-roledescription="preview" aria-describedby="edDica"
             aria-label="Preview at 240 × 135. Drag or use the arrow keys to move, plus and minus to zoom, 0 to center."
             onpointerdown={apertar} onpointermove={mover} onpointerup={soltar} onpointercancel={soltar} onwheel={roda} onkeydown={teclaPalco}>
          {#if carregando}<p class="absolute inset-0 grid place-items-center text-[15px] text-slate-600">Opening…</p>{/if}
          <canvas bind:this={tela} class="absolute inset-0 h-full w-full" aria-hidden="true"></canvas>
        </div>
          <div class="flex items-center justify-between gap-4" inert={carregando || !aj}>
            <p id="edDica" class="text-[13px] text-slate-600">Drag to move. Scroll to zoom.</p>
            <div class="flex items-center gap-2">
              <button type="button" class="lnk mr-2" disabled={enviando || (aj && !aj.x && !aj.y && aj.zoom === 1)} onclick={centralizar}>Center</button>
              <button type="button" class="ico" aria-label="Rotate left" title="Rotate left" disabled={enviando} onclick={() => girar(-90)}>
                <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M4 7.5A6.5 6.5 0 1 1 3.5 11"/><path d="M4 3v4.5h4.5"/></svg>
              </button>
              <button type="button" class="ico" aria-label="Rotate right" title="Rotate right" disabled={enviando} onclick={() => girar(90)}>
                <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M16 7.5A6.5 6.5 0 1 0 16.5 11"/><path d="M16 3v4.5h-4.5"/></svg>
              </button>
            </div>
          </div>
        </div>

        <!-- ajustes e envio -->
        <div class="flex min-w-0 flex-col" inert={carregando || !aj}>
          <div class="linhas">
            <div class="linha">
              <span id="edModo" class="rot">Fit</span>
              <div class="seg" style="--n: 2" role="radiogroup" aria-labelledby="edModo">
                <span class="ind" style="transform: translateX({aj?.modo === 'fit' ? 100 : 0}%)" aria-hidden="true"></span>
                {#each [['fill', 'Fill'], ['fit', 'Whole']] as [v, r]}
                  <label><input type="radio" name="modo" class="sr-only" value={v} checked={aj?.modo === v} disabled={enviando}
                                onchange={() => mudar({ modo: v, x: 0, y: 0, zoom: 1 })}>{r}</label>
                {/each}
              </div>
            </div>
            <div class="linha">
              <label for="edZoom" class="rot">Zoom</label>
              <div class="flex items-center gap-3">
                <input id="edZoom" type="range" class="faixa" min="100" max="400" step="5" disabled={enviando}
                       value={Math.round((aj?.zoom ?? 1) * 100)} style="--p: {((aj?.zoom ?? 1) - 1) / 3 * 100}%"
                       oninput={e => mudar({ zoom: +e.currentTarget.value / 100 })}>
                <span class="tabular w-[44px] flex-none text-right text-[15px]">{Math.round((aj?.zoom ?? 1) * 100)}%</span>
              </div>
            </div>
            {#if ehGif}
              <div class="linha">
                <label for="edFps" class="rot">Speed</label>
                <div class="flex min-w-0 flex-col">
                  <div class="flex items-center gap-3">
                    <input id="edFps" type="range" class="faixa" min="10" max="255" step="1" value={265 - (aj?.atraso ?? 100)} disabled={enviando}
                           style="--p: {((255 - (aj?.atraso ?? 100)) / 245) * 100}%"
                           aria-valuetext="{fmtFps(fps)} frames per second on the keyboard" oninput={e => mudarVel(e.currentTarget.value)}>
                    <span class="tabular w-[56px] flex-none text-right text-[15px]">{fmtFps(fps)} fps</span>
                  </div>
                  {#if aj && aj.atraso === 10}
                    <p class="text-[13px] text-slate-600">The fastest the keyboard plays this one.</p>
                  {:else if aj && aj.atraso !== atrasoOriginal}
                    <button type="button" class="lnk self-start py-0 text-[13px]" disabled={enviando}
                            onclick={() => mudar({ atraso: atrasoOriginal })}>Back to original ({fmtFps(fpsDe(atrasoOriginal))} fps)</button>
                  {/if}
                </div>
              </div>
            {/if}
            <div class="linha items-start">
              <span id="edAlvo" class="rot pt-2">Send to</span>
              <div class="min-w-0">
                {#if ehGif}
                  <p class="pt-2 text-[15px] font-semibold">GIF</p>
                {:else}
                  <div class="seg" style="--n: 5" role="radiogroup" aria-labelledby="edAlvo" aria-describedby="edAlvoInfo">
                    <span class="ind" style="transform: translateX({(alvo - 1) * 100}%)" aria-hidden="true"></span>
                    {#each [1, 2, 3, 4, 5] as v}
                      <label><input type="radio" name="alvo" class="sr-only" value={v} checked={alvo === v} disabled={enviando}
                                    aria-label="Image {v}" onchange={() => { alvo = v; resultado = null; }}>{v}</label>
                    {/each}
                  </div>
                {/if}
                <p id="edAlvoInfo" class="mt-1.5 truncate text-[13px] text-slate-600">
                  {ehGif ? descreverLugar(0) : `Image ${alvo}: ${descreverLugar(alvo).replace(/^./, c => c.toLowerCase())}`}
                </p>
              </div>
            </div>
          </div>

          <!-- botão e progresso na mesma célula (.pf-note): trocam com crossfade, sem a altura pular -->
          <div class="pf-note pt-5">
              <div role="status" aria-live="polite" class="flex flex-col gap-2" class:off={!enviando}>
                <div class="flex items-baseline justify-between gap-3 text-[15px]">
                  <span class="whitespace-nowrap font-semibold tabular">
                    {#if ui.tela?.total > 1}Frame {Math.min(ui.tela.total, ui.tela.feito + 1)} of {ui.tela.total}{:else}Sending…{/if}
                  </span>
                  <span class="whitespace-nowrap tabular text-[13px] text-slate-600">{restante} left</span>
                </div>
                <div class="prog" aria-hidden="true"><i style="width: {ui.tela ? (ui.tela.feito / ui.tela.total) * 100 : 0}%"></i></div>
                <p class="text-[13px] text-slate-600">Keep the cable plugged in. The other sections open again when it’s done.</p>
              </div>
              <div class="flex flex-col gap-2" class:off={enviando}>
              <button type="button" class="btn pri com-ack w-full" disabled={!cabo || !aj} aria-describedby="edEnvioInfo" onclick={enviar}>
                {resultado && !resultado.ok ? 'Send again' : 'Send to keyboard'}<span class="btn-ack"><Ack a={ackEnvio} /></span>
              </button>
              <p id="edEnvioInfo" class="text-[13px] text-slate-600" role={resultado ? 'status' : undefined}>
                {#if !cabo}{SEM_CABO}
                {:else if resultado?.ok}On the keyboard now, as the main page.
                {:else if resultado}<span class="font-semibold text-slate-950">{resultado.texto}</span>
                {:else}About {estimativa}. It becomes the main page.{/if}
              </p>
              </div>
          </div>
        </div>
      </div>

      {#if ehGif && aj}
        <!-- trecho do GIF, na largura inteira -->
        <section aria-labelledby="edQuadros" class="flex flex-col gap-2">
          <div class="flex items-baseline gap-3">
            <h2 id="edQuadros" class="text-[15px] font-semibold">Frames</h2>
            <p class="tabular text-[13px] text-slate-600">
              {aj.ini + 1}–{aj.fim + 1} · {mantidos} of {n} kept{n > MAX_QUADROS ? ` · the keyboard holds up to ${MAX_QUADROS}` : ''}
            </p>
          </div>
          <div class="flex items-center gap-3">
            <button type="button" class="ico flex-none" aria-label={tocando ? 'Pause preview' : 'Play preview'} onclick={() => (tocando = !tocando)}>
              {#if tocando}<svg viewBox="0 0 20 20" aria-hidden="true"><path d="M7 4.5v11M13 4.5v11"/></svg>
              {:else}<svg viewBox="0 0 20 20" aria-hidden="true"><path d="M6.5 4.5l9 5.5-9 5.5z"/></svg>{/if}
            </button>
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div bind:this={caixaFaixa} class="trecho" class:arrastando={!!alca} onpointerdown={clicarFaixa} onpointermove={moverAlca} onpointerup={soltarAlca} onpointercancel={soltarAlca}>
              <canvas bind:this={faixa} class="block h-[44px] w-full rounded-[6px]" aria-hidden="true"></canvas>
              <span class="fora" style="left: 0; width: {bIni * 100}%" aria-hidden="true"></span>
              <span class="fora" style="right: 0; width: {(1 - bFim) * 100}%" aria-hidden="true"></span>
              <span class="janela" style="left: {bIni * 100}%; width: {(bFim - bIni) * 100}%" aria-hidden="true"></span>
              <span class="agulha" style="left: {((cabeca ?? quadro + 0.5) / n) * 100}%" aria-hidden="true"></span>
              {#each [['ini', 'First frame', aj.ini, bIni], ['fim', 'Last frame', aj.fim, bFim]] as [q, rot, v, pos]}
                <span class="alca {q}" class:ativa={alca === q} style="left: {pos * 100}%" role="slider" tabindex={enviando ? -1 : 0}
                      aria-label={rot} aria-valuemin="1" aria-valuemax={n} aria-valuenow={v + 1} aria-valuetext="Frame {v + 1}"
                      aria-disabled={enviando} onpointerdown={e => apertarAlca(e, q)} onkeydown={e => teclaAlca(e, q)}></span>
              {/each}
            </div>
          </div>
        </section>
      {/if}
    {/if}
  </div>
{/if}

<style>
  /* lugares do teclado: o GIF mais largo, as 5 imagens em seguida */
  /* A principal fica dentro da moldura preta da tela do teclado (camera.js), que passa 20% da largura dela
     de cada lado e 10% em cima e embaixo (o teclado de verdade: tela de 2,5 cm, bordas de 0,5 e 0,25 cm).
     Coluna vazia de .32fr (= 20% de 1.6fr) para as outras não ficarem sob a moldura; margem de 10% (da
     largura) em cima e embaixo da principal pelo mesmo motivo. As legendas saem do fluxo: assim a altura
     de cada item é só a miniatura, e as menores ficam no meio da altura da principal. */
  .lugares { display: grid; grid-template-columns: 1.6fr .32fr repeat(5, 1fr); gap: 16px; align-items: center; padding-bottom: 60px; }
  .lugares > li { position: relative; }
  .lugares > li:first-child { margin: calc(10% + 12px) 0; } /* + 12px de folga até o título e as legendas */
  .lugares > li:nth-child(2) { grid-column-start: 3; }
  .legenda { position: absolute; left: 0; right: 0; top: calc(100% + 8px); }
  .lugares > li:first-child .legenda { margin-top: calc(10% + 8px); }
  .galeria { display: grid; grid-template-columns: repeat(auto-fill, minmax(176px, 1fr)); gap: 20px 16px; }

  /* miniatura: o conteúdo real da tela, fundo preto como o visor */
  .thumb { position: relative; display: block; width: 100%; aspect-ratio: 240 / 135; border-radius: 6px; overflow: hidden; background: #000;
           box-shadow: 0 0 0 1px #cbd5e1; transition: box-shadow .2s var(--ease), transform .12s var(--ease); }
  .thumb img { display: block; width: 100%; height: 100%; object-fit: cover; image-rendering: pixelated; }
  button.thumb:hover:not(:disabled) { outline: 2px solid #020617; outline-offset: 0; }
  button.thumb:active:not(:disabled) { transform: scale(.98); }
  /* vazio: tela sem nada; não sabido: o mesmo fundo com "?" (sem tracejado, que parecia lugar para soltar arquivo) */
  .thumb.vazio, .thumb.incerto { background: #e2e8f0; box-shadow: none; display: grid; place-items: center; }
  .interroga { font-size: 20px; font-weight: 600; line-height: 1; color: #64748b; }
  .thumb.principal, button.thumb.principal:hover:not(:disabled) { outline: 2px solid #020617; outline-offset: 2px; }


  .btn { position: relative; display: inline-flex; align-items: center; justify-content: center; height: 40px; padding: 0 16px; border-radius: 8px; white-space: nowrap;
         border: 2px solid #64748b; background: #fff; color: #020617; font-size: 15px; font-weight: 600; transition: border-color .15s var(--ease), background .15s var(--ease); }
  .btn:hover:not(:disabled) { border-color: #020617; }
  .btn.pri { background: #020617; border-color: #020617; color: #f8fafc; }
  .btn.pri:hover:not(:disabled) { background: #1e293b; border-color: #1e293b; }
  .btn:active:not(:disabled) { transform: scale(.98); }
  /* única cor fora do slate na interface: o vermelho da ação que apaga a tela do teclado */
  .btn.danger { background: #dc2626; border-color: #dc2626; color: #fff; }
  .btn.danger:hover:not(:disabled) { background: #b91c1c; border-color: #b91c1c; }
  .btn.danger:disabled { color: #fff; background: #b91c1c; border-color: #b91c1c; }
  .aviso { display: flex; align-items: flex-start; gap: 12px; padding: 12px 12px 12px 16px; border-radius: 8px; border: 2px solid #020617; background: #fff; color: #020617; }
  .aviso.erro { border-color: #dc2626; }
  .fechar { width: 28px; height: 28px; margin: -2px 0; display: grid; place-items: center; border-radius: 6px; color: #475569; transition: background .15s var(--ease), color .15s var(--ease); }
  .fechar:hover { background: rgba(15,23,42,.07); color: #020617; }
  .fechar svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }

  /* lista do que volta depois da limpeza */
  .volta { border-top: 1px solid #e2e8f0; }
  .volta li { border-bottom: 1px solid #e2e8f0; }
  .mini { position: relative; width: 48px; aspect-ratio: 240 / 135; flex: none; border-radius: 4px; overflow: hidden; background: #000; box-shadow: 0 0 0 1px #cbd5e1; }
  .mini.sem { background: #e2e8f0; box-shadow: none; }
  .mini img { width: 100%; height: 100%; object-fit: cover; image-rendering: pixelated; }

  /* link de perigo: a mesma forma do .lnk, em vermelho e com a lixeira */
  .lnk.apagar { display: inline-flex; align-items: center; gap: 6px; color: #b91c1c; text-decoration-color: #fca5a5; }
  .lnk.apagar:hover:not(:disabled), .lnk.apagar[aria-expanded="true"] { text-decoration-color: #b91c1c; }
  .lnk.apagar svg { width: 16px; height: 16px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .lnk.apagar:disabled { color: #64748b; text-decoration-color: #cbd5e1; }
  .btn:disabled { cursor: default; color: #64748b; border-color: #cbd5e1; background: #fff; }
  .btn.pri:disabled { color: #f8fafc; background: #475569; border-color: #475569; }

  .lnk { font-size: 15px; font-weight: 600; color: #020617; text-decoration: underline; text-decoration-color: #94a3b8; text-underline-offset: 4px;
         padding: 8px 0; transition: text-decoration-color .15s var(--ease); }
  .lnk:hover:not(:disabled) { text-decoration-color: #020617; }
  .lnk:disabled { color: #64748b; cursor: default; }

  .nome { width: 100%; height: 28px; margin: -4px 0 -2px -8px; padding: 0 8px; border: 2px solid #020617; border-radius: 6px; background: #fff;
          font: inherit; font-size: 15px; font-weight: 600; color: #020617; }
  .nome:focus { outline: none; }

  .dots { width: 40px; height: 40px; display: grid; place-items: center; border-radius: 8px; color: #334155; transition: background .15s var(--ease), color .15s var(--ease); }
  .dots:hover:not(:disabled), .dots[aria-expanded="true"] { background: rgba(15,23,42,.07); color: #020617; }
  .dots svg { width: 16px; height: 16px; fill: currentColor; }

  .menu { position: absolute; right: 0; top: calc(100% + 4px); z-index: 30; min-width: 160px; padding: 4px; display: flex; flex-direction: column;
          background: #fff; border: 1px solid #e2e8f0; border-radius: 10px;
          box-shadow: 0 12px 32px -8px rgba(15,23,42,.18), 0 2px 6px -2px rgba(15,23,42,.08);
          opacity: 0; transform: translateY(-4px) scale(.98); transform-origin: top right; visibility: hidden; pointer-events: none;
          transition: opacity .16s var(--ease), transform .18s var(--ease), visibility 0s .18s; }
  .menu.open { opacity: 1; transform: none; visibility: visible; pointer-events: auto; transition: opacity .16s var(--ease), transform .18s var(--ease); }
  .menu:focus { outline: none; }
  .menu button { display: flex; align-items: center; gap: 8px; height: 36px; padding: 0 12px; border-radius: 6px; text-align: left; font-size: 15px; color: #020617; transition: background .12s var(--ease); }
  .menu button svg { width: 14px; height: 14px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .menu .perigo { color: #b91c1c; }
  .menu .perigo:hover, .menu .perigo:focus { background: #fef2f2; }
  .menu.kb .perigo:focus-visible { box-shadow: inset 0 0 0 2px #b91c1c; }
  .menu button:hover, .menu button:focus { background: #f1f5f9; outline: none; }
  .btn .imp { width: 16px; height: 16px; margin-right: 8px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .menu.kb button:focus-visible { box-shadow: inset 0 0 0 2px #020617; }

  /* editor */
  .editor { display: grid; grid-template-columns: minmax(0, 1fr) 320px; gap: 40px; }
  .palco { position: relative; min-height: 300px; aspect-ratio: 16 / 10; max-height: 52vh; border-radius: 12px; background: transparent; /* atrás fica a tela do teclado, com a moldura preta (camera.js) */
           overflow: hidden; cursor: grab; touch-action: none; }
  .palco.pegando { cursor: grabbing; }
  .palco:focus-visible { outline: 2px solid #020617; outline-offset: 2px; }

  .voltar, .ico { width: 40px; height: 40px; display: grid; place-items: center; border-radius: 8px; color: #020617; flex: none;
                  transition: background .15s var(--ease), border-color .15s var(--ease); }
  .voltar { margin-left: -10px; }
  .voltar:hover:not(:disabled) { background: rgba(15,23,42,.07); }
  .ico { border: 2px solid #64748b; background: #fff; }
  .ico:hover:not(:disabled) { border-color: #020617; }
  .ico:active:not(:disabled) { transform: scale(.96); }
  .voltar svg, .ico svg { width: 20px; height: 20px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .voltar:disabled, .ico:disabled { color: #94a3b8; border-color: #cbd5e1; }

  .linhas { border-top: 1px solid #e2e8f0; }
  .linha { display: grid; grid-template-columns: 76px minmax(0, 1fr); align-items: center; gap: 12px; padding: 10px 0; border-bottom: 1px solid #e2e8f0; min-height: 61px; }
  .rot { font-size: 15px; font-weight: 600; }

  .seg { position: relative; justify-self: start; display: inline-grid; grid-template-columns: repeat(var(--n), minmax(44px, auto)); height: 40px; border: 2px solid #020617; border-radius: 8px; overflow: hidden; background: #fff; }
  .seg .ind { position: absolute; top: 0; bottom: 0; left: 0; width: calc(100% / var(--n)); background: #020617; transition: transform .3s var(--spring); }
  .seg label { position: relative; display: flex; align-items: center; justify-content: center; padding: 0 12px; font-size: 15px; font-weight: 600; cursor: pointer; transition: color .2s var(--ease); }
  .seg[style*="--n: 2"] { grid-template-columns: repeat(2, 80px); }
  .seg label:has(:checked) { color: #fff; }
  .seg label:has(:disabled) { cursor: default; }
  .seg label:has(:focus-visible) { outline: 2px solid #020617; outline-offset: 2px; border-radius: 6px; z-index: 1; }

  .faixa { -webkit-appearance: none; appearance: none; width: 100%; height: 24px; background: transparent; cursor: pointer; margin: 0; }
  .faixa::-webkit-slider-runnable-track { height: 6px; border-radius: 3px; background: linear-gradient(to right, #020617 var(--p), rgba(100,116,139,.28) var(--p)); }
  .faixa::-webkit-slider-thumb { -webkit-appearance: none; width: 20px; height: 20px; margin-top: -7px; border-radius: 999px;
    background: #fff; border: 2px solid #020617; box-shadow: 0 1px 3px rgba(15,23,42,.2); transition: transform .2s var(--spring); }
  .faixa:active::-webkit-slider-thumb { transform: scale(1.15); }
  .faixa:focus-visible { outline: none; }
  .faixa:focus-visible::-webkit-slider-thumb { outline: 2px solid #020617; outline-offset: 2px; }

  .num { width: 76px; height: 40px; padding: 0 10px; border: 2px solid #64748b; border-radius: 8px; background: #fff; font: inherit; font-size: 15px; color: #020617; }
  .num:hover:not(:disabled) { border-color: #020617; }
  .num:focus { outline: none; border-color: #020617; box-shadow: 0 0 0 1px #020617; }

  .prog { height: 8px; border-radius: 4px; background: rgba(100,116,139,.22); overflow: hidden; }
  .prog > i { display: block; height: 100%; border-radius: 4px; background: #020617; transition: width .3s var(--ease); }

  /* faixa de quadros: o trecho mantido fica claro, o resto apagado; duas alças nas bordas do trecho */
  .trecho { position: relative; flex: 1; min-width: 0; height: 44px; user-select: none; -webkit-user-select: none; touch-action: none; cursor: pointer; }
  .trecho .fora { position: absolute; top: 0; bottom: 0; background: rgba(248,250,252,.8); pointer-events: none; }
  .trecho .janela { position: absolute; top: 0; bottom: 0; box-shadow: inset 0 0 0 2px #020617; border-radius: 6px; pointer-events: none; }
  .trecho .agulha { position: absolute; top: -4px; bottom: -4px; width: 2px; margin-left: -1px; background: #f8fafc; box-shadow: 0 0 0 1px #020617; border-radius: 1px; pointer-events: none; }
  .alca { position: absolute; top: -6px; bottom: -6px; width: 14px; margin-left: -7px; border-radius: 5px; background: #fff; border: 2px solid #020617;
          cursor: ew-resize; transition: transform .15s var(--ease); }
  .alca::after { content: ''; position: absolute; left: 50%; top: 50%; width: 2px; height: 14px; margin: -7px 0 0 -1px; border-radius: 1px; background: #64748b; }
  .alca:hover, .alca.ativa { transform: scaleY(1.06); }
  .trecho:not(.arrastando) .alca { transition: left .16s var(--ease), transform .15s var(--ease); }
  .trecho:not(.arrastando) .fora, .trecho:not(.arrastando) .janela { transition: left .16s var(--ease), right .16s var(--ease), width .16s var(--ease); }
  .alca:focus-visible { outline: 2px solid #020617; outline-offset: 2px; }
  .alca[aria-disabled="true"] { cursor: default; border-color: #94a3b8; }
  .palco { user-select: none; -webkit-user-select: none; }

  @media (max-width: 1100px) {
    .editor { grid-template-columns: 1fr; }
    .lugares { grid-template-columns: repeat(3, 1fr); row-gap: 56px; }
    .lugares > li:nth-child(2) { grid-column-start: auto; }
  }
</style>
