<script>
  // Editor de cor por tecla: os 3 desenhos (modo 13, cmd 12) e a animação por tecla (modo 66, cmds 24/25).
  // Pinta no app e grava só no "Save to keyboard": cada gravação pisca o teclado e ocupa a flash (SAFETY.md).
  // Papel da tela em .deslop/taste.md.
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { S, L, enviarAnim } from './k86.svelte.js';
  import { layoutTeclas, LARGURA, ALTURA, SETAS, SETA } from './desenho.js';
  import { CORES, cena, hueRgb, nomeRgb, paraLed, daLed } from './luz.js';
  import Ack from './Ack.svelte';
  import Mini from './Mini.svelte';
  import { flip } from 'svelte/animate';
  import { abrir, chegar, flipDur, ease } from './movimento.js';

  // dois editores com as mesmas ferramentas: tipo 'desenho' (inicio = desenho 0–2) ou 'anim' (animação por tecla)
  let { tipo = 'desenho', inicio = 0, aoSair } = $props();

  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const MAX_QUADROS = 16;                   // provisório: só 4 quadros foram testados (PROTOCOL.md §9)
  const PRETO = [0, 0, 0];
  const U = 50, G = 5, PAD = 14;
  const TECLAS = layoutTeclas().map((t, i) => ({ ...t, i, px: PAD + t.x * U, py: PAD + t.y * U, pw: t.w * U - G, ph: U - G }));
  const W = LARGURA * U + PAD * 2 - G, H = ALTURA * U + PAD * 2 - G;

  const ALVOS = ['Drawing 1', 'Drawing 2', 'Drawing 3'];
  const FERRAMENTAS = [
    ['brush', 'Brush', '<path d="M4 16c2 0 3.5-1 3.5-3a2.2 2.2 0 0 1 4.4 0c0 .4 0 .7-.2 1M9.5 10.6l6.8-7.1a1.4 1.4 0 0 1 2 2l-7.1 6.8"/>', 'B'],
    ['fill', 'Fill', '<path d="M3.5 10.5l6-6 6 6-6 6z"/><path d="M3.5 10.5h12"/><path d="M17.5 13.5s-1.5 1.8-1.5 2.8a1.5 1.5 0 0 0 3 0c0-1-1.5-2.8-1.5-2.8z"/>', 'F'],
    ['pick', 'Pick', '<path d="M12.5 4.5l3 3M14 3l3 3-2 2-3-3zM12 7l-7.2 7.2L4 17l2.8-.8L14 9"/>', 'I'],
    ['erase', 'Erase', '<path d="M8 16.5h9M3.6 12.4l7.8-7.8a1.6 1.6 0 0 1 2.3 0l2.7 2.7a1.6 1.6 0 0 1 0 2.3L10 16.5H7.7z"/><path d="M7 9l5 5"/>', 'E'],
  ];

  // rascunhos: um por alvo, enquanto o editor está aberto. desenho = { código: [r,g,b] }
  const vazio = () => Object.fromEntries(TECLAS.map(t => [t.code, [...PRETO]]));
  const copia = d => Object.fromEntries(Object.entries(d).map(([k, v]) => [k, [...v]]));
  // svelte-ignore state_referenced_locally
  let alvo = $state(tipo === 'anim' ? 3 : inicio);   // só o valor de entrada; depois o seletor manda
  let rascunhos = $state([null, null, null, null]);   // 0–2: desenho; 3: { quadros: [desenho], pausa }
  let salvos = $state([null, null, null, null]);      // o que está no teclado (ou guardado), para saber se mudou
  let lendo = $state(false), erroLeitura = $state('');
  let quadro = $state(0);
  let ferramenta = $state('brush');
  let cor = $state([239, 68, 68]);
  let livre = $state(null);                           // { h, s } com o painel de cor livre aberto
  let tocando = $state(false), tq = $state(0);
  let versao = $state(0);                            // sobe a cada pincelada: a miniatura do quadro redesenha
  let saindo = $state(false);                         // pergunta "Discard changes?"
  let envio = $state(null), msg = $state(''), erro = $state(false);

  const ehAnim = $derived(alvo === 3);
  const desenhoAtual = $derived(ehAnim ? rascunhos[3]?.quadros[tocando ? tq : quadro] : rascunhos[alvo]);
  const igual = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  const mudou = i => rascunhos[i] && salvos[i] && !igual(rascunhos[i], salvos[i]);
  const algumMudou = $derived((tipo === 'anim' ? [3] : [0, 1, 2]).some(mudou));
  let nova = $state(false);                           // animação que nunca foi guardada: mostra a explicação
  const off = $derived(S.conn === 'off');

  // ---------- carregar ----------
  async function carregar(i) {
    if (rascunhos[i]) return;
    erroLeitura = '';
    if (i === 3) {
      const a = await invoke('animacao_ler').catch(() => null);
      nova = !a?.quadros?.length;
      const anim = nova ? exemplo() : { quadros: a.quadros.map(deHex), pausa: a.pausa ?? 50 };
      salvos[3] = copiaAnim(anim);
      rascunhos[3] = copiaAnim(anim);
      return;
    }
    if (L.desenhos[i]) { salvos[i] = completar(naTela(L.desenhos[i])); rascunhos[i] = copia(salvos[i]); return; }
    // o app nunca viu este desenho: mostra-o na luz e lê (o teclado só devolve o desenho exibido)
    lendo = true;
    const r = await invoke('desenho_ler', { n: i }).catch(() => null);
    lendo = false;
    if (r?.estado) Object.assign(S, { luz: r.estado.luz });
    if (!r?.ok) { erroLeitura = 'Couldn’t read this drawing from the keyboard.'; return; }
    const d = deHex(r.desenho);
    L.desenhos[i] = noLed(d); try { localStorage.setItem('k86.desenhos', JSON.stringify(L.desenhos)); } catch {}
    salvos[i] = d; rascunhos[i] = copia(d);
  }
  // primeira animação: 3 quadros de exemplo, uma faixa vermelha andando da esquerda para a direita
  function exemplo() {
    const quadros = [0, 1, 2].map(f => Object.fromEntries(TECLAS.map(t => {
      const cx = t.x + t.w / 2;
      return [t.code, cx >= f * 6.1 && cx < (f + 1) * 6.1 ? [239, 68, 68] : [...PRETO]];
    })));
    return { quadros, pausa: 40 };
  }
  const copiaAnim = a => ({ quadros: a.quadros.map(copia), pausa: a.pausa });
  const completar = d => ({ ...vazio(), ...copia(d) });
  // o editor pinta com a cor da tela; o teclado, o cache (L.desenhos) e o animacao.json guardam o RGB do LED
  const naTela = d => Object.fromEntries(Object.entries(d).map(([k, v]) => [k, daLed(v)]));
  const noLed = d => Object.fromEntries(Object.entries(d).map(([k, v]) => [k, paraLed(v)]));
  const deHex = h => completar(naTela(Object.fromEntries(Object.entries(h).map(([k, v]) => [k, Array.isArray(v) ? v : [0, 2, 4].map(i => parseInt(v.slice(i, i + 2), 16))]))));
  const paraHex = d => Object.fromEntries(Object.entries(noLed(d)).map(([k, v]) => [k, v.map(x => x.toString(16).padStart(2, '0')).join('')]));

  $effect(() => { if (!off) carregar(alvo); });

  // ---------- pintar ----------
  let pintando = false, superficie;
  function aplicar(code, primeiro) {
    const d = desenhoAtual; if (!d || tocando || lendo) return;
    if (ferramenta === 'pick') { if (primeiro) { cor = [...d[code]]; ferramenta = 'brush'; } return; }
    if (ferramenta === 'fill') { if (primeiro) { for (const k in d) d[k] = [...cor]; versao++; } return; }
    const c = ferramenta === 'erase' ? PRETO : cor;
    if (!igual(d[code], c)) { d[code] = [...c]; versao++; }
  }
  function teclaEm(e) {
    const el = document.elementFromPoint(e.clientX, e.clientY)?.closest?.('[data-code]');
    return el && superficie.contains(el) ? el.dataset.code : null;
  }
  function descer(e) {
    if (e.button !== 0) return;
    const c = teclaEm(e); if (!c) return;
    pintando = true; superficie.setPointerCapture(e.pointerId);
    cursor = TECLAS.findIndex(t => t.code === c);
    aplicar(c, true);
  }
  function mover(e) { if (!pintando) return; const c = teclaEm(e); if (c) aplicar(c, false); }
  function subir() { pintando = false; }

  // teclado: as setas andam pelas teclas do desenho, Espaço/Enter usa a ferramenta
  let cursor = $state(0), focoTeclado = $state(false);
  function teclaSuperficie(e) {
    const t = TECLAS[cursor];
    const perto = dy => {
      const alvoY = t.y + dy; const fila = TECLAS.filter(k => Math.abs(k.y - alvoY) < .3);
      if (!fila.length) return cursor;
      const cx = t.x + t.w / 2;
      return fila.reduce((a, k) => (Math.abs(k.x + k.w / 2 - cx) < Math.abs(a.x + a.w / 2 - cx) ? k : a)).i;
    };
    const subirFila = t.y === 0 ? 0 : t.y === 1.5 ? -1.5 : -1, descerFila = t.y === 0 ? 1.5 : 1;
    const novo = { ArrowRight: Math.min(TECLAS.length - 1, cursor + 1), ArrowLeft: Math.max(0, cursor - 1), ArrowUp: perto(subirFila), ArrowDown: perto(descerFila) }[e.key];
    if (novo !== undefined) { cursor = novo; e.preventDefault(); return; }
    if (e.key === ' ' || e.key === 'Enter') { aplicar(t.code, true); e.preventDefault(); }
  }
  const descricao = $derived.by(() => {
    const t = TECLAS[cursor], c = desenhoAtual?.[t.code];
    return `${t.l || t.code}: ${!c || c.every(v => v === 0) ? 'off' : nomeRgb(c)}`;
  });

  // atalhos das ferramentas (B, F, I, E) com o foco no editor
  function atalho(e) {
    if (e.target.closest?.('input, [role="listbox"]') || e.ctrlKey || e.altKey || e.metaKey) return;
    const f = FERRAMENTAS.find(f => f[3] === e.key.toUpperCase());
    if (f) ferramenta = f[0];
  }

  const luzTecla = c => (!c || c.every(v => v === 0) ? null : c);
  const legenda = c => { const l = luzTecla(c); return l && (.299 * l[0] + .587 * l[1] + .114 * l[2]) / 255 < .55 ? '#fff' : '#020617'; };

  // ---------- cor ----------
  const igualCor = (a, b) => a[0] === b[0] && a[1] === b[1] && a[2] === b[2];
  const amostra = $derived(CORES.findIndex(c => igualCor(c.rgb, cor)));
  function abrirLivre() {
    if (livre) { livre = null; return; }
    const [r, g, b] = cor, max = Math.max(r, g, b), min = Math.min(r, g, b), dl = max - min;
    let h = 0;
    if (dl) h = max === r ? ((g - b) / dl) % 6 : max === g ? (b - r) / dl + 2 : (r - g) / dl + 4;
    livre = { h: Math.round((h * 60 + 360) % 360), s: max ? Math.round(dl / max * 100) : 0 };
  }
  $effect(() => { if (livre) { const [r, g, b] = hueRgb(livre.h), k = livre.s / 100; cor = [r, g, b].map(v => Math.round(255 - (255 - v) * k)); } });

  // ---------- quadros ----------
  const anim = $derived(rascunhos[3]);
  function novoQuadro() {
    if (anim.quadros.length >= MAX_QUADROS) return;
    anim.quadros.splice(quadro + 1, 0, copia(anim.quadros[quadro]));
    quadro++;
  }
  function apagarQuadro() {
    if (anim.quadros.length <= 1) return;
    anim.quadros.splice(quadro, 1);
    quadro = Math.min(quadro, anim.quadros.length - 1);
  }
  // reordenar: arrastar a miniatura, ou Alt + setas no quadro escolhido
  let arrastando = $state(null), soltarEm = $state(null), anuncio = $state('');
  function moverQuadro(de, para) {
    const n = anim.quadros.length;
    para = Math.max(0, Math.min(n - 1, para));
    if (de === para || de === null) return;
    const [q] = anim.quadros.splice(de, 1);
    anim.quadros.splice(para, 0, q);
    quadro = para; versao++;
    anuncio = `Frame moved to position ${para + 1} of ${n}.`;
  }
  function teclaQuadros(e) {
    const n = anim.quadros.length;
    const foco = () => e.currentTarget.querySelectorAll('.qd')[quadro]?.focus();
    if (e.altKey && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) {
      e.preventDefault();
      moverQuadro(quadro, quadro + (e.key === 'ArrowRight' ? 1 : -1));
      queueMicrotask(foco);
      return;
    }
    const j = { ArrowRight: quadro + 1, ArrowLeft: quadro - 1, Home: 0, End: n - 1 }[e.key];
    if (j === undefined) return;
    e.preventDefault();
    quadro = Math.max(0, Math.min(n - 1, j));
    foco();
  }
  $effect(() => {
    if (!tocando || !anim) return;
    const id = setInterval(() => { tq = (tq + 1) % anim.quadros.length; }, anim.pausa * 10);
    return () => clearInterval(id);
  });
  function tocar() { tq = quadro; tocando = !tocando; }

  // ---------- gravar ----------
  async function salvar() {
    tocando = false;
    envio = { fase: 'sending', show: true }; msg = ''; erro = false;
    let r;
    if (ehAnim) {
      const a = { quadros: anim.quadros.map(paraHex), pausa: anim.pausa };
      invoke('animacao_guardar', { anim: a }).catch(() => {});
      r = await enviarAnim(a.quadros, anim.pausa);
    } else {
      r = await invoke('desenho_gravar', { n: alvo, cores: paraHex(rascunhos[alvo]) }).catch(() => null);
    }
    if (r?.estado) Object.assign(S, { luz: r.estado.luz });
    const ok = !!r?.ok;
    if (ok) {
      salvos[alvo] = ehAnim ? copiaAnim(anim) : copia(rascunhos[alvo]);
      if (ehAnim) nova = false;
      if (!ehAnim) { L.desenhos[alvo] = noLed(rascunhos[alvo]); try { localStorage.setItem('k86.desenhos', JSON.stringify(L.desenhos)); } catch {} }
    }
    envio = { fase: ok ? 'ok' : 'fail', show: true };
    setTimeout(() => (envio = { ...envio, show: false }), 1500);
    erro = !ok;
    msg = ok ? (ehAnim ? 'Saved. The keyboard is playing the animation.' : `Saved. The keyboard shows drawing ${alvo + 1}.`)
             : 'The keyboard didn’t confirm. Save again.';
  }

  function voltar() {
    if (algumMudou && !saindo) { saindo = true; return; }
    saindo = false; aoSair();
  }

  onMount(() => {
    addEventListener('pointerup', subir);
    return () => removeEventListener('pointerup', subir);
  });
</script>

<div class="flex flex-col gap-4" onkeydown={atalho} role="presentation">
  <button type="button" class="lnk volta self-start py-0" onclick={voltar}><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M12.5 4.5L7 10l5.5 5.5"/></svg>Lighting</button>

  {#if saindo}
    <div class="flex flex-wrap items-center gap-x-4 gap-y-2 border-y border-slate-200 py-3" role="alert" transition:abrir>
      <span class="text-[15px]">Changes you haven’t saved to the keyboard will be lost.</span>
      <span class="flex gap-2">
        <button type="button" class="btn danger" onclick={voltar}>Discard changes</button>
        <button type="button" class="btn" onclick={() => (saindo = false)}>Keep editing</button>
      </span>
    </div>
  {/if}

  <div class="flex items-baseline justify-between gap-6">
    <h1 class="text-[20px] font-semibold">{ehAnim ? 'Animation' : 'Drawings'}</h1>
    {#if !ehAnim}
    <div class="seg" role="radiogroup" aria-label="Which drawing" tabindex="-1"
         onkeydown={e => { const d = { ArrowRight: 1, ArrowLeft: -1 }[e.key]; if (!d) return; e.preventDefault(); const j = Math.max(0, Math.min(2, alvo + d)); if (j !== alvo) { tocando = false; livre = null; msg = ''; alvo = j; quadro = 0; } e.currentTarget.querySelectorAll('button')[j].focus(); }}>
      <span class="ind" style="transform: translateX({alvo * 100}%)" aria-hidden="true"></span>
      {#each ALVOS as nome, i}
        <button type="button" role="radio" aria-checked={alvo === i} tabindex={alvo === i ? 0 : -1} onclick={() => { tocando = false; livre = null; msg = ''; alvo = i; quadro = 0; }}>
          {nome}{#if mudou(i)}<span class="ponto" aria-hidden="true"></span><span class="sr-only"> (not saved)</span>{/if}
        </button>
      {/each}
    </div>
    {/if}
  </div>
  {#if ehAnim && nova}
    <p class="max-w-[640px] text-[15px] text-slate-700">Each frame is a picture of the keys. The keyboard plays them in order, in a loop. Here’s a short example to start from: paint over it, or press + to add the next frame.</p>
  {/if}

  <div class="editor">
    <!-- ferramentas -->
    <div class="ferr" role="radiogroup" aria-label="Tool">
      {#each FERRAMENTAS as [f, nome, icone, k]}
        <button type="button" role="radio" aria-checked={ferramenta === f} title="{f === 'pick' ? 'Pick a color from a key' : nome} ({k})" onclick={() => (ferramenta = f)}>
          <svg class="ni" viewBox="0 0 20 20" aria-hidden="true">{@html icone}</svg>
          <span>{nome}</span>
        </button>
      {/each}
    </div>

    <!-- superfície -->
    <div class="relative min-w-0">
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
      <svg bind:this={superficie} viewBox="0 0 {W} {H}" class="sup ferr-{ferramenta}" class:tocando role="application" tabindex="0"
           aria-label="Keyboard keys. Arrow keys move, Space uses the {ferramenta} tool." aria-describedby="supDesc"
           onpointerdown={descer} onpointermove={mover} onkeydown={teclaSuperficie}
           onfocus={e => (focoTeclado = e.currentTarget.matches(':focus-visible'))} onblur={() => (focoTeclado = false)}>
        <rect x="1" y="1" width={W - 2} height={H - 2} rx="16" fill="#fff" stroke="#020617" stroke-width="2"/>
        {#each TECLAS as t (t.code)}
          {@const c = desenhoAtual?.[t.code]}
          <g data-code={t.code} class="k">
            <rect x={t.px} y={t.py} width={t.pw} height={t.ph} rx="5" fill={luzTecla(c) ? `rgb(${c.join(',')})` : '#cbd5e1'}
                  stroke="#020617" stroke-width="1.2" class="cap"/>
            <!-- rótulos no alto e no centro, setas em ícone: como no desenho das outras seções -->
            {#if t.code in SETAS}
              <path d={SETA} fill={legenda(c)} class="pointer-events-none" transform="translate({t.px + t.pw / 2} {t.py + 13}) rotate({SETAS[t.code]}) scale(.9)"/>
            {:else}
              <text x={t.px + t.pw / 2} y={t.py + 17} text-anchor="middle" font-size={(t.l ?? '').length > 2 ? 10 : 13} font-weight="600" fill={legenda(c)} class="pointer-events-none">{t.l}</text>
            {/if}
          </g>
        {/each}
        {#if focoTeclado}
          {@const t = TECLAS[cursor]}
          <rect x={t.px - 4} y={t.py - 4} width={t.pw + 8} height={t.ph + 8} rx="8" fill="none" stroke="#020617" stroke-width="2.5" class="pointer-events-none"/>
        {/if}
      </svg>
      <p id="supDesc" class="sr-only" aria-live="polite">{descricao}</p>
      {#if lendo || erroLeitura || off}
        <div class="aviso" transition:abrir>
          {#if off}{ehAnim ? 'Connect the keyboard to save the animation.' : 'Connect the keyboard to read and save drawings.'}
          {:else if lendo}Reading drawing {alvo + 1} from the keyboard. Its lights switch to it for a moment.
          {:else}{erroLeitura} <button type="button" class="lnk py-0" onclick={() => carregar(alvo)}>Try again</button>{/if}
        </div>
      {/if}

      {#if ehAnim && anim}
        <!-- quadros colados ao teclado, como uma película: tocar, escolher, apagar (×), + no fim, tempo de cada um -->
        <div class="pelicula">
          <div class="topo">
            {#if reduce}
              <!-- sem animação no sistema: anda um quadro por clique, para ver a sequência -->
              <button type="button" class="play" onclick={() => (quadro = (quadro + 1) % anim.quadros.length)} disabled={anim.quadros.length <= 1}>
                <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 3.5v9l6.5-4.5zM11 3.5h1.8v9H11z"/></svg>Next frame
              </button>
            {:else}
              <button type="button" class="play" onclick={tocar} disabled={anim.quadros.length <= 1} aria-pressed={tocando} title="Plays the frames here, not on the keyboard">
                {#if tocando}<svg viewBox="0 0 16 16" aria-hidden="true"><rect x="4" y="4" width="8" height="8" rx="1"/></svg>Stop
                {:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.5v9l7.5-4.5z"/></svg>Preview{/if}
              </button>
            {/if}
            <p class="text-[15px] font-semibold" aria-live="polite">Frame {(tocando ? tq : quadro) + 1} <span class="font-normal text-slate-600">of {anim.quadros.length}{tocando ? ' · playing' : ''}</span></p>
            <div class="tempo">
              <label for="pausa">Each frame</label>
              <input id="pausa" type="range" class="faixa" min="10" max="200" step="5" bind:value={anim.pausa}
                     style="--p: {(anim.pausa - 10) / 190 * 100}%" aria-valuetext="{(anim.pausa / 100).toFixed(2)} seconds">
              <span class="tabular w-[48px] flex-none text-right font-semibold text-slate-950">{(anim.pausa / 100).toFixed(2)} s</span>
            </div>
          </div>
          <div class="quadros" role="radiogroup" aria-label="Frames. Alt plus arrow keys moves the selected frame." tabindex="-1" onkeydown={teclaQuadros}>
            {#each anim.quadros as q, i (q)}
              <div class="qd-caixa" in:chegar animate:flip={{ duration: flipDur, easing: ease }} class:drop={soltarEm === i && arrastando !== null && arrastando !== i} class:depois={soltarEm === i && arrastando !== null && arrastando < i}>
                <button type="button" role="radio" class="qd" aria-checked={quadro === i} class:tocando={tocando && tq === i} class:arrastado={arrastando === i}
                        tabindex={quadro === i ? 0 : -1} onclick={() => { tocando = false; quadro = i; }} title="Drag to change the order"
                        draggable={!tocando} ondragstart={e => { arrastando = i; e.dataTransfer.effectAllowed = 'move'; e.dataTransfer.setData('text/plain', String(i)); }}
                        ondragover={e => { if (arrastando === null) return; e.preventDefault(); soltarEm = i; }}
                        ondragleave={() => { if (soltarEm === i) soltarEm = null; }}
                        ondrop={e => { e.preventDefault(); moverQuadro(arrastando, i); arrastando = null; soltarEm = null; }}
                        ondragend={() => { arrastando = null; soltarEm = null; }}
                        onkeydown={e => { if ((e.key === 'Delete' || e.key === 'Backspace') && anim.quadros.length > 1) { e.preventDefault(); apagarQuadro(); } }}>
                  <span class="mini"><Mini cor={f => cena({ m: 13, desenho: noLed(q), brilho: 4 }, f)} rodar={false} versao={versao} /></span>
                  <span class="nome">{i + 1}</span>
                </button>
                {#if quadro === i && anim.quadros.length > 1 && !tocando}
                  <button type="button" class="x" onclick={apagarQuadro} aria-label="Delete frame {i + 1}" title="Delete frame">
                    <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3 3l6 6M9 3l-6 6"/></svg>
                  </button>
                {/if}
              </div>
            {/each}
            <button type="button" class="mais" onclick={novoQuadro} disabled={anim.quadros.length >= MAX_QUADROS || tocando}
                    aria-label="Add a frame: a copy of frame {quadro + 1}" title="Adds a copy of the selected frame">
              <span class="caixa"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10"/></svg></span>
              <span class="nome">Copy</span>
            </button>
          </div>
          <p class="text-[13px] text-slate-600">Drag a frame to change the order.</p>
          <p class="sr-only" aria-live="polite">{anuncio}</p>
        </div>
        {#if anim.quadros.length >= MAX_QUADROS}<p class="mt-1 text-[13px] text-slate-600">{MAX_QUADROS} frames is the most for now.</p>{/if}
      {/if}
    </div>

    <!-- cores -->
    <div class="cores">
      <span class="flex flex-col gap-1">
        <span class="text-[13px] text-slate-600">Painting with</span>
        <span class="atual" style="background: rgb({cor.join(',')})" title={nomeRgb(cor)} aria-hidden="true"></span>
        <span class="sr-only">{nomeRgb(cor)}</span>
      </span>
      <div class="amostras" role="radiogroup" aria-label="Color">
        {#each CORES as c, i}
          <button type="button" class="am" role="radio" aria-checked={amostra === i} aria-label={c.nome} title={c.nome}
                  style="--c: rgb({c.rgb.join(',')})" onclick={() => { cor = [...c.rgb]; livre = null; if (ferramenta === 'erase' || ferramenta === 'pick') ferramenta = 'brush'; }}></button>
        {/each}
        <button type="button" class="am livre" role="radio" aria-checked={amostra < 0} aria-label="Custom color" title="Custom color"
                style={amostra < 0 ? `--c: rgb(${cor.join(',')})` : ''} onclick={abrirLivre}>
          {#if amostra >= 0}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3.5v9M3.5 8h9"/></svg>{/if}
        </button>
      </div>
      {#if livre}
        <div class="flex flex-col gap-2" transition:abrir>
          <label class="flex flex-col gap-1 text-[13px] font-semibold">Hue
            <input type="range" class="faixa matiz" min="0" max="359" bind:value={livre.h}></label>
          <label class="flex flex-col gap-1 text-[13px] font-semibold">Saturation
            <input type="range" class="faixa sat" min="0" max="100" bind:value={livre.s} style="--forte: rgb({hueRgb(livre.h).join(',')})"></label>
        </div>
      {/if}
    </div>
  </div>


  <div class="flex items-center justify-end gap-4 border-t border-slate-200 pt-4">
    <span class="text-[13px]" class:text-slate-600={!erro} class:text-red-700={erro} role="status">
      {#if L.animEnvio}<span class="font-semibold text-slate-950">Sending frame {Math.min(L.animEnvio.feito + 1, L.animEnvio.total)} of {L.animEnvio.total}.</span> The keyboard doesn’t respond until it’s done.
      {:else if msg}{msg}
      {:else if mudou(alvo)}Not saved to the keyboard. {ehAnim ? 'It stops responding for a few seconds while it saves.' : 'The keys blink once while it saves.'}
      {:else if ehAnim}Saving switches the keys to this animation.{/if}
    </span>
    <button type="button" class="btn pri com-ack" onclick={salvar} disabled={off || lendo || !rascunhos[alvo] || envio?.fase === 'sending'}>
      Save to keyboard<span class="btn-ack"><Ack a={envio} /></span>
    </button>
  </div>
</div>

<style>
  .editor { display: grid; grid-template-columns: 72px minmax(0, 1fr) 132px; gap: 20px; align-items: start; }

  .ferr { display: flex; flex-direction: column; gap: 6px; }
  .ferr button { display: flex; flex-direction: column; align-items: center; gap: 2px; height: 56px; justify-content: center; border-radius: 8px;
                 border: 2px solid #cbd5e1; background: #fff; font-size: 13px; color: #334155; transition: border-color .15s var(--ease), background .15s var(--ease), color .15s var(--ease); }
  .ferr button:hover { border-color: #64748b; }
  .ferr button[aria-checked="true"] { background: #020617; border-color: #020617; color: #f8fafc; font-weight: 600; }
  .ferr button:active { transform: scale(.97); }

  .sup { display: block; width: 100%; height: auto; max-height: 52vh; touch-action: none; user-select: none; filter: drop-shadow(0 6px 10px rgba(15,23,42,.08)); }
  .sup:focus { outline: none; }
  .sup .k { cursor: crosshair; }
  .sup.ferr-pick .k { cursor: copy; }
  .sup.ferr-fill .k { cursor: cell; }
  .sup.tocando .k { cursor: default; }
  .sup .cap { transition: fill .12s var(--ease); }
  .sup .k:hover .cap { stroke-width: 2.4; }
  .aviso { margin-top: 8px; text-align: center; font-size: 13px; color: #334155; }

  .cores { display: flex; flex-direction: column; gap: 14px; }
  .atual { width: 100%; height: 40px; border-radius: 8px; box-shadow: inset 0 0 0 1px rgba(2,6,23,.18); }
  .amostras { display: grid; grid-template-columns: repeat(3, 28px); gap: 10px; }
  .am { position: relative; width: 28px; height: 28px; border-radius: 999px; background: var(--c, #fff); box-shadow: inset 0 0 0 1px rgba(2,6,23,.18);
        display: grid; place-items: center; transition: transform .15s var(--ease); }
  .am::after { content: ''; position: absolute; inset: -4px; border-radius: inherit; border: 2px solid transparent; transition: border-color .2s var(--ease); }
  .am:hover::after { border-color: #94a3b8; }
  .am[aria-checked="true"]::after { border-color: #020617; }
  .am:active { transform: scale(.92); }
  .am:focus-visible { outline: none; }
  .am:focus-visible::after { border-color: #020617; border-style: dashed; }
  .am.livre:not([style*="--c"]) { background: #fff; box-shadow: inset 0 0 0 2px #64748b; }
  .am.livre svg { width: 14px; height: 14px; fill: none; stroke: #334155; stroke-width: 1.8; stroke-linecap: round; }

  .pelicula { display: flex; flex-direction: column; gap: 12px; margin-top: 12px; padding: 12px 14px; background: #fff; border: 1px solid #e2e8f0; border-radius: 12px; }
  .play { height: 40px; flex: none; padding: 0 16px 0 12px; border-radius: 999px; background: #020617; color: #f8fafc; font-size: 15px; font-weight: 600; display: inline-flex; align-items: center; gap: 8px; transition: background .15s var(--ease), transform .12s var(--ease); }
  .play:hover:not(:disabled) { background: #1e293b; }
  .play:active:not(:disabled) { transform: scale(.97); }
  .play:disabled { background: #94a3b8; }
  .play svg { width: 16px; height: 16px; fill: #f8fafc; }
  .qd-caixa { position: relative; }
  .x { position: absolute; top: -9px; right: -9px; width: 24px; height: 24px; border-radius: 999px; background: #fff; border: 1px solid #94a3b8; display: grid; place-items: center; transition: border-color .15s var(--ease), transform .12s var(--ease); }
  .x:hover { border-color: #b91c1c; }
  .x:active { transform: scale(.9); }
  .x:hover svg { stroke: #b91c1c; }
  .x svg { width: 10px; height: 10px; fill: none; stroke: #334155; stroke-width: 1.8; stroke-linecap: round; }
  .topo { display: flex; flex-wrap: wrap; align-items: center; gap: 12px 16px; }
  .mais { display: flex; flex-direction: column; align-items: center; gap: 4px; padding: 4px; margin: -4px; border-radius: 10px; font-size: 13px; color: #334155; }
  .mais .caixa { width: 56px; height: 46px; border-radius: 8px; border: 2px solid #64748b; background: #fff; display: grid; place-items: center; transition: border-color .15s var(--ease), transform .12s var(--ease); }
  .mais:hover:not(:disabled) .caixa { border-color: #020617; }
  .mais:active:not(:disabled) .caixa { transform: scale(.97); }
  .mais:disabled { color: #94a3b8; }
  .mais:disabled .caixa { border-color: #cbd5e1; }
  .mais:focus-visible { outline: 2px solid #020617; outline-offset: 0; }
  .qd-caixa.drop::before { content: ''; position: absolute; top: 0; bottom: 20px; left: -7px; width: 3px; border-radius: 2px; background: #020617; }
  .qd-caixa.drop.depois::before { left: auto; right: -7px; }
  .qd.arrastado { opacity: .4; }
  .mais svg { width: 16px; height: 16px; fill: none; stroke: #020617; stroke-width: 2; stroke-linecap: round; }
  .mais:disabled svg { stroke: #94a3b8; }
  .tempo { display: flex; align-items: center; gap: 10px; margin-left: auto; font-size: 13px; color: #475569; white-space: nowrap; }
  .tempo input { width: 120px; }
  .quadros { display: flex; flex-wrap: wrap; align-items: flex-start; gap: 10px; }
  .qd { display: flex; flex-direction: column; gap: 4px; width: 108px; padding: 4px; margin: -4px; border-radius: 10px; text-align: center; }
  .qd .mini { display: block; padding: 4px; border-radius: 8px; background: #fff; box-shadow: inset 0 0 0 1px #e2e8f0; transition: box-shadow .2s var(--ease); }
  .qd:hover .mini { box-shadow: inset 0 0 0 1px #94a3b8; }
  .qd[aria-checked="true"] .mini, .qd.tocando .mini { box-shadow: inset 0 0 0 2px #020617; }
  .qd .nome { font-size: 13px; color: #334155; }
  .qd[aria-checked="true"] .nome { color: #020617; font-weight: 600; }
  .qd:focus-visible { outline: 2px solid #020617; outline-offset: 0; }

  .seg { position: relative; display: inline-grid; grid-template-columns: repeat(3, 112px); height: 40px; border: 2px solid #020617; border-radius: 8px; overflow: hidden; background: #fff; }
  .seg .ind { position: absolute; top: 0; bottom: 0; left: 0; width: calc(100% / 3); background: #020617; transition: transform .3s var(--spring); }
  .seg button { position: relative; display: flex; align-items: center; justify-content: center; gap: 6px; font-size: 15px; font-weight: 600; white-space: nowrap; transition: color .2s var(--ease); }
  .seg button[aria-checked="true"] { color: #fff; }
  .seg button:focus-visible { outline: 2px solid #020617; outline-offset: -4px; border-radius: 6px; }
  .ponto { width: 6px; height: 6px; border-radius: 999px; background: currentColor; }

  .faixa { -webkit-appearance: none; appearance: none; width: 100%; height: 24px; background: transparent; cursor: pointer; margin: 0; }
  .faixa::-webkit-slider-runnable-track { height: 6px; border-radius: 3px; background: linear-gradient(to right, #020617 var(--p), rgba(100,116,139,.28) var(--p)); }
  .faixa::-webkit-slider-thumb { -webkit-appearance: none; width: 20px; height: 20px; margin-top: -7px; border-radius: 999px;
    background: #fff; border: 2px solid #020617; box-shadow: 0 1px 3px rgba(15,23,42,.2); transition: transform .2s var(--spring); }
  .faixa:active::-webkit-slider-thumb { transform: scale(1.15); }
  .faixa:focus-visible { outline: none; }
  .faixa:focus-visible::-webkit-slider-thumb { outline: 2px solid #020617; outline-offset: 2px; }
  .faixa.matiz::-webkit-slider-runnable-track { background: linear-gradient(to right, #f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00); }
  .faixa.sat::-webkit-slider-runnable-track { background: linear-gradient(to right, #fff, var(--forte)); box-shadow: inset 0 0 0 1px rgba(2,6,23,.15); }

  .btn { position: relative; display: inline-flex; align-items: center; justify-content: center; height: 40px; padding: 0 16px; border-radius: 8px; white-space: nowrap;
         border: 2px solid #64748b; background: #fff; color: #020617; font-size: 15px; font-weight: 600; transition: border-color .15s var(--ease), background .15s var(--ease); }
  .btn:hover:not(:disabled) { border-color: #020617; }
  .btn:active:not(:disabled) { transform: scale(.98); }
  .btn:disabled { cursor: default; color: #64748b; border-color: #cbd5e1; }
  .btn.pri { background: #020617; border-color: #020617; color: #f8fafc; }
  .btn.pri:hover:not(:disabled) { background: #1e293b; border-color: #1e293b; }
  .btn.pri:disabled { color: #f8fafc; background: #475569; border-color: #475569; }
  .btn.danger { background: #b91c1c; border-color: #b91c1c; color: #fff; }
  .btn.danger:hover { background: #991b1b; border-color: #991b1b; }
  .lnk { font-size: 15px; font-weight: 600; color: #020617; text-decoration: underline; text-decoration-color: #94a3b8; text-underline-offset: 4px;
         padding: 8px 0; transition: text-decoration-color .15s var(--ease); }
  .lnk.volta { display: inline-flex; align-items: center; gap: 4px; margin-left: -4px; }
  .lnk.volta svg { width: 18px; height: 18px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .lnk:hover { text-decoration-color: #020617; }
</style>
