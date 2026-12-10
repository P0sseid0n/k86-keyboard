<script>
  // Status icons, 1.6 stroke on 20×20, in the text color.
  // som: the waves follow the volume (0, 1 or 2) and turn into an X when muted, with a transition.
  let { nome, vol = null, mudo = false, classe = '' } = $props();
  const ondas = $derived(mudo || vol === null ? 0 : vol === 0 ? 0 : vol < 50 ? 1 : 2);
</script>

<svg class="ic {classe}" viewBox="0 0 20 20" aria-hidden="true">
  {#if nome === 'som'}
    <path d="M3 7.5h3l4-3.5v12l-4-3.5H3z"/>
    <path class="o" class:on={ondas >= 1} d="M13 7.6a3.4 3.4 0 0 1 0 4.8"/>
    <path class="o" class:on={ondas >= 2} d="M15.4 5.2a6.8 6.8 0 0 1 0 9.6"/>
    <path class="x" class:on={mudo} d="M13.5 8l4 4M17.5 8l-4 4"/>
  {:else if nome === 'mic'}
    <rect x="7.5" y="2.8" width="5" height="9.2" rx="2.5"/>
    <path d="M5 9.5a5 5 0 0 0 10 0M10 14.5V17"/>
    <path class="x" class:on={mudo} d="M3.5 3.5l13 13"/>
  {:else if nome === 'rolar'}
    <path d="M10 3v14M6.5 6.5L10 3l3.5 3.5M6.5 13.5L10 17l3.5-3.5"/>
  {:else if nome === 'zoom'}
    <circle cx="8.5" cy="8.5" r="5"/><path d="M12.2 12.2L17 17M8.5 6.5v4M6.5 8.5h4"/>
  {:else if nome === 'tecla'}
    <rect x="3" y="4.5" width="14" height="11" rx="2"/><path d="M6.5 12.5h7"/>
  {/if}
</svg>

<style>
  .ic { width: 18px; height: 18px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .o { opacity: 0; transition: opacity .2s var(--ease); }
  .o.on { opacity: 1; }
  .x { stroke-dasharray: 20; stroke-dashoffset: 20; transition: stroke-dashoffset .25s var(--ease); }
  .x.on { stroke-dashoffset: 0; }
  @media (prefers-reduced-motion: reduce) { .o, .x { transition: none; } }
</style>
