<script>
  import { onMount } from 'svelte';
  import { S, K, L, ui, ack, mudarOpcao, aoEvento, desenho, alvoKnob, gestoKnob, ligarBloqueio, desligarBloqueio } from './k86.svelte.js';
  import { criarDesenho } from './desenho.js';
  import { lerLuz, cenasAgora } from './luz.js';
  import Ack from './Ack.svelte';
  import { abrir } from './movimento.js';
  import tela from './tela.gif';

  let { spill, app, irPara, ativa = true } = $props();
  let svg;
  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;

  const off = $derived(S.conn === 'off');
  const OPTS = [['win', 'Win key lock', ['Fn', 'Win']], ['wasd', 'WASD as arrows', null], ['ledoff', 'All lights off', ['Fn', ']']]];
  const TECLAS = { win: ['MetaLeft'], wasd: ['KeyW', 'KeyA', 'KeyS', 'KeyD'], ledoff: [] };

  // the colors of the keys and the side strip, as in the Lighting preview (the background glow stays)
  let toques = [];
  const cenas = $derived(cenasAgora(S.luz, S.lateral, L, () => toques));

  onMount(() => {
    const d = criarDesenho({
      svg, spill, app, tela, abrirTela: () => irPara('tela'),
      viva: {
        cor: () => cenas.teclas,
        lateral: () => cenas.lateral,
        toque: k => { toques = [...toques.slice(-11), { ...k, t0: performance.now() / 1000 }]; },
        spill: true,
      },
      ler: () => ({ off: S.conn === 'off', ledoff: S.ledoff, win: S.win, wasd: S.wasd, caps: S.caps,
                    efeito: lerLuz(S.luz).efeito, rgb: lerLuz(S.luz).rgb, brilho: lerLuz(S.luz).brilho }),
    });
    desenho.atual = d;
    if (S.conn !== 'off') d.ligar();
    const sair = aoEvento(ev => {
      if (ev.t === 'estado' && ev.boot) d.ligar();
      if (ev.t === 'knob') gesto(['left', 'right', 'press'][ev.n]);
      if (ev.t === 'aviso' && ev.teclas?.length) d.afundar(ev.teclas, 0);
    });
    // with the factory map, the knob sends the PC volume keys (they only arrive with the window focused)
    const tecla = e => {
      if (Date.now() - ultimoGesto < 400) return; // the app itself passes the turn to Windows: already animated
      if (e.key === 'AudioVolumeUp') gesto('right');
      if (e.key === 'AudioVolumeDown') gesto('left');
      if (e.key === 'AudioVolumeMute') gesto('press');
    };
    // mouse wheel over the knob: does the same as turning the knob (volume actions only)
    const roda = e => {
      if (!d.noKnob(e.target) || off || alvo.vol === null) return;
      e.preventDefault();
      const dir = e.deltaY < 0 ? 1 : -1;
      gesto(dir > 0 ? 'right' : 'left');
      gestoKnob(K.giro, dir);
    };
    addEventListener('keydown', tecla);
    svg.addEventListener('wheel', roda, { passive: false });
    return () => { sair(); removeEventListener('keydown', tecla); svg.removeEventListener('wheel', roda); d.destruir(); desenho.atual = null; };
  });

  // outside Home the drawing does not animate (the colors are still right when it comes back)
  $effect(() => { desenho.atual?.pausar(!ativa); });

  $effect(() => {
    S.conn; S.ledoff; S.win; S.wasd; S.caps; S.luz.modo; S.luz.opcao; S.luz.brilho; S.luz.rgb; cenas;
    desenho.atual?.pintar();
  });

  // ---------- live knob: follows the physical knob and shows the volume of what it controls ----------
  const alvo = $derived(alvoKnob());
  let ultimoGesto = 0, ultimoGiro = 0, volAntes = null;
  function gesto(g) {
    const d = desenho.atual; if (!d) return;
    ultimoGesto = Date.now();
    if (g === 'left' || g === 'right') { d.girar(g === 'right' ? 1 : -1); ultimoGiro = Date.now(); }
    if (g === 'press') d.apertar();
  }
  $effect(() => {
    const v = { vol: alvo.vol, mudo: alvo.mudo, nome: alvo.nome }; S.conn;
    desenho.atual?.volume(v);
    // without a turn event (volume keys with the window out of focus), it turns from the volume change
    if (v.vol !== null && volAntes !== null && v.vol !== volAntes && Date.now() - ultimoGiro > 400 && !reduce) desenho.atual?.girar(v.vol > volAntes ? 1 : -1);
    volAntes = v.vol;
  });

  // ---------- lock keys: turns on with a click; unlocks by holding the button with the mouse ----------
  const SEGURAR = 1500;
  let erroBloqueio = $state(''), segurando = $state(false), timerSegurar = 0;
  async function bloquear() {
    erroBloqueio = '';
    const r = await ligarBloqueio();
    if (!r.on) erroBloqueio = r.erro ?? 'Couldn’t lock the keys.';
  }
  function comecarSegurar(e) {
    if (e.button !== 0) return;
    segurando = true;
    timerSegurar = setTimeout(() => { segurando = false; desligarBloqueio(); }, SEGURAR);
  }
  function pararSegurar() { segurando = false; clearTimeout(timerSegurar); }

  function alternar(k) {
    const v = !S[k];
    mudarOpcao(k, v);
    desenho.atual?.afundar(TECLAS[k]);
  }
</script>

<!-- the drawing sits in the middle of the free space; the blocks go down to the bottom, in line with the sidebar's foot -->
<div class="flex flex-1 flex-col justify-center gap-7">
<svg bind:this={svg} id="kb" class="block w-full" role="img" aria-label="K86 overview"></svg>

<div class="reveal" class:on={off}><div>
  <p class="text-[20px] font-semibold">K86 not found</p>
  <p class="mt-2 max-w-[520px] text-[15px] text-slate-700">
    {#if S.sub}The receiver is plugged in, but the keyboard isn’t responding. Press a key to wake it, or check the switch on the back.
    {:else}Connect the USB cable, or turn on the 2.4G receiver or Bluetooth. This screen comes back on its own once the keyboard responds.{/if}
  </p>
</div></div>
</div>

<!-- outside the block that disappears without a keyboard: the lock applies to the whole PC, even if the K86 disconnects -->
{#if ui.bloqueio}
<div class="pt-3" transition:abrir>
  <div class="lock-panel glass g-side flex items-center justify-between gap-6 px-5 py-4" role="status">
    <span class="flex items-center gap-3">
      <svg class="ni" viewBox="0 0 20 20" aria-hidden="true"><rect x="4" y="9" width="12" height="8.5" rx="1.6"/><path d="M6.8 9V6.6a3.2 3.2 0 0 1 6.4 0V9"/></svg>
      <span>
        <span class="block text-[15px] font-semibold leading-[20px]">Keys locked</span>
        <span class="apoio block text-[13px]">Nothing you type reaches the PC. Pressed keys show on the keyboard above.</span>
      </span>
    </span>
    <button type="button" class="hold" class:holding={segurando} style="--t: {SEGURAR}ms"
            onpointerdown={comecarSegurar} onpointerup={pararSegurar} onpointerleave={pararSegurar} onpointercancel={pararSegurar}
            oncontextmenu={e => e.preventDefault()}>
      <span class="hold-fill" aria-hidden="true"></span>
      <span class="relative">{segurando ? 'Keep holding…' : 'Hold to unlock'}</span>
    </button>
  </div>
</div>
{/if}

<!-- room via negative margin: .reveal clips what goes past the edge, including the blocks' shadow -->
<div class="reveal" class:on={!off} class:folga={!off}><div><div class="px-6 pb-3 pt-3">
  <section aria-labelledby="qsTitle">
    <h2 id="qsTitle" class="sr-only">Quick settings</h2>
    {#if !ui.bloqueio}
    <div class="grid grid-cols-4 gap-3" transition:abrir>
      {#each OPTS as [k, rotulo, atalho]}
        <button class="tile glass g-panel" role="switch" aria-checked={S[k]} aria-labelledby="l-{k}"
                aria-describedby={atalho ? `k-${k}` : undefined} onclick={() => alternar(k)}>
          <span class="fill" aria-hidden="true"></span>
          <span class="flex items-center gap-2">
            <svg class="qi" viewBox="0 0 20 20" aria-hidden="true">
              {#if k === 'win'}<rect x="3" y="3" width="6" height="6" rx=".8"/><rect x="11" y="3" width="6" height="6" rx=".8"/><rect x="3" y="11" width="6" height="6" rx=".8"/><rect x="11" y="11" width="6" height="6" rx=".8"/><path class="strike" d="M2.5 2.5l15 15"/>
              {:else if k === 'wasd'}<rect class="wasd-k wasd-up" x="7.5" y="3" width="5" height="5" rx="1.2"/><rect x="1.5" y="10" width="5" height="5" rx="1.2"/><rect x="7.5" y="10" width="5" height="5" rx="1.2"/><rect x="13.5" y="10" width="5" height="5" rx="1.2"/><path d="M10 6.2V4.6M9.2 5.4l.8-.8.8.8"/>
              {:else}<path d="M7 14.5h6M8 17.5h4M10 2.5a5 5 0 0 0-3 9c.6.5 1 1.2 1 2v1h4v-1c0-.8.4-1.5 1-2a5 5 0 0 0-3-9z"/><path class="strike" d="M2.5 2.5l15 15"/>{/if}
            </svg>
            <span id="l-{k}" class="whitespace-nowrap text-[15px] font-semibold leading-[20px]">{rotulo}</span>
          </span>
          <span class="flex items-center justify-between gap-3">
            <span class="flex h-[24px] items-center">
              {#if atalho}<span class="kbds" id="k-{k}" aria-label="Keyboard shortcut: {atalho.join(' + ')}">{#each atalho as x}<kbd class="kbd" aria-hidden="true">{x}</kbd>{/each}</span>{/if}
            </span>
            <span class="flex flex-none items-center gap-2"><Ack a={ack[k]} /><span class="sw" aria-hidden="true"></span></span>
          </span>
        </button>
      {/each}

      <button type="button" class="tile tile-light glass g-panel" aria-describedby="lockDesc" onclick={bloquear}>
        <span class="flex items-center gap-2">
          <svg class="qi" viewBox="0 0 20 20" aria-hidden="true"><rect x="4" y="9" width="12" height="8.5" rx="1.6"/><path d="M6.8 9V6.6a3.2 3.2 0 0 1 6.4 0V9"/></svg>
          <span class="whitespace-nowrap text-[15px] font-semibold leading-[20px]">Lock keys</span>
        </span>
        <span id="lockDesc" class="sub flex h-[24px] items-center" class:text-red-700={erroBloqueio}>{erroBloqueio || 'Unlock with the mouse'}</span>
      </button>
    </div>
    {/if}
  </section>
</div></div></div>

<style>
  .folga { margin: -12px -24px; }
  .lock-panel { min-height: 84px; }
  .hold { position: relative; flex: none; overflow: hidden; height: 40px; padding: 0 18px; border-radius: 10px; touch-action: none; user-select: none;
          background: #f8fafc; color: #020617; font-size: 15px; font-weight: 600; transition: transform .12s var(--ease); }
  .hold:active { transform: scale(.98); }
  .hold-fill { position: absolute; inset: 0; background: #cbd5e1; transform: scaleX(0); transform-origin: left; transition: transform .2s var(--ease); }
  .hold.holding .hold-fill { transform: scaleX(1); transition: transform var(--t) linear; }
</style>
