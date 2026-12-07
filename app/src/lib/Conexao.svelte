<script>
  import { S, ui } from './k86.svelte.js';
  import Roll from './Roll.svelte';

  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const NOME = { cabo: 'Wired', '24g': '2.4G', bt: 'Bluetooth', off: 'Disconnected' };
  const apoio = $derived(
    S.conn === 'off' ? (S.sub || 'Looking for the K86…')
    : S.conn === 'cabo' ? (S.firmware ? `Firmware ${S.firmware}` : 'Reading the keyboard…')
    : (S.bateria ? `Battery ${S.bateria}%` : 'Battery: reading…'));

  let pkt = $state(false), t;
  $effect(() => {
    ui.pacote;
    if (reduce || S.conn === 'off' || !ui.pacote) return;
    pkt = true; clearTimeout(t); t = setTimeout(() => (pkt = false), 90);
  });
</script>

<div class="divisa flex items-center gap-3 border-t px-3 pt-4" role="status" aria-live="polite">
  {#key S.conn}
    <span class="icon-swap flex h-5 w-5 flex-none items-center justify-center" aria-hidden="true">
      <svg viewBox="0 0 20 20" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
        {#if S.conn === 'cabo'}<path d="M7 2v4M13 2v4M5 6h10v4a5 5 0 0 1-10 0V6zM10 15v3"/>
        {:else if S.conn === '24g'}<rect x="7" y="9" width="6" height="9" rx="1"/><path d="M10 9V6M6.5 4.5a5 5 0 0 1 7 0M4 2a8.5 8.5 0 0 1 12 0"/>
        {:else if S.conn === 'bt'}<path d="M5.5 6.5l9 7L10 17.5V2.5l4.5 4-9 7"/>
        {:else}<path d="M7 2v4M13 2v4M5 6h10v4a5 5 0 0 1-10 0V6zM10 15v3M2.5 2.5l15 15"/>{/if}
      </svg>
    </span>
  {/key}
  <span class="flex-1 text-[15px] leading-tight">
    <Roll texto={NOME[S.conn]} classe="font-semibold" />
    <span class="block"><Roll texto={apoio} classe="apoio text-[13px] tabular" /></span>
  </span>
  <span class="pkt" class:on={pkt} title="Data exchanged with the keyboard" aria-hidden="true"></span>
</div>
