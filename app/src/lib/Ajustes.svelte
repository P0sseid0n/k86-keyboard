<script>
  import { invoke } from '@tauri-apps/api/core';
  import { A, salvar } from './ajustes.svelte.js';

  let dlg = $state();
  // lives in Rust: it decides what the close button does
  let bandeja = $state(true);
  // lives in the Windows registry (the user's Run key)
  let iniciar = $state(false);
  let atualizacao = $state(true), versao = $state('');

  function aplicar(c) {
    bandeja = c.fechar_bandeja;
    iniciar = c.iniciar_windows;
    atualizacao = c.procurar_atualizacao;
  }
  async function lerConfig() {
    const c = await invoke('config_ler').catch(() => null);
    if (c) aplicar(c);
  }
  async function alternarBandeja() {
    const antes = bandeja;
    bandeja = !bandeja;
    const c = await invoke('config_mudar', { chave: 'fechar_bandeja', valor: bandeja }).catch(() => null);
    if (c) aplicar(c); else bandeja = antes;
  }
  async function alternarIniciar() {
    const antes = iniciar;
    iniciar = !iniciar;
    const c = await invoke('config_mudar', { chave: 'iniciar_windows', valor: iniciar }).catch(() => null);
    if (c) aplicar(c); else iniciar = antes;
  }

  async function alternarAtualizacao() {
    const antes = atualizacao;
    atualizacao = !atualizacao;
    const c = await invoke('config_mudar', { chave: 'procurar_atualizacao', valor: atualizacao }).catch(() => null);
    if (c) aplicar(c); else atualizacao = antes;
  }

  async function abrir() {
    lerConfig(); dlg.showModal();
    if (!versao) versao = await invoke('versao').catch(() => '');
  }
  function fechar() { dlg.close(); }
  // clicking the dark background (outside the panel) closes it
  function fora(e) { if (e.target === dlg) fechar(); }
</script>

<button class="engrenagem" aria-label="Settings" title="Settings" aria-haspopup="dialog" onclick={abrir}>
  <svg viewBox="0 0 20 20" aria-hidden="true">
    <circle cx="10" cy="10" r="2.6"/>
    <path d="M8.6 2.5h2.8l.4 2.1 1.5.9 2-.8 1.4 2.4-1.6 1.4v1.8l1.6 1.4-1.4 2.4-2-.8-1.5.9-.4 2.1H8.6l-.4-2.1-1.5-.9-2 .8-1.4-2.4 1.6-1.4V9.1L3.3 7.7l1.4-2.4 2 .8 1.5-.9z"/>
  </svg>
</button>

<dialog bind:this={dlg} class="ajustes" aria-labelledby="ajustes-titulo" onclick={fora}>
  <div class="glass g-panel painel">
    <header class="flex items-center justify-between pb-5">
      <h2 id="ajustes-titulo" class="text-[20px] font-semibold">Settings</h2>
      <button class="x" aria-label="Close" title="Close" onclick={fechar}>
        <svg viewBox="0 0 10 10" aria-hidden="true"><path d="M.5.5l9 9M9.5.5l-9 9"/></svg>
      </button>
    </header>

    <div class="colunas">
      <div class="flex flex-col gap-3">
        <div class="flex items-baseline justify-between">
          <label for="veu" class="text-[15px]">Background opacity</label>
          <output for="veu" class="tabular text-[15px] text-slate-700">{A.veu}%</output>
        </div>
        <input id="veu" type="range" min="0" max="100" step="5" bind:value={A.veu} onchange={salvar}
               class="faixa" style="--p: {A.veu}%" aria-describedby="veu-apoio">
        <p id="veu-apoio" class="text-[13px] text-slate-600">Lower shows more of the blurred desktop behind the window.</p>
      </div>
      <div class="flex flex-col gap-3">
        <button class="linha" role="switch" aria-checked={bandeja} aria-describedby="bandeja-apoio" onclick={alternarBandeja}>
          <span class="text-[15px]">Close to tray</span>
          <span class="sw" aria-hidden="true"></span>
        </button>
        <p id="bandeja-apoio" class="text-[13px] text-slate-600">
          {bandeja ? 'Closing the window keeps K86 running in the tray, so the knob keeps working.' : 'Closing the window quits K86.'}
        </p>
        <button class="linha mt-3" role="switch" aria-checked={iniciar} aria-describedby="iniciar-apoio" onclick={alternarIniciar}>
          <span class="text-[15px]">Start with Windows</span>
          <span class="sw" aria-hidden="true"></span>
        </button>
        <p id="iniciar-apoio" class="text-[13px] text-slate-600">
          {iniciar ? 'K86 opens in the tray when you sign in, with no window.' : 'Open K86 yourself after signing in.'}
        </p>
        <button class="linha mt-3" role="switch" aria-checked={atualizacao} aria-describedby="atualizacao-apoio" onclick={alternarAtualizacao}>
          <span class="text-[15px]">Check for updates</span>
          <span class="sw" aria-hidden="true"></span>
        </button>
        <p id="atualizacao-apoio" class="text-[13px] text-slate-600">
          {atualizacao ? 'Asks GitHub for the latest release when K86 starts. Nothing else is sent.' : 'K86 never connects to the internet.'}
          {#if versao}<span class="tabular">Version {versao}.</span>{/if}
        </p>
      </div>
    </div>
  </div>
</dialog>

<style>
  .engrenagem { width: 46px; height: 36px; display: grid; place-items: center; color: #334155; transition: background .15s var(--ease), color .15s var(--ease); }
  .engrenagem:hover { background: rgba(15,23,42,.07); color: #020617; }
  .engrenagem:active { background: rgba(15,23,42,.12); }
  .engrenagem:focus-visible { outline-offset: -2px; }
  .engrenagem svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 1.4; stroke-linejoin: round; transition: transform .35s var(--ease); }
  .engrenagem:hover svg { transform: rotate(30deg); }

  .ajustes { margin: auto; padding: 0; border: 0; background: transparent; overflow: visible; color: #020617;
             opacity: 0; transform: translateY(8px) scale(.98);
             transition: opacity .2s var(--ease), transform .25s var(--ease), overlay .25s allow-discrete, display .25s allow-discrete; }
  .ajustes[open] { opacity: 1; transform: none; }
  @starting-style { .ajustes[open] { opacity: 0; transform: translateY(8px) scale(.98); } }
  /* no dimming of the background: the slider has to show the effect right away, with nothing on top */
  .ajustes::backdrop { background: transparent; }
  .painel { box-shadow: inset 0 1px 0 rgba(255,255,255,.95), 0 0 0 1px rgba(15,23,42,.08), 0 24px 48px -12px rgba(15,23,42,.28); }

  /* more opaque than the panels' glass: what sits behind the modal must not compete with the text */
  .painel { width: 720px; padding: 20px 24px 24px; background: linear-gradient(180deg, rgba(255,255,255,.94), rgba(255,255,255,.88)); }

  .colunas { display: grid; grid-template-columns: 1fr 1fr; }
  .colunas > :first-child { padding-right: 24px; }
  .colunas > :last-child { padding-left: 24px; border-left: 1px solid #e2e8f0; }

  .x { width: 32px; height: 32px; margin-right: -8px; display: grid; place-items: center; border-radius: 6px; color: #334155; transition: background .15s var(--ease), color .15s var(--ease); }
  .x:hover { background: rgba(15,23,42,.07); color: #020617; }
  .x svg { width: 10px; height: 10px; fill: none; stroke: currentColor; stroke-width: 1.2; }

  .linha { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 24px; text-align: left; }
  .linha:hover .sw { border-color: #475569; }
  .linha[aria-checked="true"] .sw { background: #020617; border-color: #020617; }
  .linha[aria-checked="true"] .sw::after { transform: translateX(20px); background: #f8fafc; }

  .faixa { -webkit-appearance: none; appearance: none; width: 100%; height: 24px; background: transparent; cursor: pointer; margin: 0; }
  .faixa::-webkit-slider-runnable-track { height: 6px; border-radius: 3px;
    background: linear-gradient(to right, #020617 var(--p), rgba(100,116,139,.28) var(--p)); }
  .faixa::-webkit-slider-thumb { -webkit-appearance: none; width: 20px; height: 20px; margin-top: -7px; border-radius: 999px;
    background: #fff; border: 2px solid #020617; box-shadow: 0 1px 3px rgba(15,23,42,.2); transition: transform .2s var(--spring); }
  .faixa:active::-webkit-slider-thumb { transform: scale(1.15); }
  .faixa:focus-visible { outline: none; }
  .faixa:focus-visible::-webkit-slider-thumb { outline: 2px solid #020617; outline-offset: 2px; }
</style>
