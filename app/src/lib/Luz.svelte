<script>
  // Lighting section: choose and adjust the light of the keys (cmd 7) and of the side strip (cmd 8), including music
  // with the PC's sound, watching the result on the drawing.
  import { onMount } from 'svelte';
  import { S, A, L, ack, mudarLuz, mudarOpcao, lerMusica, mudarSaidaMusica, lerAnim, alvoKnob, aoEvento } from './k86.svelte.js';
  import { criarDesenho } from './desenho.js';
  import { A as AJ, salvar as salvarAjustes } from './ajustes.svelte.js';
  import { EFEITOS, LATERAIS, ESTILOS, CORES, paraLed, efeitoDe, lateralDe, corDe, velTela, velBruta, cena, cenaLateral, nomeRgb, hueRgb } from './luz.js';
  import Ack from './Ack.svelte';
  import Pick from './Pick.svelte';
  import Mini from './Mini.svelte';
  import Pintura from './Pintura.svelte';
  import { abrir, surgir, voltar } from './movimento.js';
  import tela from './tela.gif';

  let { irPara, ativa = false } = $props();

  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const off = $derived(S.conn === 'off');

  let aba = $state('keys');          // 'keys' | 'side'
  let galeria;                       // slides back when leaving the editor (like the Screen gallery)
  let editor = $state(null);         // null | { tipo: 'desenho', n } | { tipo: 'anim' }: separate editors

  // ---------- what is on the keyboard now ----------
  const luz = $derived(S.luz);
  const lat = $derived(S.lateral);
  const ef = $derived(efeitoDe(luz.modo));
  // "Off" in the grid = brightness 0; the effect settings disappear until an effect is chosen again
  const apagada = $derived(luz.brilho === 0);
  const efTela = $derived(apagada ? null : ef);
  let memBrilho = 4;
  $effect(() => { if (luz.brilho > 0) memBrilho = Math.min(4, luz.brilho); });
  const latEf = $derived(lateralDe(lat.modo));
  const cor = $derived(corDe(luz));
  const latCor = $derived(corDe(lat, true));
  const vel = $derived(velTela(luz.vel));
  const dir = $derived(luz.opcao >> 4);
  const desenhoN = $derived((luz.opcao >> 4) & 3);
  const estilo = $derived(Math.min(2, luz.opcao >> 4));
  // music and screen color turn the side strip off (PROTOCOL.md §5)
  const lateralApagada = $derived([20, 21, 22].includes(luz.modo));
  const NOMES_FORA = { 21: 'Screen color', 23: 'Train', 24: 'Fireworks' };

  // the last color used in a regular effect, to go back to it when leaving Music, drawing or animation
  let memCor = { opcao: 7, rgb: [255, 255, 255] };
  $effect(() => { if (ef && !ef.musica && !ef.custom) memCor = { opcao: luz.opcao & 15, rgb: [...luz.rgb] }; });
  // Custom: which of the 4 (drawing 1–3 = 0–2, animation = 3) is on the keyboard, or was the last used
  let memDesenho = $state(0), memCustom = $state(0);
  $effect(() => { if (luz.modo === 13) { memDesenho = desenhoN; memCustom = desenhoN; } if (luz.modo === 66) memCustom = 3; });
  const customAgora = $derived(luz.modo === 66 ? 3 : luz.modo === 13 ? desenhoN : null);

  // ---------- simulation: the same scene on the large drawing and on the thumbnails ----------
  let toques = [];
  const barrasDemo = t => Array.from({ length: 32 }, (_, i) => Math.max(0, Math.round(3 + 2.6 * Math.sin(i * .55 + t * 3) * Math.sin(t * 1.3 + i * .2))));
  function cfgPrincipal(extra = {}) {
    return { m: luz.modo, vel, dir, rgb: cor, brilho: luz.brilho, desenho: L.desenhos[desenhoN], anim: L.anim, get barras() { return L.barras; }, ...extra };
  }
  const cenaAgora = $derived(cena(cfgPrincipal(), () => toques));
  const cenaLatAgora = $derived(cenaLateral({ m: lateralApagada ? 0 : lat.modo, vel: Math.min(4, lat.vel), dir: lat.opcao >> 4, rgb: latCor, brilho: lat.brilho }));

  // thumbnail of each effect: with the current color when the effect accepts a color
  // on the thumbnail the color goes at full tone (brightness is left out): gray B4B4B4 shows as lit white
  const cheia = c => { const m = Math.max(...c); return m ? c.map(v => Math.round(v * 255 / m)) : c; };
  const corMini = $derived(cor ? cheia(cor) : null);
  function miniDe(e) {
    if (e.desligado) return tq => cena({ m: 1, rgb: null, brilho: 0 }, tq);
    if (e.custom) return tq => cena(memCustom === 3 ? { m: 66, anim: L.anim, brilho: 4 } : { m: 13, desenho: L.desenhos[memCustom], brilho: 4 }, tq);
    return tq => {
      const cfg = { m: e.m, vel: 2, dir: 0, rgb: e.cor ? corMini : null, brilho: 4, desenho: L.desenhos[memDesenho] };
      if (e.musica) { let t0 = 0; Object.defineProperty(cfg, 'barras', { get: () => barrasDemo(t0) }); const f = cena(cfg, tq); return (k, t) => { t0 = t; return f(k, t); }; }
      return cena(cfg, tq);
    };
  }
  const miniLat = e => cenaLateral({ m: e.m, vel: 2, dir: 0, rgb: e.cor && latCor ? cheia(latCor) : null, brilho: 4 });

  // ---------- large drawing ----------
  let svg, caixa, d = $state.raw();
  onMount(() => {
    d = criarDesenho({
      svg, spill: document.createElement('canvas'), app: caixa, tela, abrirTela: () => irPara('tela'),
      ler: () => ({ off: S.conn === 'off', ledoff: S.ledoff, win: S.win, wasd: S.wasd, caps: S.caps, efeito: 'Fixo', rgb: [0, 0, 0], brilho: 4 }),
      viva: {
        cor: () => cenaAgora,
        lateral: () => cenaLatAgora,
        toque: k => { toques = [...toques.slice(-11), { ...k, t0: performance.now() / 1000 }]; },
      },
    });
    if (S.conn !== 'off') d.ligar();
    lerMusica(); lerAnim();
    // knob as on Home: turns and sinks with the physical knob
    const sair = aoEvento(ev => {
      if (ev.t !== 'knob') return;
      if (ev.n === 2) d.apertar(); else d.girar(ev.n === 1 ? 1 : -1);
    });
    return () => { sair(); d.destruir(); };
  });
  // outside Lighting the drawing does not animate
  $effect(() => { d?.pausar(!ativa); });
  // ... and shows on the scale the volume of what it controls
  const alvoK = $derived(alvoKnob());
  $effect(() => { const v = { vol: alvoK.vol, mudo: alvoK.mudo, nome: alvoK.nome }; S.conn; d?.volume(v); });
  $effect(() => { S.conn; S.ledoff; S.win; S.wasd; S.caps; cenaAgora; cenaLatAgora; d?.pintar(); });

  // ---------- changes ----------
  function escolherEfeito(e) {
    const q = quebraSinc(e, null);
    if (q) return avisarSinc(`Keys: ${e.nome}`, q, () => escolherEfeito(e));
    aplicarEfeito(e);
    // with the effect synced, the side strip goes along (the $effect below does that when it sees the new mode)
  }
  function aplicarEfeito(e) {
    if (e.desligado) { if (!apagada) mudarLuz('luz', { brilho: 0 }, 'luzEfeito'); return; }
    if (e === ef) {
      if (apagada) mudarLuz('luz', { brilho: memBrilho }, 'luzEfeito');
      return;
    }
    const brilho = luz.brilho || memBrilho;
    let novo;
    if (e.custom) return escolherCustom(memCustom === 3 && !L.anim ? memDesenho : memCustom);
    if (e.musica) {
      const rgb = cor ? paraLed(cor) : memCor.rgb;   // cor is on the screen scale; memCor, on the LED scale
      novo = { modo: 20, opcao: cor ? 4 : 0, rgb: [...rgb], brilho };
    } else {
      const comum = ef && !ef.musica && !ef.custom;
      const base = comum ? { opcao: luz.opcao & 15, rgb: luz.rgb } : memCor;
      novo = { modo: e.m, opcao: base.opcao, rgb: [...base.rgb], brilho, vel: luz.modo === 66 ? velBruta(2) : luz.vel };
    }
    mudarLuz('luz', novo, 'luzEfeito');
  }

  // Custom: drawing n (0–2) in mode 13, or the saved animation (3), resent in full
  function escolherCustom(n) {
    if (n === customAgora && !apagada) return;
    if (sinc) return avisarSinc(`Keys: ${n === 3 ? 'Animation' : `Drawing ${n + 1}`}`, 'off', () => escolherCustom(n));
    // the keyboard keeps the frames when switching modes (tested on 2026-12-04): just go back to mode 66, without resending
    if (n === 3) {
      if (L.anim) mudarLuz('luz', { modo: 66, vel: 4, brilho: 4, opcao: 0, rgb: [0, 0, 0] }, 'luzCustom');
      else editor = { tipo: 'anim' };
      return;
    }
    mudarLuz('luz', { modo: 13, opcao: n << 4, rgb: [0, 0xC8, 0xC8], brilho: luz.brilho || memBrilho }, 'luzCustom');
  }

  // color: factory swatch (nibble) for the regular light; RGB for music and the side strip, always converted for the LED
  const led = c => (Array.isArray(c) ? paraLed(c) : [...c.led]);
  function escolherCor(c, qual = 'luz', doSinc = false) {
    if (qual === 'side') {
      // choosing another color on the side strip unlinks it from the keys' color: warn first
      if (!doSinc && sinc) return avisarSinc('Side strip: another color', 'off', () => escolherCor(c, qual));
      const campos = c === null ? { opcao: (lat.opcao & 0xF0) | 8 } : { opcao: (lat.opcao & 0xF0) | 7, rgb: led(c) };
      return mudarLuz('lateral', campos, 'latCor');
    }
    if (ef?.musica) {
      const campos = c === null ? { opcao: estilo << 4 } : { opcao: (estilo << 4) | 4, rgb: led(c) };
      return mudarLuz('luz', campos, 'luzCor');
    }
    const alto = luz.opcao & 0xF0;
    let campos;
    if (c === null) campos = { opcao: alto | 8 };
    else if (Array.isArray(c)) campos = { opcao: alto | 7, rgb: led(c) };
    else if (c.nibble !== null) campos = { opcao: alto | c.nibble };
    else campos = { opcao: alto | 7, rgb: led(c) };
    mudarLuz('luz', campos, 'luzCor');
  }

  const igual = (a, b) => a && b && a[0] === b[0] && a[1] === b[1] && a[2] === b[2];
  // which swatch is chosen: index in CORES, 'multi' or 'custom'
  function amostraAtual(l, c, lateral) {
    if (c === null) return 'multi';
    const t = l.opcao & 15;
    if (!lateral && !efeitoDe(l.modo)?.musica && t < 7) return t;
    const i = CORES.findIndex(x => igual(x.rgb, c));
    if (i >= 0) return i;
    const j = AJ.cores.findIndex(x => perto(x, c));
    return j >= 0 ? `s${j}` : 'custom';
  }
  const amostra = $derived(amostraAtual(luz, cor, false));
  const latAmostra = $derived(amostraAtual(lat, latCor, true));

  // side strip with the same color as the keys: only when the keys have one color (regular effect with color, lit)
  // the round trip through the LED (gamma) rounds some values, so compare with some tolerance
  const perto = (a, b) => a.every((v, i) => Math.abs(v - b[i]) <= 4);
  const corTeclas = $derived(efTela?.cor ? cor : undefined);
  const latIgual = $derived(corTeclas === null ? latCor === null : !!(corTeclas && latCor && perto(corTeclas, latCor)));

  // ---------- sync the side strip with the keys ----------
  // level: 'off' | 'cor' (color only) | 'tudo' (color and effect). The keys lead; saved on this machine only.
  // Color: only with one color on the keys (regular effect with color; Music turns the side strip off) and an effect with color on the side strip.
  // Effect: the pair with the same name on the other light (Off, Static, Breathing, Neon, Wave, Snake); with no pair, it does not sync.
  const teclasSincam = e => !!e && !e.desligado && !e.custom && !e.musica && !!e.cor;
  const parLateral = e => (e ? LATERAIS.find(x => x.nome === e.nome) : undefined);
  const parTeclas = e => EFEITOS.find(x => x.nome === e.nome);
  const efTeclas = $derived(apagada ? EFEITOS[0] : ef);
  const podeSinc = $derived(teclasSincam(efTela) && !!latEf?.cor);
  const podeTudo = $derived(!!parLateral(efTeclas));

  const NIVEIS = { '0': 'off', '1': 'cor', '2': 'tudo' };
  let nivel = $state((() => { try { return NIVEIS[localStorage.getItem('k86.latSinc')] ?? 'off'; } catch { return 'off'; } })());
  const sinc = $derived(nivel !== 'off');
  function mudarNivel(v) {
    nivel = v;
    try { localStorage.setItem('k86.latSinc', { off: '0', cor: '1', tudo: '2' }[v]); } catch {}
    ultimoSinc = null; ultimoModo = null; ultimaVel = null;
  }
  const opSinc = $derived([
    ['off', { label: 'Off' }],
    ['cor', { label: 'Color', fixa: nivel !== 'cor' && !podeSinc }],
    ['tudo', { label: 'Color, effect and speed', fixa: nivel !== 'tudo' && !podeTudo }],
  ]);

  // switching to something that does not sync asks first. Returns the level that remains, or null if nothing breaks.
  function quebraSinc(eTeclas, eLat) {
    if (!sinc) return null;
    if (eTeclas) {
      if (eTeclas === ef && !apagada) return null;
      if (nivel === 'tudo') return parLateral(eTeclas) ? null : teclasSincam(eTeclas) ? 'cor' : 'off';
      return teclasSincam(eTeclas) ? null : 'off';
    }
    if (nivel === 'tudo') return null;     // every side strip effect has a pair on the keys: the keys go along
    return eLat.cor ? null : 'off';
  }
  let aviso = $state(null);   // null | { troca, fica, seguir }
  function avisarSinc(troca, fica, seguir) { aviso = { troca, fica, seguir }; }
  // if the mode changes another way (Fn on the keyboard, another choice), the pending warning no longer applies
  $effect(() => { luz.modo; lat.modo; aviso = null; });
  function confirmarAviso() { const { seguir, fica } = aviso; aviso = null; mudarNivel(fica); seguir(); }

  // color: copies once per change of the keys (or of the side strip effect), not on every read:
  // if the write fails and the side strip reverts, it does not keep retrying in a loop
  let ultimoSinc = null, ultimoModo = null, ultimaVel = null;
  $effect(() => {
    if (!sinc || corTeclas === undefined || !latEf?.cor || lateralApagada) return;
    const chave = JSON.stringify([corTeclas, lat.modo]);
    if (chave === ultimoSinc) return;
    ultimoSinc = chave;
    if (!latIgual) escolherCor(corTeclas, 'side', true);
  });
  // effect: when the keys' effect changes, the side strip goes to its pair
  $effect(() => {
    if (nivel !== 'tudo') return;
    const par = parLateral(efTeclas);
    if (!par || efTeclas.nome === ultimoModo) return;
    ultimoModo = efTeclas.nome;
    if (par.m !== lat.modo) aplicarEfeitoLateral(par);
  });
  // speed (at level 'tudo'): both on the screen scale, 0 = slow and 4 = fast; only when both effects have speed
  $effect(() => {
    if (nivel !== 'tudo' || !efTela?.vel || !latEf?.vel || lateralApagada) return;
    const chave = JSON.stringify([vel, lat.modo, efTeclas.nome]);
    if (chave === ultimaVel) return;
    ultimaVel = chave;
    if (Math.min(4, lat.vel) !== vel) mudarLuz('lateral', { vel }, 'latVel');
  });
  function mudarVelLateral(v) {
    mudarLuz('lateral', { vel: v }, 'latVel');
    if (nivel === 'tudo' && efTela?.vel) mudarLuz('luz', { vel: velBruta(v) }, 'luzVel');
  }

  function escolherEfeitoLateral(e) {
    if (e.m === lat.modo) return;
    const q = quebraSinc(null, e);
    if (q) return avisarSinc(`Side strip: ${e.nome}`, q, () => escolherEfeitoLateral(e));
    aplicarEfeitoLateral(e);
    // synced effect: the keys go to the pair (and the $effect above does not move it back, it already matches)
    if (nivel === 'tudo') { const p = parTeclas(e); ultimoModo = p.nome; if (p !== efTeclas) aplicarEfeito(p); }
  }
  function aplicarEfeitoLateral(e) {
    // brightness 0 turns the side strip off; 1 to 4 look almost the same (PROTOCOL.md §5), so it stays at 4
    const campos = { modo: e.m, brilho: lat.brilho || 4 };
    if (e.m === 5) campos.opcao = lat.opcao & 15;      // on snake, a high nibble of 1 turns the side strip off
    if (e.m === 3) campos.opcao = 8;                   // neon: the official app writes multicolor
    else if ((lat.opcao & 15) < 7) campos.opcao = 7;   // a palette color from Fn + V becomes RGB
    mudarLuz('lateral', campos, 'latEfeito');
  }

  // ---------- choice grid: arrows move and choose, like a radio group ----------
  // selector: when each option sits inside a card, finds the siblings across the whole group
  function setas(e, lista, i, cols, escolher, seletor = null) {
    // no fixed number: counts how many fit on the first row of the grid
    if (!cols) { const f = [...e.currentTarget.parentElement.children]; cols = f.filter(x => x.offsetTop === f[0].offsetTop).length; }
    const passo = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: cols, ArrowUp: -cols }[e.key];
    let j = passo !== undefined ? i + passo : e.key === 'Home' ? 0 : e.key === 'End' ? lista.length - 1 : -1;
    if (j < 0 || j >= lista.length || j === i) { if (passo !== undefined || e.key === 'Home' || e.key === 'End') e.preventDefault(); return; }
    e.preventDefault();
    (seletor ? e.currentTarget.closest('[role="radiogroup"]').querySelectorAll(seletor)[j] : e.currentTarget.parentElement.children[j]).focus();
    escolher(lista[j]);
  }
  const selEfeito = $derived(apagada ? 0 : EFEITOS.indexOf(ef));
  const selLateral = $derived(LATERAIS.findIndex(e => e.m === lat.modo));

  // ---------- free color ----------
  let livre = $state(null); // null | { qual, h, s }
  function abrirLivre(qual, c) {
    const [r, g, b] = c ?? [255, 255, 255];
    const max = Math.max(r, g, b), min = Math.min(r, g, b), dl = max - min;
    let h = 0;
    if (dl) h = max === r ? ((g - b) / dl) % 6 : max === g ? (b - r) / dl + 2 : (r - g) / dl + 4;
    livre = { qual, h: Math.round((h * 60 + 360) % 360), s: max ? Math.round(dl / max * 100) : 0 };
  }
  const rgbLivre = $derived(livre ? hsv(livre.h, livre.s) : null);
  function hsv(h, s) {
    const [r, g, b] = hueRgb(h), k = s / 100;
    return [r, g, b].map(v => Math.round(255 - (255 - v) * k));
  }
  function aplicarLivre() { if (livre) escolherCor(rgbLivre, livre.qual); }

  // saved free colors (this PC only): appear after the "+", with a lock; they apply to the keys and the side strip
  const MAX_SALVAS = 8;
  // white lock on a dark color, dark on a light color
  const escura = ([r, g, b]) => 0.299 * r + 0.587 * g + 0.114 * b < 140;
  const salvaIdx = $derived(rgbLivre ? AJ.cores.findIndex(x => perto(x, rgbLivre)) : -1);
  function alternarSalva() {
    if (salvaIdx >= 0) AJ.cores = AJ.cores.filter((_, i) => i !== salvaIdx);
    else if (AJ.cores.length < MAX_SALVAS) AJ.cores = [...AJ.cores, rgbLivre];
    salvarAjustes();
  }

  // ---------- music: where the sound comes from ----------
  const opSaidas = $derived([['', { label: 'Windows default output' }], ...A.saidas.map(s => [s.id, { label: s.nome }])]);

  // badge next to the name: what is different about the effect
  const SELOS = {
    reage: { dica: 'Reacts to key presses', svg: '<rect x="3.5" y="7" width="9" height="6.5" rx="1.5"/><path d="M8 4.5V2M4.8 5.2L3.6 4M11.2 5.2L12.4 4"/>' },
    musica: { dica: 'Reacts to PC sound', svg: '<path d="M6 12V3.5l6.5-1.3V10.5"/><circle cx="4.5" cy="12" r="1.8"/><circle cx="11" cy="10.5" r="1.8"/>' },
    custom: { dica: 'Painted by you', svg: '<rect x="2.5" y="2.5" width="4.5" height="4.5" rx="1" style="fill: currentColor"/><rect x="9" y="2.5" width="4.5" height="4.5" rx="1"/><rect x="2.5" y="9" width="4.5" height="4.5" rx="1"/><rect x="9" y="9" width="4.5" height="4.5" rx="1"/>' },
    proprias: { dica: 'Uses its own colors', svg: '<circle class="c1" cx="4.5" cy="9.5" r="2.2"/><circle class="c2" cx="8" cy="5.5" r="2.2"/><circle class="c3" cx="11.5" cy="9.5" r="2.2"/>' },
  };
  const seloDe = e => e.reage ? SELOS.reage : e.musica ? SELOS.musica : e.custom ? SELOS.custom
                    : !e.cor && !e.desligado && e.m !== 0 ? SELOS.proprias : null; // m 0 = side strip Off
</script>

<div class="reveal" class:on={off}><div>
  <h1 class="text-[20px] font-semibold">Lighting</h1>
  <p class="mt-6 text-[20px] font-semibold">K86 not found</p>
  <p class="mt-2 max-w-[520px] text-[15px] text-slate-700">Connect the USB cable, or turn on the 2.4G receiver or Bluetooth. This screen comes back on its own once the keyboard responds.</p>
</div></div>

<div bind:this={caixa} class="flex flex-col gap-5" class:hidden={off}>
  {#if editor}
    <div in:surgir><Pintura tipo={editor.tipo} inicio={editor.n ?? 0} aoSair={() => { editor = null; lerAnim(); requestAnimationFrame(() => voltar(galeria)); }} /></div>
  {/if}

  <div bind:this={galeria} class="flex flex-col gap-5" class:hidden={editor}>
    <div class="flex items-center justify-between gap-6">
      <h1 class="text-[20px] font-semibold">Lighting</h1>
      <div class="flex items-center gap-3">
      <span id="sincTit" class="text-[15px] font-semibold">Sync side strip</span>
      <div class="flex-none"><Pick id="sinc" opcoes={opSinc} valor={nivel} rotuloId="sincTit" dicaId="sincDica" aoEscolher={mudarNivel} /></div>
      <span id="sincDica" class="sr-only">The side strip follows the keys. Options that the current effects can’t sync are unavailable.</span>
      <div class="seg" style="--n: 2" role="tablist" aria-label="Which light">
        <span class="ind" style="transform: translateX({aba === 'side' ? 100 : 0}%)" aria-hidden="true"></span>
        <button type="button" role="tab" id="tab-keys" aria-selected={aba === 'keys'} aria-controls="painel" onclick={() => (aba = 'keys')}>Keys</button>
        <button type="button" role="tab" id="tab-side" aria-selected={aba === 'side'} aria-controls="painel" onclick={() => (aba = 'side')}>Side strip</button>
      </div>
      </div>
    </div>

    {#if aviso}
      <div class="flex items-center justify-between gap-6 border-y border-slate-200 py-3" role="alert" transition:abrir>
        <span class="text-[15px]"><b class="font-semibold">{aviso.troca}</b>
          {#if aviso.fica === 'cor'}has no match on the other light. The side strip keeps its effect and only the color stays in sync.
          {:else}turns off Sync side strip. The side strip keeps what it has now.{/if}</span>
        <span class="flex flex-none gap-2">
          <button type="button" class="btn" onclick={() => (aviso = null)}>Cancel</button>
          <button type="button" class="btn escuro" onclick={confirmarAviso}>{aviso.fica === 'cor' ? 'Change, sync color only' : 'Change and stop syncing'}</button>
        </span>
      </div>
    {/if}

    {#if S.ledoff}
      <div class="flex items-center justify-between gap-6 border-y border-slate-200 py-3" transition:abrir>
        <span class="flex items-center gap-3 text-[15px]">
          <svg class="ni text-slate-600" viewBox="0 0 20 20" aria-hidden="true"><path d="M7 14.5h6M8 17.5h4M10 2.5a5 5 0 0 0-3 9c.6.5 1 1.2 1 2v1h4v-1c0-.8.4-1.5 1-2a5 5 0 0 0-3-9z"/><path d="M2.5 2.5l15 15"/></svg>
          <span>All lights are off. Changes here show once they’re back on.</span>
        </span>
        <button type="button" class="btn com-ack" onclick={() => mudarOpcao('ledoff', false)}>
          Turn lights on<span class="btn-ack"><Ack a={ack.ledoff} /></span>
        </button>
      </div>
    {/if}

    <div class="flex justify-center">
      <svg bind:this={svg} class="kb-luz block w-full" role="img"
           aria-label="K86 preview: keys {apagada ? 'off' : `on ${ef?.nome ?? NOMES_FORA[luz.modo] ?? 'another effect'}`}, side strip {lateralApagada || lat.modo === 0 ? 'off' : latEf?.nome ?? 'on'}"></svg>
    </div>

    <div id="painel" role="tabpanel" aria-labelledby={aba === 'keys' ? 'tab-keys' : 'tab-side'} class="painel">
      {#if aba === 'keys'}
        <!-- key light effects -->
        <section aria-labelledby="efTit" class="min-w-0">
          <div class="mb-3 flex items-center gap-2">
            <h2 id="efTit" class="text-[15px] font-semibold">Effect</h2>
            <Ack a={ack.luzEfeito} />
            {#if !ef && !apagada}<span class="text-[13px] text-slate-600">Now on {NOMES_FORA[luz.modo] ?? `mode ${luz.modo}`}</span>{/if}
          </div>
          <div class="grade" role="radiogroup" aria-labelledby="efTit">
            {#each EFEITOS as e, i (e.m)}
              {@const on = i === selEfeito}
              {@const selo = seloDe(e)}
              <button type="button" class="ef" role="radio" aria-checked={on} tabindex={on || (selEfeito < 0 && i === 0) ? 0 : -1}
                      onclick={() => escolherEfeito(e)} onkeydown={ev => setas(ev, EFEITOS, i, null, escolherEfeito)}>
                <span class="mini"><Mini cor={miniDe(e)} reage={e.reage} rodar={ativa && !editor} /></span>
                <span class="nome">{e.nome}{#if selo}<span class="sr-only">, {selo.dica.toLowerCase()}</span>
                  <span class="selo" title={selo.dica} aria-hidden="true"><svg viewBox="0 0 16 16">{@html selo.svg}</svg></span>{/if}</span>
              </button>
            {/each}
          </div>
        </section>

        <!-- settings of the chosen effect -->
        <section aria-label="{apagada ? 'Off' : efTela?.nome ?? 'Effect'} settings" class="ajustes">
          {#if apagada}<p class="nota">The keys are off. Pick an effect to turn them back on. The side strip keeps its own light.</p>{/if}
          {#if efTela?.musica}
            <div class="linha">
              <span id="stTit" class="rot">Style</span>
              <div class="flex items-center gap-2">
                <div class="seg" style="--n: 3" role="radiogroup" aria-labelledby="stTit">
                  <span class="ind" style="transform: translateX({estilo * 100}%)" aria-hidden="true"></span>
                  {#each ESTILOS as nome, i}
                    <label><input type="radio" name="estilo" class="sr-only" checked={estilo === i}
                                  onchange={() => mudarLuz('luz', { opcao: (i << 4) | (luz.opcao & 15) }, 'luzEstilo')}>{nome}</label>
                  {/each}
                </div>
                <Ack a={ack.luzEstilo} />
              </div>
            </div>
            {#if estilo === 2}<p class="nota">Crossed lights only the left side of the keyboard.</p>{/if}
          {/if}

          {#if efTela?.custom}
            <!-- cards: large thumbnail, name and the Edit of each one (2 × 2) -->
            <div class="flex items-center gap-2 pt-4">
              <h2 id="csTit" class="text-[15px] font-semibold">Custom lighting</h2>
              <Ack a={ack.luzCustom} />
            </div>
            <div class="cartoes" role="radiogroup" aria-labelledby="csTit">
              {#each [0, 1, 2, 3] as n}
                {@const on = customAgora === n}
                {@const nome = n < 3 ? `Drawing ${n + 1}` : 'Animation'}
                <div class="cartao" class:on>
                  <button type="button" class="escolha" role="radio" aria-checked={on} tabindex={on || (customAgora === null && n === 0) ? 0 : -1}
                          onclick={() => escolherCustom(n)} onkeydown={ev => setas(ev, [0, 1, 2, 3], n, 2, escolherCustom, '.escolha')}>
                    <span class="mini">
                      {#if n < 3 && L.desenhos[n]}<Mini cor={tq => cena({ m: 13, desenho: L.desenhos[n], brilho: 4 }, tq)} rodar={false} />
                      {:else if n === 3 && L.anim}<Mini cor={tq => cena({ m: 66, anim: L.anim, brilho: 4 }, tq)} rodar={ativa && !editor} />
                      {:else if L.lendoDesenho === n}<span class="vazio" aria-hidden="true"><svg class="girando" viewBox="0 0 16 16"><circle cx="8" cy="8" r="6"/></svg></span>
                      {:else}<span class="vazio" aria-hidden="true">{n < 3 ? '?' : '+'}</span>{/if}
                    </span>
                    <span class="nome">{nome}</span>
                    {#if n === 3 && L.anim}<span class="detalhe">{L.anim.quadros.length} frames · {(L.anim.pausa / 100).toFixed(2)} s</span>{/if}
                    {#if on}<span class="detalhe">Shown on the keyboard</span>{/if}
                  </button>
                  <button type="button" class="editar" aria-label="{n === 3 && !L.anim ? 'Make an animation' : `Edit ${nome.toLowerCase()}`}"
                          onclick={() => (editor = n === 3 ? { tipo: 'anim' } : { tipo: 'desenho', n })}>{n === 3 && !L.anim ? 'Make…' : 'Edit…'}</button>
                </div>
              {/each}
            </div>
            <p class="nota" role="status" aria-live="polite">
              {#if L.animEnvio}<span class="font-semibold text-slate-950">Sending the animation: frame {Math.min(L.animEnvio.feito + 1, L.animEnvio.total)} of {L.animEnvio.total}.</span> The keyboard doesn’t respond until it’s done.
              {:else if customAgora === 3}{#if !L.anim}The keyboard is playing an animation this app didn’t save.{/if}
              {:else if L.lendoDesenho !== null}<span class="font-semibold text-slate-950">Reading drawing {L.lendoDesenho + 1} from the keyboard.</span> The keyboard pauses for about a second, only this first time.
              {:else}A drawing appears here once you’ve used it, since the keyboard only sends back the one it’s showing.{/if}
            </p>
          {/if}

          {#if efTela?.cor}
            <div class="linha items-start">
              <span id="corTit" class="rot pt-1">Color</span>
              <div class="flex items-start gap-2">
                <div class="amostras" role="radiogroup" aria-labelledby="corTit">
                  {#each CORES as c, i}
                    <button type="button" class="am" role="radio" aria-checked={amostra === i} aria-label={c.nome} title={c.nome}
                            style="--c: rgb({c.rgb.join(',')})" onclick={() => escolherCor(c)}></button>
                  {/each}
                  <button type="button" class="am multi" role="radio" aria-checked={amostra === 'multi'} aria-label="Multicolor" title="Multicolor"
                          onclick={() => escolherCor(null)}></button>
                  <button type="button" class="am livre" role="radio" aria-checked={amostra === 'custom'}
                          aria-label={amostra === 'custom' ? `Custom: ${nomeRgb(cor)}` : 'Custom color'} title="Custom color"
                          style={amostra === 'custom' ? `--c: rgb(${cor.join(',')})` : ''}
                          onclick={() => (livre?.qual === 'luz' ? (livre = null) : abrirLivre('luz', cor))}>
                    {#if amostra !== 'custom'}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3.5v9M3.5 8h9"/></svg>{/if}
                  </button>
                  {@render salvas(amostra, 'luz')}
                </div>
                <span class="pt-1.5"><Ack a={ack.luzCor} /></span>
              </div>
            </div>
            {#if livre?.qual === 'luz'}{@render corLivre()}{/if}
          {:else if efTela && !ef.custom}
            <div class="linha"><span class="rot">Color</span><span class="text-[15px] text-slate-700">This effect picks its own colors.</span></div>
          {/if}

          {#if efTela?.vel}
            {@render faixa('velTit', 'Speed', vel, v => mudarLuz('luz', { vel: velBruta(v) }, 'luzVel'), ack.luzVel, `${vel + 1}`, ['Slow', 'Fast'])}
          {/if}

          {#if efTela && luz.modo !== 66}
            <!-- 1 to 4: 0 turns the keys off, and turning off is the Off effect in the grid -->
            {@render faixa('brTit', 'Brightness', Math.max(1, Math.min(4, luz.brilho)), v => mudarLuz('luz', { brilho: v }, 'luzBrilho'), ack.luzBrilho,
                           `${Math.max(1, Math.min(4, luz.brilho))}`, 'sol', 1)}
          {/if}

          {#if efTela?.dir}
            {@render direcoes('dirTit', ef.dir, ef.m, dir, v => mudarLuz('luz', { opcao: (v << 4) | (luz.opcao & 15) }, 'luzDir'), ack.luzDir)}
          {/if}

          {#if efTela?.musica}
            <div class="linha">
              <span id="somTit" class="rot">Sound</span>
              <Pick id="som" opcoes={opSaidas} valor={L.musica.saida ?? ''} rotuloId="somTit" dicaId="somDica"
                    aoEscolher={v => mudarSaidaMusica(v || null)} />
            </div>
            <p id="somDica" class="nota">Follows what plays on this output. Works only while the app is open, and the side strip stays off.</p>
          {:else if efTela?.reage}
            <p class="nota">{luz.modo === 19 ? 'Keys go dark as you type, then light up again.' : 'Lights up as you type.'}</p>
          {/if}
        </section>
      {:else}
        <!-- side strip -->
        <section aria-labelledby="latTit" class="min-w-0">
          <div class="mb-3 flex items-center gap-2">
            <h2 id="latTit" class="text-[15px] font-semibold">Effect</h2>
            <Ack a={ack.latEfeito} />
          </div>
          <div class="grade" role="radiogroup" aria-labelledby="latTit">
            {#each LATERAIS as e, i (e.m)}
              {@const on = i === selLateral}
              {@const selo = seloDe(e)}
              <button type="button" class="ef" role="radio" aria-checked={on} tabindex={on || (selLateral < 0 && i === 0) ? 0 : -1}
                      onclick={() => escolherEfeitoLateral(e)} onkeydown={ev => setas(ev, LATERAIS, i, null, escolherEfeitoLateral)}>
                <span class="mini"><Mini lateral={miniLat(e)} rodar={ativa && !editor} /></span>
                <span class="nome">{e.nome}{#if selo}<span class="sr-only">, {selo.dica.toLowerCase()}</span>
                  <span class="selo" title={selo.dica} aria-hidden="true"><svg viewBox="0 0 16 16">{@html selo.svg}</svg></span>{/if}</span>
              </button>
            {/each}
          </div>
          {#if lateralApagada}
            <p class="nota mt-3">The side strip stays off while the keys are on {luz.modo === 21 ? 'Screen color' : 'Music'}.</p>
          {/if}
        </section>

        <section aria-label="Side strip settings" class="ajustes">
          {#if latEf?.cor}
            <div class="linha items-start">
              <span id="lcTit" class="rot pt-1">Color</span>
              <div class="flex items-start gap-2">
                <div class="amostras" role="radiogroup" aria-labelledby="lcTit">
                  {#each CORES as c, i}
                    <button type="button" class="am" role="radio" aria-checked={latAmostra === i} aria-label={c.nome} title={c.nome}
                            style="--c: rgb({c.rgb.join(',')})" onclick={() => escolherCor(c, 'side')}></button>
                  {/each}
                  <button type="button" class="am multi" role="radio" aria-checked={latAmostra === 'multi'} aria-label="Multicolor" title="Multicolor"
                          onclick={() => escolherCor(null, 'side')}></button>
                  <button type="button" class="am livre" role="radio" aria-checked={latAmostra === 'custom'}
                          aria-label={latAmostra === 'custom' ? `Custom: ${nomeRgb(latCor)}` : 'Custom color'} title="Custom color"
                          style={latAmostra === 'custom' ? `--c: rgb(${latCor.join(',')})` : ''}
                          onclick={() => (livre?.qual === 'side' ? (livre = null) : abrirLivre('side', latCor))}>
                    {#if latAmostra !== 'custom'}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3.5v9M3.5 8h9"/></svg>{/if}
                  </button>
                  {@render salvas(latAmostra, 'side')}
                </div>
                <span class="pt-1.5"><Ack a={ack.latCor} /></span>
              </div>
            </div>
            {#if livre?.qual === 'side'}{@render corLivre()}{/if}
          {:else if latEf?.m === 3}
            <div class="linha"><span class="rot">Color</span><span class="text-[15px] text-slate-700">This effect picks its own colors.</span></div>
          {/if}
          {#if latEf?.vel}
            {@render faixa('lvTit', 'Speed', Math.min(4, lat.vel), mudarVelLateral, ack.latVel, `${Math.min(4, lat.vel) + 1}`, ['Slow', 'Fast'])}
          {/if}
          {#if latEf?.dir}
            {@render direcoes('ldTit', latEf.dir, 'lat', Math.min(1, lat.opcao >> 4), v => mudarLuz('lateral', { opcao: (v << 4) | (lat.opcao & 15) }, 'latDir'), ack.latDir)}
          {/if}
          {#if latEf?.m === 0}
            <p class="nota">Only the side strip is off. The keys keep their light.</p>
          {/if}
        </section>
      {/if}
    </div>
  </div>
</div>

{#snippet faixa(id, rotulo, valor, mudar, a, texto, pontas, min = 0)}
  <div class="linha">
    <label for={id} class="rot">{rotulo}</label>
    <div class="flex min-w-0 flex-col gap-0.5">
      <div class="flex items-center gap-3">
        <input {id} type="range" class="faixa" {min} max="4" step="1" value={valor} style="--p: {(valor - min) / (4 - min) * 100}%"
               aria-valuetext="{texto} of {rotulo === 'Brightness' ? 4 : 5}"
               oninput={e => e.currentTarget.style.setProperty('--p', `${(e.currentTarget.value - min) / (4 - min) * 100}%`)}
               onchange={e => mudar(+e.currentTarget.value)}>
        <span class="tabular w-[28px] flex-none text-right text-[15px]">{texto}</span>
        <Ack {a} />
      </div>
      {#if pontas === 'sol'}
        <!-- brightness: dim bulb at the bottom end, bright at the top -->
        <div class="pontas sol" aria-hidden="true">
          <svg viewBox="0 0 20 20"><circle cx="10" cy="10" r="2.6"/><path d="M10 4.5v1M10 14.5v1M4.5 10h1M14.5 10h1"/></svg>
          <svg viewBox="0 0 20 20"><circle cx="10" cy="10" r="3.2"/><path d="M10 2v2.5M10 15.5V18M2 10h2.5M15.5 10H18M4.3 4.3l1.8 1.8M13.9 13.9l1.8 1.8M4.3 15.7l1.8-1.8M13.9 6.1l1.8-1.8"/></svg>
        </div>
      {:else if pontas}<div class="pontas" aria-hidden="true"><span>{pontas[0]}</span><span>{pontas[1]}</span></div>{/if}
    </div>
  </div>
{/snippet}

{#snippet direcoes(id, nomes, m, valor, mudar, a)}
  <!-- arrows instead of long words; the full name stays in the accessible label -->
  {@const curto = { 4: ['→', '←', '↓', '↑'], 12: ['→', '←'], 15: ['↺', '↻'], lat: ['To front', 'To back'] }[m]}
  <div class="linha">
    <span id={id} class="rot">Direction</span>
    <div class="flex items-center gap-2">
      <div class="seg" style="--n: {nomes.length}" role="radiogroup" aria-labelledby={id}>
        <span class="ind" style="transform: translateX({Math.min(valor, nomes.length - 1) * 100}%)" aria-hidden="true"></span>
        {#each nomes as nome, i}
          <label title={nome}><input type="radio" name={id} class="sr-only" checked={valor === i} aria-label={nome}
                                     onchange={() => mudar(i)}>{curto?.[i] ?? nome}</label>
        {/each}
      </div>
      <Ack {a} />
    </div>
  </div>
{/snippet}

{#snippet salvas(sel, qual)}
  {#each AJ.cores as x, j (x.join(','))}
    <button type="button" class="am salva" role="radio" aria-checked={sel === `s${j}`} aria-label="Saved color: {nomeRgb(x)}" title="Saved color"
            style="--c: rgb({x.join(',')})" onclick={() => { livre = null; escolherCor(x, qual); }}>
      <span class="cadeado" class:claro={escura(x)} aria-hidden="true"><svg viewBox="0 0 12 12"><rect x="2.5" y="5.2" width="7" height="5" rx="1"/><path d="M4 5.2V4a2 2 0 0 1 4 0v1.2"/></svg></span>
    </button>
  {/each}
{/snippet}

{#snippet corLivre()}
  <div class="livre-painel" transition:abrir>
    <span class="previa" style="background: rgb({rgbLivre.join(',')})" aria-hidden="true"></span>
    <div class="flex min-w-0 flex-1 flex-col gap-2">
      <label class="flex items-center gap-3"><span class="w-[76px] flex-none text-[13px] font-semibold">Hue</span>
        <input type="range" class="faixa matiz" min="0" max="359" bind:value={livre.h} onchange={aplicarLivre}></label>
      <label class="flex items-center gap-3"><span class="w-[76px] flex-none text-[13px] font-semibold">Saturation</span>
        <input type="range" class="faixa sat" min="0" max="100" bind:value={livre.s} onchange={aplicarLivre}
               style="--forte: rgb({hueRgb(livre.h).join(',')})"></label>
    </div>
    <button type="button" class="guardar" onclick={alternarSalva} disabled={salvaIdx < 0 && AJ.cores.length >= MAX_SALVAS}
            title={salvaIdx < 0 && AJ.cores.length >= MAX_SALVAS ? `Up to ${MAX_SALVAS} saved colors. Remove one first.` : undefined}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><rect x="3.5" y="7" width="9" height="6.5" rx="1.4"/><path d="M5.5 7V5.2a2.5 2.5 0 0 1 5 0V7"/></svg>
      {salvaIdx >= 0 ? 'Remove saved color' : 'Save color'}
    </button>
  </div>
{/snippet}

<style>
  /* the width follows the window's (the page takes the full width), up to the keyboard's maximum width
     on Home (1180 px of content minus 48 px of margin on each side) */
  .kb-luz { width: 100%; max-width: 1084px; height: auto; filter: drop-shadow(0 6px 10px rgba(15,23,42,.08)); }

  /* clip: the closed Sound list (width of the longest name) must not create horizontal scrolling */
  .painel { display: grid; grid-template-columns: minmax(0, 1fr) 392px; gap: 40px; align-items: start; overflow-x: clip; overflow-clip-margin: 16px; }

  /* fixed-width thumbnails: as many fit as the window allows, without stretching */
  .grade { display: grid; grid-template-columns: repeat(auto-fill, 136px); gap: 14px 12px; }
  .ef { display: flex; flex-direction: column; gap: 6px; padding: 4px; margin: -4px; border-radius: 10px; text-align: left; transition: background .15s var(--ease); }
  .ef .mini { display: block; padding: 6px; border-radius: 8px; background: #fff; box-shadow: inset 0 0 0 1px #e2e8f0; transition: box-shadow .2s var(--ease); }
  .ef:hover .mini { box-shadow: inset 0 0 0 1px #94a3b8; }
  .ef[aria-checked="true"] .mini { box-shadow: inset 0 0 0 2px #020617; }
  /* badge on the name line, on the right: outside the thumbnail so it does not cover the effect */
  /* name on a single line: the 136px column fits the longest one ("Fade on press") with the badge */
  .ef .nome { display: flex; align-items: center; justify-content: space-between; gap: 6px; white-space: nowrap; }
  .selo { flex: none; display: grid; place-items: center; color: #475569; }
  .selo svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .selo :global(.c1), .selo :global(.c2), .selo :global(.c3) { stroke: none; }
  .selo :global(.c1) { fill: #ef4444; } .selo :global(.c2) { fill: #22c55e; } .selo :global(.c3) { fill: #3b82f6; }
  .ef .nome { font-size: 15px; line-height: 20px; color: #334155; padding: 0 2px; }
  .ef[aria-checked="true"] .nome { color: #020617; font-weight: 600; }
  .ef:active .mini { transform: scale(.98); }
  .ef:focus-visible { outline: 2px solid #020617; outline-offset: 0; }

  .ajustes { border-top: 1px solid #e2e8f0; margin-top: 32px; }
  .linha { display: grid; grid-template-columns: 92px minmax(0, 1fr); align-items: center; gap: 12px; padding: 10px 0; border-bottom: 1px solid #e2e8f0; min-height: 61px; }
  .rot { font-size: 15px; font-weight: 600; }
  .nota { font-size: 13px; color: #475569; padding-top: 10px; }

  .amostras { display: flex; flex-wrap: wrap; gap: 6px; max-width: 222px; }
  .am { position: relative; width: 28px; height: 28px; border-radius: 999px; background: var(--c, #fff); box-shadow: inset 0 0 0 1px rgba(2,6,23,.18);
        display: grid; place-items: center; transition: transform .15s var(--ease); }
  .am::after { content: ''; position: absolute; inset: -4px; border-radius: inherit; border: 2px solid transparent; transition: border-color .2s var(--ease); }
  .am:hover::after { border-color: #94a3b8; }
  .am[aria-checked="true"]::after { border-color: #020617; }
  .am:active { transform: scale(.92); }
  .am:focus-visible { outline: none; }
  .am:focus-visible::after { border-color: #020617; border-style: dashed; }
  .am.multi { background: conic-gradient(#ef4444, #eab308, #22c55e, #06b6d4, #3b82f6, #a855f7, #ef4444); }
  .am.livre:not([style*="--c"]) { background: #fff; box-shadow: inset 0 0 0 2px #64748b; }
  .am.livre svg { width: 14px; height: 14px; fill: none; stroke: #334155; stroke-width: 1.8; stroke-linecap: round; }

  /* saved color: lock in the middle of the dot, away from the selection ring */
  .cadeado { display: grid; place-items: center; color: #020617; opacity: .75; }
  .cadeado.claro { color: #fff; opacity: .9; }
  .cadeado svg { width: 12px; height: 12px; fill: none; stroke: currentColor; stroke-width: 1.4; stroke-linecap: round; stroke-linejoin: round; }
  .guardar { display: inline-flex; align-items: center; gap: 6px; flex: none; align-self: flex-start; height: 32px; padding: 0 10px; border-radius: 8px;
             font-size: 13px; font-weight: 600; color: #020617; box-shadow: inset 0 0 0 1px #94a3b8; background: #fff; transition: box-shadow .15s var(--ease); }
  .guardar:hover:not(:disabled) { box-shadow: inset 0 0 0 1px #020617; }
  .guardar:disabled { color: #94a3b8; box-shadow: inset 0 0 0 1px #e2e8f0; cursor: default; }
  .guardar svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .livre-painel { display: flex; align-items: center; gap: 14px; padding: 12px 0; border-bottom: 1px solid #e2e8f0; }
  .previa { width: 40px; height: 40px; border-radius: 999px; flex: none; box-shadow: inset 0 0 0 1px rgba(2,6,23,.18); }

  .girando { width: 16px; height: 16px; fill: none; stroke: #020617; stroke-width: 2; stroke-linecap: round; stroke-dasharray: 26 100; transform-origin: 8px 8px; animation: spin .7s linear infinite; }
  .cartoes { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; padding: 10px 0 4px; }
  .cartao { position: relative; display: flex; flex-direction: column; border-radius: 12px; background: #fff; box-shadow: inset 0 0 0 1px #e2e8f0; transition: box-shadow .2s var(--ease); }
  .cartao:hover { box-shadow: inset 0 0 0 1px #94a3b8; }
  .cartao.on { box-shadow: inset 0 0 0 2px #020617; }
  .cartao .escolha { display: flex; flex-direction: column; gap: 8px; padding: 10px 10px 40px; border-radius: 12px; text-align: left; }
  .cartao .escolha:focus-visible { outline: 2px solid #020617; outline-offset: 2px; }
  .cartao .escolha:active .mini { transform: scale(.98); }
  .cartao .mini { display: block; transition: transform .12s var(--ease); }
  .cartao .nome { font-size: 15px; color: #334155; }
  .cartao .detalhe { margin-top: -6px; font-size: 13px; font-weight: 400; color: #475569; }
  .cartao.on .nome { color: #020617; font-weight: 600; }
  .cartao .editar { position: absolute; right: 4px; bottom: 6px; min-height: 24px; padding: 4px 6px; display: inline-flex; align-items: center; font-size: 13px; font-weight: 600; color: #020617; text-decoration: underline; text-decoration-color: #94a3b8; text-underline-offset: 3px; }
  .cartao .editar:hover { text-decoration-color: #020617; }
  .vazio { display: grid; place-items: center; aspect-ratio: 19.4 / 6.6; border-radius: 6px; background: #e2e8f0; color: #64748b; font-size: 20px; font-weight: 600; }

  .seg { position: relative; justify-self: start; display: inline-grid; grid-template-columns: repeat(var(--n), minmax(48px, auto)); height: 40px; border: 2px solid #020617; border-radius: 8px; overflow: hidden; background: #fff; }
  .seg .ind { position: absolute; top: 0; bottom: 0; left: 0; width: calc(100% / var(--n)); background: #020617; transition: transform .3s var(--spring); }
  .seg[role="tablist"] { grid-template-columns: repeat(2, 112px); }
  .seg label, .seg button { position: relative; display: flex; align-items: center; justify-content: center; padding: 0 10px; font-size: 15px; font-weight: 600; cursor: pointer; white-space: nowrap; transition: color .2s var(--ease); }
  .seg label:has(:checked), .seg button[aria-selected="true"] { color: #fff; }
  .seg label:has(:focus-visible) { outline: 2px solid #020617; outline-offset: 2px; border-radius: 6px; z-index: 1; }
  .seg button:focus-visible { outline: 2px solid #020617; outline-offset: 2px; border-radius: 6px; z-index: 1; }
  .seg:has(label) { grid-template-columns: repeat(var(--n), 1fr); }

  .faixa { -webkit-appearance: none; appearance: none; width: 100%; height: 24px; background: transparent; cursor: pointer; margin: 0; }
  .faixa::-webkit-slider-runnable-track { height: 6px; border-radius: 3px; background: linear-gradient(to right, #020617 var(--p), rgba(100,116,139,.28) var(--p)); }
  .faixa::-webkit-slider-thumb { -webkit-appearance: none; width: 20px; height: 20px; margin-top: -7px; border-radius: 999px;
    background: #fff; border: 2px solid #020617; box-shadow: 0 1px 3px rgba(15,23,42,.2); transition: transform .2s var(--spring); }
  .faixa:active::-webkit-slider-thumb { transform: scale(1.15); }
  .faixa:focus-visible { outline: none; }
  .faixa:focus-visible::-webkit-slider-thumb { outline: 2px solid #020617; outline-offset: 2px; }
  /* hue and saturation: the track shows the color itself (it is data, not decoration) */
  .faixa.matiz::-webkit-slider-runnable-track { background: linear-gradient(to right, #f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00); }
  .faixa.sat::-webkit-slider-runnable-track { background: linear-gradient(to right, #fff, var(--forte)); box-shadow: inset 0 0 0 1px rgba(2,6,23,.15); }
  .pontas.sol { align-items: center; }
  .pontas.sol svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; }
  .pontas { display: flex; justify-content: space-between; padding-right: 64px; font-size: 13px; color: #475569; }

  .btn { position: relative; display: inline-flex; align-items: center; justify-content: center; height: 40px; padding: 0 16px; border-radius: 8px; white-space: nowrap;
         border: 2px solid #64748b; background: #fff; color: #020617; font-size: 15px; font-weight: 600; transition: border-color .15s var(--ease); }
  .btn:hover { border-color: #020617; }
  .btn:active { transform: scale(.98); }
  .btn.escuro { background: #020617; border-color: #020617; color: #fff; }
  .btn.escuro:hover { background: #1e293b; }
</style>
