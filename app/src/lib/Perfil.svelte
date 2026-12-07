<script>
  import { onMount } from 'svelte';
  import { S, ui, ack, trocarPerfil, aoEvento, desenho } from './k86.svelte.js';
  import Ack from './Ack.svelte';

  let caixa;
  let msg = $state(''), perfilMsg = $state(1), visivel = $state(false);
  const N = { t: 0, resta: 0, inicio: 0, pausado: false };

  const segura = () => caixa?.matches(':hover') || !!caixa?.querySelector(':focus-visible');

  function mostrar(n, mudou) {
    if (!mudou) return;
    perfilMsg = n;
    msg = mudou.n ? `${mudou.n} ${mudou.n === 1 ? 'key changed' : 'keys changed'}` : 'No keys changed';
    visivel = true;
    desenho.atual?.afundar(mudou.teclas, 90);
    N.resta = 4000; rodar();
  }
  function rodar() {
    clearTimeout(N.t); N.inicio = performance.now(); N.pausado = false;
    N.t = setTimeout(esconder, N.resta);
    if (segura()) pausar(); // WCAG 2.2.1
  }
  function pausar() {
    if (!visivel || N.pausado) return;
    clearTimeout(N.t); N.pausado = true;
    N.resta = Math.max(1500, N.resta - (performance.now() - N.inicio));
  }
  function retomar() { if (N.pausado && !segura()) rodar(); }
  function esconder() { clearTimeout(N.t); visivel = false; }

  async function escolher(n) {
    if (ui.ocupado || ui.bloqueio || n === S.perfil) return;
    desenho.atual?.piscar();
    const r = await trocarPerfil(n);
    if (r?.ok) mostrar(n, r.mudou);
  }

  onMount(() => {
    const tecla = e => { if (e.key === 'Escape' && visivel) esconder(); };
    addEventListener('keydown', tecla);
    const sair = aoEvento(ev => {
      if (ev.t === 'aviso' && ev.o === 'perfil') { desenho.atual?.piscar(); mostrar(ev.estado.perfil, ev.mudou); }
    });
    return () => { removeEventListener('keydown', tecla); sair(); };
  });
</script>

<div bind:this={caixa} role="group" aria-labelledby="pfTitulo" onpointerenter={pausar} onpointerleave={retomar}
     onfocusin={e => { if (e.target.matches(':focus-visible')) pausar(); }} onfocusout={() => setTimeout(retomar)}>
  <div class="mb-2 flex items-center justify-between px-1">
    <span id="pfTitulo" class="text-[13px] font-semibold">Profile</span>
    <Ack a={ack.perfil} />
  </div>
  <div class="trilho relative grid grid-cols-4" role="radiogroup" aria-label="Profile">
    <span class="ind absolute" style="transform: translateX({(S.perfil - 1) * 100}%)" aria-hidden="true"></span>
    {#each [1, 2, 3, 4] as n}
      {@const on = n === S.perfil}
      <button class="relative h-[34px] rounded-[7px] text-[15px] font-semibold tabular" role="radio" aria-checked={on}
              aria-label="Profile {n}" disabled={ui.ocupado || ui.bloqueio} onclick={() => escolher(n)}
              style="color: {on ? '#020617' : ui.ocupado || ui.bloqueio ? '#cbd5e1' : '#f8fafc'}">{n}</button>
    {/each}
  </div>
  <div class="pf-note mt-2 px-1">
    <p class="apoio text-[13px]" class:off={visivel}>{ui.bloqueio ? 'Can’t change while keys are locked' : 'Key map and Fn layer'}</p>
    <p class="text-[13px] text-slate-50" class:off={!visivel} role="status" aria-live="polite" aria-atomic="true">
      {#if visivel}<span class="sr-only">Profile {perfilMsg}: </span>{msg}{/if}
    </p>
  </div>
  <div class="h-4"></div>
</div>
