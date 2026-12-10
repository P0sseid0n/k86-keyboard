<script>
  // Update notice in the sidebar. The app does not update itself (the installer is not signed):
  // it only links to the release page. Checked once per launch; can be turned off in Settings.
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';

  let nova = $state(null);

  onMount(async () => {
    const r = await invoke('atualizacao_verificar').catch(() => null);
    nova = r?.nova ?? null;
  });

  const abrir = () => invoke('atualizacao_abrir', { url: nova.url });
</script>

{#if nova}
  <button class="aviso mx-0 mb-3 flex w-full items-center gap-3 rounded-md px-3 py-2 text-left" onclick={abrir}>
    <svg viewBox="0 0 20 20" class="h-5 w-5 flex-none" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M10 3v9M6.5 8.5L10 12l3.5-3.5M3.5 13v2.5a1 1 0 0 0 1 1h11a1 1 0 0 0 1-1V13"/>
    </svg>
    <span class="flex-1 text-[15px] leading-tight">
      <span class="block font-semibold">Version {nova.versao} is out</span>
      <span class="apoio block text-[13px]">Open the download page</span>
    </span>
  </button>
{/if}

<style>
  .aviso { transition: background .15s var(--ease); }
  .aviso:hover { background: rgba(255,255,255,.08); }
  .aviso:active { background: rgba(255,255,255,.14); }
</style>
