<script>
  import { onMount, tick } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { getCurrentWindow, LogicalSize } from '@tauri-apps/api/window';
  import { S, ui, iniciar, trocarPerfil } from './k86.svelte.js';

  const NOME = { cabo: 'Wired', '24g': '2.4G', bt: 'Bluetooth', off: 'Disconnected' };
  const apoio = $derived(
    S.conn === 'off' ? (S.sub || 'Looking for the K86…')
    : S.conn === 'cabo' ? (S.firmware ? `Firmware ${S.firmware}` : 'Reading…')
    : (S.bateria ? `Battery ${S.bateria}%` : 'Battery: reading…'));
  const off = $derived(S.conn === 'off');

  let caixa;


  // the window follows the content's height (the profile selector disappears without a keyboard)
  async function ajustar() {
    await tick();
    if (caixa) getCurrentWindow().setSize(new LogicalSize(272, Math.ceil(caixa.offsetHeight))).catch(() => {});
  }

  function escolher(n) {
    if (ui.ocupado || ui.bloqueio || n === S.perfil) return;
    trocarPerfil(n);
  }

  onMount(() => {
    iniciar();
    const tecla = e => { if (e.key === 'Escape') invoke('esconder_bandeja'); };
    addEventListener('keydown', tecla);
    const obs = new ResizeObserver(ajustar);
    obs.observe(caixa);
    return () => { removeEventListener('keydown', tecla); obs.disconnect(); };
  });
</script>

<div bind:this={caixa} class="g-side bandeja flex flex-col gap-2.5 p-3">
  <div class="flex h-5 items-center gap-2 px-1 text-[13px]" role="status" aria-live="polite">
    <svg viewBox="0 0 20 20" class="h-4 w-4 flex-none" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      {#if S.conn === 'cabo'}<path d="M7 2v4M13 2v4M5 6h10v4a5 5 0 0 1-10 0V6zM10 15v3"/>
      {:else if S.conn === '24g'}<rect x="7" y="9" width="6" height="9" rx="1"/><path d="M10 9V6M6.5 4.5a5 5 0 0 1 7 0M4 2a8.5 8.5 0 0 1 12 0"/>
      {:else if S.conn === 'bt'}<path d="M5.5 6.5l9 7L10 17.5V2.5l4.5 4-9 7"/>
      {:else}<path d="M7 2v4M13 2v4M5 6h10v4a5 5 0 0 1-10 0V6zM10 15v3M2.5 2.5l15 15"/>{/if}
    </svg>
    <span class="font-semibold">{NOME[S.conn]}</span>
    <span class="apoio min-w-0 truncate tabular">{apoio}</span>
  </div>

  {#if !off}
    <div class="flex flex-col gap-1.5">
      <span id="bdPerfil" class="px-1 text-[12px] font-semibold">Profile</span>
      <div class="trilho relative grid grid-cols-4" role="radiogroup" aria-labelledby="bdPerfil">
        <span class="ind absolute" style="transform: translateX({(S.perfil - 1) * 100}%)" aria-hidden="true"></span>
        {#each [1, 2, 3, 4] as n}
          {@const on = n === S.perfil}
          <button class="relative h-[28px] rounded-[7px] text-[14px] font-semibold tabular" role="radio" aria-checked={on}
                  aria-label="Profile {n}" disabled={ui.ocupado || ui.bloqueio} onclick={() => escolher(n)}
                  style="color: {on ? '#020617' : ui.ocupado || ui.bloqueio ? '#cbd5e1' : '#f8fafc'}">{n}</button>
        {/each}
      </div>
    </div>
  {/if}

  <div class="acoes grid grid-cols-2 gap-2">
    <button class="abrir" onclick={() => invoke('abrir_app')}>Open K86</button>
    <button class="sair" onclick={() => invoke('sair')}>Close app</button>
  </div>
</div>

<style>
  /* the whole window is the panel: no corners or margin of its own (Windows rounds it and draws the shadow and acrylic) */
  .bandeja { border-radius: 0; border: 0; -webkit-backdrop-filter: none; backdrop-filter: none;
             background: linear-gradient(180deg, rgba(2,6,23,.84), rgba(15,23,42,.78)); box-shadow: none; user-select: none; }
  .acoes button { height: 26px; border-radius: 6px; font-size: 12px; font-weight: 600;
                  transition: background .15s var(--ease), color .15s var(--ease), transform .1s var(--ease); }
  .acoes button:active { transform: scale(.97); }
  .abrir { background: #f8fafc; color: #020617; }
  .abrir:hover { background: #e2e8f0; }
  .sair { background: rgba(255,255,255,.08); color: #f8fafc; }
  .sair:hover { background: rgba(255,255,255,.16); }
</style>
