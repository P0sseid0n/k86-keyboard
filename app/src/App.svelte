<script>
  import { onMount, tick } from 'svelte';
  import { S, ui, iniciar } from './lib/k86.svelte.js';
  import Perfil from './lib/Perfil.svelte';
  import Conexao from './lib/Conexao.svelte';
  import Atualizacao from './lib/Atualizacao.svelte';
  import Inicio from './lib/Inicio.svelte';
  import Knob from './lib/Knob.svelte';
  import Backup from './lib/Backup.svelte';
  import Tela from './lib/Tela.svelte';
  import Luz from './lib/Luz.svelte';
  import Janela from './lib/Janela.svelte';
  import Ajustes from './lib/Ajustes.svelte';
  import { A } from './lib/ajustes.svelte.js';
  import { voar, pousar, pedirOnda } from './lib/camera.js';

  const SECOES = [
    ['inicio', 'Home', '<path d="M3 9.5L10 3.5l7 6V16a1 1 0 0 1-1 1h-3.5v-4.5h-5V17H4a1 1 0 0 1-1-1z"/>'],
    ['luz', 'Lighting', '<circle cx="10" cy="10" r="3.2"/><path d="M10 2v2M10 16v2M2 10h2M16 10h2M4.3 4.3l1.4 1.4M14.3 14.3l1.4 1.4M4.3 15.7l1.4-1.4M14.3 5.7l1.4-1.4"/>'],
    ['tela', 'Screen', '<rect x="2.5" y="4" width="15" height="10" rx="1.5"/><path d="M7 17h6"/>'],
    ['teclas', 'Keys & Fn', '<rect x="3" y="3" width="14" height="14" rx="2.5"/><path d="M3 13.5h14M8 7.5h4"/>'],
    ['knob', 'Knob', '<circle cx="10" cy="10" r="7"/><path d="M10 5.5V9"/>'],
    ['macros', 'Macros', '<rect x="2.5" y="5.5" width="5" height="5" rx="1.2"/><rect x="12.5" y="5.5" width="5" height="5" rx="1.2"/><path d="M8.5 8h3M10.3 6.8L11.5 8l-1.2 1.2M5 14.5h10"/>'],
    ['backup', 'Backup', '<path d="M10 3v9M6.5 8.5L10 12l3.5-3.5M3.5 13v2.5a1 1 0 0 0 1 1h11a1 1 0 0 0 1-1V13"/>'],
  ];
  const ORDEM = SECOES.map(s => s[0]);
  const NOMES = Object.fromEntries(SECOES.map(s => [s[0], s[1]]));

  let app = $state(), spill = $state(), pronto = $state(false);
  let atual = $state('inicio'), outra = $state('');
  let links = $state([]), indY = $state(0);
  let main, pgInicio, pgKnob, pgBackup, pgTela, pgLuz, pgOutra;
  const PROPRIAS = ['inicio', 'knob', 'backup', 'tela', 'luz'];
  const pagina = sec => (sec === 'inicio' ? pgInicio : sec === 'knob' ? pgKnob : sec === 'backup' ? pgBackup : sec === 'tela' ? pgTela : sec === 'luz' ? pgLuz : pgOutra);

  const off = $derived(S.conn === 'off');
  // keyboard reset: on Backup, the snapshot's keys go dark and light up one by one (every time you go there)
  $effect(() => { if (ui.reset && atual === 'backup') pedirOnda('apaga'); });

  onMount(async () => {
    pronto = true;
    await tick(); moverIndicador();
    await iniciar();
  });

  function moverIndicador() {
    const a = links[ORDEM.indexOf(atual)];
    if (a) indY = a.offsetTop;
  }

  function irPara(sec) {
    if (sec === atual || ui.travado) return; // a send to the screen is in progress
    const desce = ORDEM.indexOf(sec) > ORDEM.indexOf(atual);
    const sai = desce ? 'out-up' : 'out-down', entra = desce ? 'out-down' : 'out-up';
    const de = atual;
    atual = sec; moverIndicador();
    if (!PROPRIAS.includes(sec)) outra = NOMES[sec];
    const mostra = pagina(sec), esconde = pagina(de);
    pousar();
    // Keys and Macros share the same page: only the camera slides
    if (mostra === esconde) {
      mostra.style.transition = 'none';
      if (!voar({ de, para: sec, esconde, mostra, ref: pgInicio.querySelector('#kb'), main })) mostra.style.transition = '';
      return;
    }
    // the incoming page is measured already in place (without out-*) so the camera knows where it ends
    mostra.style.transition = 'none'; mostra.classList.remove('out-up', 'out-down');
    const voou = voar({ de, para: sec, esconde, mostra, ref: pgInicio.querySelector('#kb'), main });
    esconde.classList.remove('out-up', 'out-down'); esconde.classList.add(sai, 'pointer-events-none');
    esconde.setAttribute('inert', '');
    if (!voou) {
      mostra.classList.add(entra);
      void mostra.offsetWidth;
      mostra.style.transition = '';
    }
    mostra.classList.remove('out-up', 'out-down', 'pointer-events-none');
    mostra.removeAttribute('inert');
  }
</script>

<div bind:this={app} class="relative flex h-full w-full overflow-hidden" style="background: rgb(248 250 252 / {A.veu}%)">
  <canvas bind:this={spill} id="spill" class:fora={atual !== 'inicio'} width="160" height="100" aria-hidden="true"></canvas>

  <div class="relative flex flex-none py-3 pl-3">
    <div data-tauri-drag-region class="absolute inset-x-0 top-0 h-3"></div>
    <aside class="glass g-side flex w-[240px] flex-none flex-col px-4 pb-5 pt-6">
      <div data-tauri-drag-region class="px-3 pb-6 text-[20px] font-semibold tracking-tight">K86</div>
      <nav class="nav relative flex flex-col gap-1 text-[15px]" aria-label="Sections">
        <span class="nav-ind absolute left-0 top-0 h-[38px] w-full rounded-md" style="transform: translateY({indY}px)" aria-hidden="true"></span>
        {#each SECOES as [sec, nome, icone], i}
          <a href="#{sec}" bind:this={links[i]} class="relative rounded-md px-3 py-2 leading-[22px]"
             aria-current={atual === sec ? 'page' : undefined} aria-disabled={ui.travado && atual !== sec ? 'true' : undefined}
             style="color: {atual === sec ? '#020617' : ui.travado ? '#64748b' : '#cbd5e1'}; cursor: {ui.travado && atual !== sec ? 'default' : ''}"
             onclick={e => { e.preventDefault(); irPara(sec); }}>
            <svg class="ni" viewBox="0 0 20 20" aria-hidden="true">{@html icone}</svg>{nome}
            {#if sec === 'backup' && ui.reset}<span class="ml-auto h-2 w-2 rounded-full bg-current" aria-hidden="true"></span><span class="sr-only">(keyboard was reset)</span>{/if}
          </a>
        {/each}
      </nav>
      <div class="flex-1"></div>

      <Atualizacao />

      <div class="reveal" class:on={!off}><Perfil /></div>

      <div class="reveal" class:on={S.eco && !off}><div>
        <div class="flex items-center gap-3 px-3 pb-3">
          <svg viewBox="0 0 20 20" class="h-5 w-5 flex-none" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2" y="6" width="14" height="8" rx="1.5"/><path d="M18 9v2"/><path d="M5 9v2"/></svg>
          <span class="text-[15px] leading-tight">Power saving</span>
        </div>
      </div></div>

      <Conexao />
    </aside>
  </div>

  <main bind:this={main} class="relative flex-1 overflow-hidden">
    <div data-tauri-drag-region class="absolute inset-x-0 top-0 z-10 flex h-9 justify-end">
      <Ajustes />
      <Janela />
    </div>
    <div bind:this={pgInicio} class="page absolute inset-0 overflow-y-auto">
      <div class="mx-auto flex min-h-full max-w-[1180px] flex-col gap-7 px-12 pb-3 pt-10">
        {#if pronto}<Inicio {spill} {app} {irPara} ativa={atual === 'inicio'} />{/if}
      </div>
    </div>

    <div bind:this={pgKnob} class="page out-down pointer-events-none absolute inset-0 overflow-y-auto" inert>
      <div class="flex flex-col px-12 pb-10 pt-10">
        <h1 class="text-[20px] font-semibold">Knob</h1>
        {#if pronto}<Knob />{/if}
      </div>
    </div>

    <div bind:this={pgLuz} class="page out-down pointer-events-none absolute inset-0 overflow-y-auto" inert>
      <div class="flex flex-col px-12 pb-10 pt-10">
        {#if pronto}<Luz {irPara} ativa={atual === 'luz'} />{/if}
      </div>
    </div>

    <div bind:this={pgTela} class="page out-down pointer-events-none absolute inset-0 overflow-y-auto" inert>
      <div class="flex flex-col px-12 pb-10 pt-10">
        {#if pronto}<Tela />{/if}
      </div>
    </div>

    <div bind:this={pgBackup} class="page out-down pointer-events-none absolute inset-0 overflow-y-auto" inert>
      <div class="flex flex-col px-12 pb-10 pt-10">
        <!-- right of the title, the place where the keyboard (camera.js) lands: the snapshot of what will be saved -->
        <div class="flex items-start justify-between gap-6">
          <h1 class="text-[20px] font-semibold">Backup</h1>
          <div class="kb-backup h-[136px] w-[380px] flex-none" aria-hidden="true"></div>
        </div>
        {#if pronto}<Backup />{/if}
      </div>
    </div>

    <div bind:this={pgOutra} class="page out-down pointer-events-none absolute inset-0 px-12 pt-10" inert>
      <h1 class="text-[20px] font-semibold">{outra}</h1>
      <p class="mt-2 max-w-[560px] text-[15px] text-slate-700">Not in the app yet. The keyboard supports it and the commands are documented in the project’s PROTOCOL.md, so this section can be built on top of them.</p>
    </div>
  </main>
</div>
