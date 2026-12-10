<script>
  import { onMount, tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { S, ui, ack, aoEvento } from './k86.svelte.js';
  import Ack from './Ack.svelte';
  import { abrir } from './movimento.js';
  import { pedirOnda } from './camera.js';

  const off = $derived(S.conn === 'off');

  let lista = $state([]);
  let desenhos = $state(false);
  let aberto = $state(null);               // id of the row with the restore panel open
  let partes = $state({ luz: true, teclas: true, macros: true, opcoes: true });
  let fazendo = $state(null);              // 'backup' | 'restore' | null
  let restaurando = $state(null);          // id being restored
  let aviso = $state(null);                // { texto, desfazer?: fn, erro?: bool }
  let menu = $state(null), menuTeclado = $state(false);
  let editando = $state(null), nomeNovo = $state('');
  let apagado = null;                      // { b, t } while it can still be undone
  let campo = $state();
  let desfazendoAgora = $state(false);     // Undo runs without the panel open: the progress goes on the notice line

  // ---------- text ----------
  const ano = new Date().getFullYear();
  function quando(ms) {
    const d = new Date(ms);
    const o = { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit', hourCycle: 'h23' };
    if (d.getFullYear() !== ano) o.year = 'numeric';
    return d.toLocaleString('en-US', o);
  }
  const titulo = b => b.nome || (b.auto ? 'Before restore' : quando(b.criado));
  function linha2(b) {
    const v = [];
    if (b.nome || b.auto) v.push(quando(b.criado));
    if (b.auto) v.push('Automatic');
    v.push(b.macros ? `${b.macros} ${b.macros === 1 ? 'macro' : 'macros'}` : 'No macros');
    if (b.desenhos) v.push('Color drawings');
    return v.join(' · ');
  }
  // part icons: the same as the sidebar's (Options has no section, so it got a switch)
  const ICONE_PARTE = {
    luz: '<circle cx="10" cy="10" r="3.2"/><path d="M10 2v2M10 16v2M2 10h2M16 10h2M4.3 4.3l1.4 1.4M14.3 14.3l1.4 1.4M4.3 15.7l1.4-1.4M14.3 5.7l1.4-1.4"/>',
    teclas: '<rect x="3" y="3" width="14" height="14" rx="2.5"/><path d="M3 13.5h14M8 7.5h4"/>',
    macros: '<rect x="2.5" y="5.5" width="5" height="5" rx="1.2"/><rect x="12.5" y="5.5" width="5" height="5" rx="1.2"/><path d="M8.5 8h3M10.3 6.8L11.5 8l-1.2 1.2M5 14.5h10"/>',
    opcoes: '<rect x="2" y="6" width="16" height="8" rx="4"/><circle cx="14" cy="10" r="2"/>',
  };
  const PARTES = [
    ['luz', 'Lighting', b => b.desenhos ? 'Main, side light, 3 color drawings' : 'Main and side light'],
    ['teclas', 'Keys & Fn', () => '4 profiles, Fn layer, knob'],
    ['macros', 'Macros', b => b.macros ? `${b.macros} of 50` : 'None saved'],
    ['opcoes', 'Options', () => 'Win lock, WASD, debounce, sleep'],
  ];
  const NOME_PARTE = { luz: 'Lighting', teclas: 'Keys & Fn', macros: 'Macros', opcoes: 'Options' };
  const nPartes = $derived(Object.values(partes).filter(Boolean).length);
  // "lighting, keys & Fn and options"
  const sobrescreve = $derived.by(() => {
    const v = PARTES.filter(([k]) => partes[k]).map(([, n]) => (n === 'Keys & Fn' ? n.replace('Keys', 'keys') : n.toLowerCase()));
    return v.length > 1 ? `${v.slice(0, -1).join(', ')} and ${v.at(-1)}` : v[0] ?? '';
  });

  const pct = $derived(ui.prog ? Math.round(ui.prog.p * 100) : 0);
  // on Undo, reading the current state and writing become a single bar: half each
  const pctUndo = $derived(ui.prog ? Math.round((ui.prog.acao === 'restore' ? 50 : 0) + ui.prog.p * 50) : 0);
  const rotuloBackup = $derived(fazendo === 'backup' ? `Backing up… ${pct}%` : 'Back up now');
  const rotuloRestore = $derived(`Restore ${nPartes} ${nPartes === 1 ? 'part' : 'parts'}`);
  const rotuloRestaurando = $derived(ui.prog?.acao === 'restore' ? `Restoring… ${pct}%` : `Saving current setup… ${pct}%`);

  // the newest backup made by the user is the one the reset notice offers
  const ultimo = $derived(lista.find(b => !b.auto) ?? null);

  // ---------- actions ----------
  async function carregar() { lista = await invoke('backup_listar').catch(() => []); }

  function avisar(texto, extra = {}) { aviso = { texto, ...extra }; }

  function ocupar(o) { fazendo = o; ui.ocupado = !!o; ui.prog = null; }

  async function fazerBackup() {
    if (fazendo || off) return;
    clearTimeout(ack.backup?.t);
    ack.backup = { fase: 'sending', show: true };
    ocupar('backup'); aviso = null;
    const r = await invoke('backup_criar', { desenhos }).catch(() => null);
    ocupar(null);
    const fase = r?.ok ? 'ok' : 'fail';
    ack.backup = { fase, show: true, t: setTimeout(() => (ack.backup = { fase, show: false }), 1500) };
    // the new row in the list and the button's check already confirm it
    if (r?.ok) { pedirOnda('sobe'); await carregar(); }
    else avisar(r?.erro ?? 'The keyboard didn’t respond, so nothing was saved.', { erro: true });
  }

  function abrirRestore(id) {
    if (fazendo) return;
    partes = { luz: true, teclas: true, macros: true, opcoes: true };
    aberto = aberto === id ? null : id;
  }

  async function restaurar(id, quais = partes, desfazendo = false) {
    if (fazendo || off) return;
    const escolhidas = { ...quais };
    ocupar('restore'); restaurando = id; aviso = null;
    desfazendoAgora = desfazendo;
    const r = await invoke('backup_restaurar', { id, partes: escolhidas, copia: !desfazendo }).catch(() => null);
    desfazendoAgora = false;
    ocupar(null); restaurando = null;
    if (r?.lista) lista = r.lista;
    if (!r) { avisar('The keyboard didn’t respond in time.', { erro: true }); return; }
    if (r.erro) { avisar(r.erro, { erro: true }); return; }
    aberto = null;
    if (r.ok) {
      ui.reset = false;
      pedirOnda('afunda');
      const antes = r.antes;
      avisar(desfazendo ? 'Undone. The keyboard is back to how it was.' : 'Restored. The keyboard confirmed every part.',
             !desfazendo && antes ? { desfazer: () => restaurar(antes, escolhidas, true) } : {});
    } else {
      const quais = r.falhas.map(f => NOME_PARTE[f]).join(', ');
      avisar(`The keyboard didn’t confirm: ${quais}. Try restoring ${r.falhas.length === 1 ? 'it' : 'them'} again.`, { erro: true });
    }
  }

  // ---------- ⋯ menu ----------
  async function abrirMenu(id, porTecla) {
    menu = menu === id ? null : id; menuTeclado = porTecla;
    if (menu) { await tick(); document.querySelector(`#m-${id} [role=menuitem]`)?.focus(); }
  }
  function fecharMenu(focar = true) {
    const id = menu; menu = null;
    if (focar && id) document.getElementById(`mb-${id}`)?.focus();
  }
  function teclaMenu(e) {
    const itens = [...e.currentTarget.querySelectorAll('[role=menuitem]')];
    const i = itens.indexOf(document.activeElement);
    if (e.key === 'ArrowDown') itens[(i + 1) % itens.length].focus();
    else if (e.key === 'ArrowUp') itens[(i - 1 + itens.length) % itens.length].focus();
    else if (e.key === 'Home') itens[0].focus();
    else if (e.key === 'End') itens[itens.length - 1].focus();
    else if (e.key === 'Escape') fecharMenu();
    else if (e.key === 'Tab') { fecharMenu(false); return; }
    else return;
    e.preventDefault();
  }

  async function renomear(b) {
    fecharMenu(false);
    editando = b.id; nomeNovo = b.nome || titulo(b);
    await tick(); campo?.select();
  }
  async function salvarNome(b) {
    if (editando !== b.id) return;
    editando = null;
    const nome = nomeNovo.trim();
    if (nome === (b.nome || titulo(b))) return;
    const r = await invoke('backup_renomear', { id: b.id, nome }).catch(() => null);
    if (r) lista = lista.map(x => (x.id === b.id ? r : x));
    else avisar('Couldn’t rename the backup.', { erro: true });
  }

  async function exportar(b) {
    fecharMenu(false);
    const sugestao = b.nome || `K86 backup ${new Date(b.criado).toISOString().slice(0, 16).replace('T', ' ').replace(':', '-')}`;
    const r = await invoke('backup_exportar', { id: b.id, sugestao }).catch(() => null);
    if (r?.cancelado) return;
    if (r?.ok) avisar(`Exported to ${r.arquivo}.`);
    else avisar('Couldn’t write the file. Try another folder.', { erro: true });
  }

  async function importar() {
    const r = await invoke('backup_importar').catch(() => null);
    if (r?.cancelado) return;
    if (r?.ok) { await carregar(); avisar(`Imported ${titulo(r.backup)}.`); }
    else avisar(r?.erro ?? 'Couldn’t open the file.', { erro: true });
  }

  // delete disappears at once and only goes to disk after 10 s, to leave time to undo
  const PRAZO = 10000;
  let pausado = $state(false);
  function confirmarApagar() {
    if (!apagado) return;
    clearTimeout(apagado.t);
    invoke('backup_apagar', { id: apagado.b.id }).catch(() => {});
    apagado = null;
  }
  function apagar(b) {
    fecharMenu(false);
    confirmarApagar();
    if (aberto === b.id) aberto = null;
    lista = lista.filter(x => x.id !== b.id);
    apagado = { b, resta: PRAZO };
    correr();
    avisar(`Deleted “${titulo(b)}”`, { apagou: true, desfazer: () => {
      if (!apagado) return;
      clearTimeout(apagado.t);
      lista = [...lista, apagado.b].sort((x, y) => y.criado - x.criado);
      apagado = null; aviso = null;
    } });
  }

  function expirar() { confirmarApagar(); if (aviso?.apagou) aviso = null; }
  function correr() {
    if (!apagado) return;
    pausado = false; apagado.inicio = performance.now();
    apagado.t = setTimeout(expirar, apagado.resta);
  }
  // pointer or focus on the notice line hold the timer (WCAG 2.2.1)
  function pausar() {
    if (!apagado || pausado) return;
    clearTimeout(apagado.t); pausado = true;
    apagado.resta = Math.max(2000, apagado.resta - (performance.now() - apagado.inicio));
  }
  function retomar() { if (pausado) correr(); }

  function desfazer() { const f = aviso?.desfazer; aviso = null; f?.(); }

  async function deReset() {
    if (!ultimo) return;
    abrirRestore(ultimo.id);
    aberto = ultimo.id;
    await tick();
    document.getElementById(`row-${ultimo.id}`)?.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
  }

  onMount(() => {
    carregar();
    const fora = e => { if (menu && !e.target.closest('.menu-caixa')) fecharMenu(false); };
    document.addEventListener('pointerdown', fora);
    const sair = aoEvento(ev => { if (ev.t === 'reset') carregar(); });
    return () => { document.removeEventListener('pointerdown', fora); sair(); confirmarApagar(); };
  });
</script>

<div class="mx-auto flex w-full max-w-[720px] flex-col gap-8 pt-6">
  <!-- Factory reset reported by the keyboard -->
  <div class="reveal" class:on={ui.reset && ultimo}><div>
    <div class="flex items-center justify-between gap-4 rounded-lg border-2 border-slate-950 bg-white px-4 py-3" role="status">
      <p class="text-[15px]">The keyboard was reset to factory settings. Lighting and debounce changed, and the color drawings were erased.</p>
      <div class="flex flex-none items-center gap-4">
        <button type="button" class="lnk" onclick={() => (ui.reset = false)}>Not now</button>
        <button type="button" class="btn pri" onclick={deReset}>Restore…</button>
      </div>
    </div>
  </div></div>

  <!-- Save -->
  <section class="flex flex-col gap-3" aria-label="New backup">
    <div class="flex flex-wrap items-center gap-x-6 gap-y-3">
      <button type="button" class="btn pri com-ack tabular min-w-[200px]" disabled={off || !!fazendo} onclick={fazerBackup}
              aria-describedby="bkApoio">{rotuloBackup}<span class="btn-ack"><Ack a={ack.backup} /></span></button>
      <label class="flex cursor-pointer items-center gap-3 text-[15px]">
        <input type="checkbox" class="cb" bind:checked={desenhos} disabled={!!fazendo} aria-describedby="bkDesenhos">
        Include color drawings
      </label>
    </div>
    <p id="bkApoio" class="text-[13px] text-slate-600">
      {#if off}Connect the keyboard to back up or restore.
      {:else}Saves lighting, keys &amp; Fn, macros and options. Screen images stay out: the keyboard can’t send them back.{/if}
    </p>
    <p id="bkDesenhos" class="-mt-2 text-[13px] text-slate-600" class:invisible={!desenhos}>The keyboard lights flash for about 5 seconds while the drawings are read.</p>
  </section>

  <!-- List -->
  <section aria-labelledby="bkLista">
    <div class="mb-2 flex items-baseline justify-between">
      <h2 id="bkLista" class="text-[15px] font-semibold">Saved backups</h2>
      <button type="button" class="lnk ic" disabled={!!fazendo} onclick={importar}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 2.5V10M5.2 7.3L8 10l2.8-2.7M3 9v3.5a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1V9"/></svg>Import file…</button>
    </div>

    <div class="reveal" class:on={!!aviso || desfazendoAgora}><div>
      <div class="mb-3 flex items-center gap-4 text-[15px]" role="status" aria-live="polite"
           onpointerenter={pausar} onpointerleave={retomar} onfocusin={pausar} onfocusout={retomar}>
        {#if desfazendoAgora}<span class="tabular">Undoing… {pctUndo}%</span>{/if}
        {#if aviso?.erro}<svg class="h-4 w-4 flex-none" viewBox="0 0 16 16" fill="none" stroke="#020617" stroke-width="2" stroke-linecap="round" aria-hidden="true"><circle cx="8" cy="8" r="6.5"/><path d="M8 4.5v4.2M8 11.2v.1"/></svg>{/if}
        <span class:font-semibold={aviso?.erro}>{aviso?.texto ?? ''}</span>
        {#if aviso?.apagou}{#key aviso}<span class="prazo" class:parado={pausado} style="--prazo: {PRAZO}ms" aria-hidden="true"><i></i></span>{/key}{/if}
        {#if aviso?.desfazer}<button type="button" class="lnk" disabled={!!fazendo} onclick={desfazer}>Undo</button>{/if}
      </div>
    </div></div>

    {#if !lista.length}
      <p class="border-y border-slate-200 py-4 text-[15px] text-slate-700" transition:abrir={{ duration: 260 }}>No backups yet.</p>
    {:else}
      <ul class="flex flex-col border-y border-slate-200" transition:abrir={{ duration: 260 }}>
        {#each lista as b (b.id)}
          {@const sel = aberto === b.id}
          <li id="row-{b.id}" class="item" class:sel transition:abrir={{ duration: 260 }}>
            <div class="grid grid-cols-[1fr_auto_auto] items-center gap-3 py-3">
              <div class="min-w-0">
                {#if editando === b.id}
                  <input bind:this={campo} bind:value={nomeNovo} class="nome" maxlength="60" aria-label="Backup name"
                         onkeydown={e => { if (e.key === 'Enter') salvarNome(b); if (e.key === 'Escape') { editando = null; document.getElementById(`mb-${b.id}`)?.focus(); } }}
                         onblur={() => salvarNome(b)}>
                {:else}
                  <p class="flex min-w-0 items-center gap-2 text-[15px] font-semibold">{#if b.auto}<svg class="relogio" viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="6"/><path d="M8 4.8V8l2.2 1.4"/></svg>{/if}<span class="truncate">{titulo(b)}</span></p>
                {/if}
                <p class="truncate text-[13px] text-slate-600">{linha2(b)}</p>
              </div>
              <button type="button" class="btn" class:invisible={sel} disabled={off || !!fazendo} aria-expanded={sel}
                      aria-controls="rs-{b.id}" onclick={() => abrirRestore(b.id)}>Restore…</button>
              <div class="menu-caixa relative">
                <button type="button" id="mb-{b.id}" class="dots" aria-label="More for {titulo(b)}" aria-haspopup="menu"
                        aria-expanded={menu === b.id} disabled={restaurando === b.id}
                        onclick={e => abrirMenu(b.id, e.detail === 0)}>
                  <svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="3.5" cy="8" r="1.3"/><circle cx="8" cy="8" r="1.3"/><circle cx="12.5" cy="8" r="1.3"/></svg>
                </button>
                <div id="m-{b.id}" class="menu" class:open={menu === b.id} class:kb={menuTeclado} role="menu" tabindex="-1"
                     aria-labelledby="mb-{b.id}" onkeydown={teclaMenu}>
                  <button type="button" role="menuitem" tabindex="-1" onclick={() => renomear(b)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10.5 2.8l2.7 2.7-7.4 7.4H3.1v-2.7z"/></svg>Rename</button>
                  <button type="button" role="menuitem" tabindex="-1" onclick={() => exportar(b)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 10V2.5M5.2 5.2L8 2.5l2.8 2.7M3 9v3.5a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1V9"/></svg>Export…</button>
                  <hr aria-hidden="true">
                  <button type="button" role="menuitem" tabindex="-1" class="perigo" onclick={() => apagar(b)}>
                    <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.5 4.5h11M6 4.5V3h4v1.5M4 4.5l.7 9h6.6l.7-9"/></svg>Delete
                  </button>
                </div>
              </div>
            </div>

            <div class="reveal" class:on={sel}><div>
              <div id="rs-{b.id}" class="flex flex-col gap-4 pb-4 pt-1" inert={!sel}>
                <fieldset>
                  <legend class="sr-only">Parts to restore</legend>
                  <div class="grid grid-cols-2 gap-x-6 gap-y-3">
                    {#each PARTES as [k, nome, det]}
                      <label class="flex cursor-pointer items-start gap-3">
                        <input type="checkbox" class="cb mt-0.5" bind:checked={partes[k]} disabled={!!fazendo}>
                        <span class="flex flex-col"><span class="flex items-center gap-2 text-[15px]"><svg class="parte" viewBox="0 0 20 20" aria-hidden="true">{@html ICONE_PARTE[k]}</svg>{nome}</span>
                          {#if k === 'macros' && !b.macros && partes.macros}
                            <span class="alerta text-[13px]"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 2l6.5 11.5h-13z"/><path d="M8 6.5v3M8 11.5v.1"/></svg>Erases the macros on the keyboard</span>
                          {:else}
                            <span class="text-[13px] text-slate-600">{det(b)}</span>
                          {/if}
                        </span>
                      </label>
                    {/each}
                  </div>
                </fieldset>
                <p class="text-[13px] text-slate-600">
                  {#if nPartes}Overwrites {sobrescreve} on the keyboard. Your current setup is saved first.{/if}
                  {#if partes.luz && b.desenhos}Lights flash while drawings are written.{/if}
                </p>
                <div class="-mt-1 flex items-center gap-4">
                  <button type="button" class="btn pri tabular min-w-[176px]" disabled={off || !nPartes || !!fazendo}
                          onclick={() => restaurar(b.id)}>{restaurando === b.id ? rotuloRestaurando : rotuloRestore}</button>
                  <button type="button" class="lnk" disabled={!!fazendo} onclick={() => (aberto = null)}>Cancel</button>
                </div>
              </div>
            </div></div>
          </li>
        {/each}
      </ul>
    {/if}
  </section>
</div>

<style>
  .btn { position: relative; display: inline-flex; align-items: center; justify-content: center; height: 40px; padding: 0 16px; border-radius: 8px; white-space: nowrap;
         border: 2px solid #64748b; background: #fff; color: #020617; font-size: 15px; font-weight: 600; transition: border-color .15s var(--ease), background .15s var(--ease), opacity .2s var(--ease); }
  .btn:hover:not(:disabled) { border-color: #020617; }
  .btn.pri { background: #020617; border-color: #020617; color: #f8fafc; }
  .btn.pri:hover:not(:disabled) { background: #1e293b; border-color: #1e293b; }
  .btn:active:not(:disabled) { transform: scale(.98); }
  .btn:disabled { cursor: default; color: #64748b; border-color: #cbd5e1; background: #fff; }
  .btn.pri:disabled { color: #f8fafc; background: #475569; border-color: #475569; }

  .lnk { font-size: 15px; font-weight: 600; color: #020617; text-decoration: underline; text-decoration-color: #94a3b8; text-underline-offset: 4px;
         padding: 8px 0; transition: text-decoration-color .15s var(--ease); }
  .lnk:hover:not(:disabled) { text-decoration-color: #020617; }
  .lnk:disabled { color: #64748b; cursor: default; }
  .lnk.ic { display: inline-flex; align-items: center; gap: 6px; }
  .lnk.ic svg { width: 16px; height: 16px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }

  /* list row; when open, it gets a light background that extends past the column, like the Knob rows */
  .item { position: relative; }
  .item + .item { border-top: 1px solid #e2e8f0; }
  .item::before { content: ''; position: absolute; inset: 0 -12px; border-radius: 10px; background: rgba(255,255,255,.75); box-shadow: 0 0 0 1px #e2e8f0;
                  opacity: 0; transition: opacity .25s var(--ease); pointer-events: none; }
  .item.sel::before { opacity: 1; }
  .item.sel, .item.sel + .item { border-top-color: transparent; }
  .item > * { position: relative; }

  .nome { width: 100%; height: 30px; margin: -4px 0 -2px -8px; padding: 0 8px; border: 2px solid #020617; border-radius: 6px; background: #fff;
          font: inherit; font-size: 15px; font-weight: 600; color: #020617; }
  .nome:focus { outline: none; }

  .dots { width: 40px; height: 40px; display: grid; place-items: center; border-radius: 8px; color: #334155; transition: background .15s var(--ease), color .15s var(--ease); }
  .dots:hover:not(:disabled), .dots[aria-expanded="true"] { background: rgba(15,23,42,.07); color: #020617; }
  .dots:disabled { color: #cbd5e1; }
  .dots svg { width: 16px; height: 16px; fill: currentColor; }

  /* floating menu: the same recipe as the choice list (Pick) */
  .menu { position: absolute; right: 0; top: calc(100% + 4px); z-index: 30; min-width: 160px; padding: 4px; display: flex; flex-direction: column;
          background: #fff; border: 1px solid #e2e8f0; border-radius: 10px;
          box-shadow: 0 12px 32px -8px rgba(15,23,42,.18), 0 2px 6px -2px rgba(15,23,42,.08);
          opacity: 0; transform: translateY(-4px) scale(.98); transform-origin: top right; visibility: hidden; pointer-events: none;
          transition: opacity .16s var(--ease), transform .18s var(--ease), visibility 0s .18s; }
  .menu.open { opacity: 1; transform: none; visibility: visible; pointer-events: auto; transition: opacity .16s var(--ease), transform .18s var(--ease); }
  .menu:focus { outline: none; }
  .menu button { display: flex; align-items: center; gap: 8px; height: 36px; padding: 0 12px; border-radius: 6px; text-align: left; font-size: 15px; color: #020617; transition: background .12s var(--ease); }
  .menu button svg { width: 14px; height: 14px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .menu button:hover, .menu button:focus { background: #f1f5f9; outline: none; }
  .menu.kb button:focus-visible { box-shadow: inset 0 0 0 2px #020617; }
  .menu hr { border: 0; border-top: 1px solid #e2e8f0; margin: 4px 2px; }

  /* danger: the only non-slate color besides the LED light; only on actions that delete or overwrite (red-700, 6.5:1) */
  .menu .perigo { color: #b91c1c; }
  .menu .perigo:hover, .menu .perigo:focus { background: #fef2f2; }
  .menu.kb .perigo:focus-visible { box-shadow: inset 0 0 0 2px #b91c1c; }
  .alerta svg { width: 14px; height: 14px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .parte { width: 16px; height: 16px; flex: none; fill: none; stroke: #475569; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .relogio { width: 14px; height: 14px; flex: none; fill: none; stroke: #475569; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .alerta { display: flex; align-items: flex-start; gap: 6px; color: #b91c1c; }
  .alerta svg { margin-top: 2px; }

  /* time left to undo the Delete; pauses with the pointer over it */
  .prazo { width: 64px; height: 3px; border-radius: 2px; background: #e2e8f0; overflow: hidden; flex: none; }
  .prazo i { display: block; height: 100%; background: #020617; transform-origin: left; animation: prazo var(--prazo) linear forwards; }
  .prazo.parado i { animation-play-state: paused; }
  @keyframes prazo { from { transform: scaleX(1); } to { transform: scaleX(0); } }
  @media (prefers-reduced-motion: reduce) { .prazo { display: none; } }
</style>
