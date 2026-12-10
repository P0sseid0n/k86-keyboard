<script>
  // Custom choice list (the native <select> does not allow styling the open list).
  // ARIA listbox pattern: arrows, Home/End, Enter/Space choose, Esc/Tab close, a letter jumps.
  // Options with `grupo` appear under a heading; the arrows move straight from one group to the next.
  import { onMount, tick } from 'svelte';

  let { id, opcoes, valor, rotuloId, dicaId, aoEscolher, desligado = false, vazio = '' } = $props();

  let caixa, botao, lista;
  let aberta = $state(false), ativa = $state(0), teclado = $state(false), acima = $state(false);

  const chaves = $derived(opcoes.map(o => o[0]));
  const atual = $derived(opcoes.find(o => o[0] === valor)?.[1].label ?? vazio);
  // groups in the order they appear; i = position in the whole list (the arrows' one)
  const grupos = $derived.by(() => {
    const g = [];
    opcoes.forEach(([k, o], i) => {
      const nome = o.grupo ?? '';
      if (g.at(-1)?.nome !== nome) g.push({ nome, itens: [] });
      g.at(-1).itens.push([k, o, i]);
    });
    return g;
  });

  async function abrir(porTecla) {
    if (aberta || desligado || !chaves.length) return;
    document.dispatchEvent(new CustomEvent('pick-fechar', { detail: id }));
    aberta = true; teclado = porTecla;
    ativa = Math.max(0, chaves.indexOf(valor));
    // opens upward when it does not fit below and fits above
    acima = false; await tick();
    const b = botao.getBoundingClientRect(), h = lista.offsetHeight + 6;
    acima = b.bottom + h > innerHeight - 8 && b.top - h > 8;
    lista?.focus();
  }
  function fechar(focarBotao = true) {
    if (!aberta) return;
    aberta = false;
    if (focarBotao) botao?.focus();
  }
  function escolher(i) {
    fechar();
    const v = chaves[i];
    if (v !== valor && !opcoes[i][1].fixa) aoEscolher(v);
  }
  function mover(i) { ativa = (i + chaves.length) % chaves.length; teclado = true; }

  function teclaLista(e) {
    const k = e.key;
    if (k === 'ArrowDown') mover(ativa + 1);
    else if (k === 'ArrowUp') mover(ativa - 1);
    else if (k === 'Home') mover(0);
    else if (k === 'End') mover(chaves.length - 1);
    else if (k === 'Enter' || k === ' ') escolher(ativa);
    else if (k === 'Escape') fechar();
    else if (k === 'Tab') { fechar(false); return; }
    else if (k.length === 1) {
      const t = k.toLowerCase(), comeca = i => opcoes[i][1].label.toLowerCase().startsWith(t);
      let i = chaves.findIndex((_, j) => j > ativa && comeca(j));
      if (i < 0) i = chaves.findIndex((_, j) => comeca(j));
      if (i >= 0) mover(i);
    } else return;
    e.preventDefault(); e.stopPropagation();
  }

  onMount(() => {
    const fora = e => { if (aberta && !caixa.contains(e.target)) fechar(false); };
    const outra = e => { if (e.detail !== id) fechar(false); };
    document.addEventListener('pointerdown', fora);
    document.addEventListener('pick-fechar', outra);
    return () => { document.removeEventListener('pointerdown', fora); document.removeEventListener('pick-fechar', outra); };
  });
</script>

<div bind:this={caixa} class="pick" class:open={aberta}>
  <button bind:this={botao} type="button" class="pick-btn" id="{id}-b" aria-haspopup="listbox" aria-expanded={aberta}
          aria-controls="{id}-l" aria-labelledby="{rotuloId} {id}-b" aria-describedby={dicaId} disabled={desligado}
          onclick={() => (aberta ? fechar() : abrir(false))}
          onkeydown={e => { if (['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(e.key)) { e.preventDefault(); abrir(true); } }}>
    <span class="truncate">{atual}</span>
    <svg class="chev" viewBox="0 0 14 14" aria-hidden="true"><path d="M3 5.5l4 4 4-4"/></svg>
  </button>
  <div bind:this={lista} class="pick-list" class:kb={teclado} class:up={acima} id="{id}-l" role="listbox" tabindex="-1" aria-labelledby={rotuloId}
       aria-activedescendant={aberta ? `${id}-${chaves[ativa]}` : undefined} onkeydown={teclaLista}
       onfocusout={e => { if (!caixa.contains(e.relatedTarget)) fechar(false); }}>
    {#each grupos as g, gi}
      <div role="group" aria-labelledby={g.nome ? `${id}-g${gi}` : undefined}>
        {#if g.nome}<div class="grp" id="{id}-g{gi}" role="presentation">{g.nome}</div>{/if}
        {#each g.itens as [k, o, i]}
          <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus -->
          <div role="option" id="{id}-{k}" class="opt" aria-selected={k === valor} aria-disabled={o.fixa || undefined} class:active={aberta && i === ativa}
               onpointermove={() => { if (ativa !== i || teclado) { ativa = i; teclado = false; } }} onclick={() => escolher(i)}>
            <svg class="chk" viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7"/></svg>
            <span>{o.label}</span>
            <span class="tag">{o.kb ? 'No app needed' : (o.nota ?? '')}</span>
          </div>
        {/each}
      </div>
    {/each}
  </div>
</div>

<style>
  .pick { position: relative; display: inline-flex; }
  .pick-btn { display: flex; align-items: center; justify-content: space-between; gap: 8px; height: 40px; width: 256px; padding: 0 12px; border-radius: 8px; background: #fff;
              border: 2px solid #64748b; font: inherit; font-size: 15px; color: #020617; text-align: left; cursor: pointer; transition: border-color .2s var(--ease); }
  .pick-btn:hover:not(:disabled), .open .pick-btn { border-color: #020617; }
  .pick-btn:disabled { cursor: default; color: #64748b; border-color: #cbd5e1; }
  .chev { width: 14px; height: 14px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform .2s var(--ease); }
  .open .chev { transform: rotate(180deg); }
  /* the list floats: the only piece on the screen with a shadow */
  .pick-list { position: absolute; left: 0; top: calc(100% + 6px); z-index: 30; min-width: 100%; width: max-content; padding: 4px; margin: 0; list-style: none;
               background: #fff; border: 1px solid #e2e8f0; border-radius: 10px;
               box-shadow: 0 12px 32px -8px rgba(15,23,42,.18), 0 2px 6px -2px rgba(15,23,42,.08);
               opacity: 0; transform: translateY(-4px) scale(.98); transform-origin: top left; visibility: hidden; pointer-events: none;
               transition: opacity .16s var(--ease), transform .18s var(--ease), visibility 0s .18s; }
  .open .pick-list { opacity: 1; transform: none; visibility: visible; pointer-events: auto; transition: opacity .16s var(--ease), transform .18s var(--ease); }
  .pick-list.up { top: auto; bottom: calc(100% + 6px); transform-origin: bottom left; transform: translateY(4px) scale(.98); }
  .open .pick-list.up { transform: none; }
  .pick-list:focus { outline: none; }
  .pick-list [role="group"] + [role="group"] { margin-top: 4px; padding-top: 4px; border-top: 1px solid #e2e8f0; }
  .grp { padding: 6px 10px 2px; font-size: 13px; font-weight: 600; color: #475569; }
  .opt { display: grid; grid-template-columns: 16px 1fr auto; align-items: center; gap: 10px; height: 36px; padding: 0 10px; border-radius: 6px;
       font-size: 15px; color: #020617; cursor: pointer; white-space: nowrap; transition: background .12s var(--ease); }
  .opt.active { background: #f1f5f9; }
  .opt[aria-selected="true"] { font-weight: 600; }
  .opt[aria-disabled="true"] { color: #64748b; cursor: default; }
  .chk { width: 16px; height: 16px; fill: none; stroke: #020617; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; opacity: 0; }
  .opt[aria-selected="true"] .chk { opacity: 1; }
  .tag { font-size: 13px; font-weight: 400; color: #475569; padding-left: 16px; }
  .kb .opt.active { box-shadow: inset 0 0 0 2px #020617; }
</style>
