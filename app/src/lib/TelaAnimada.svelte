<script>
  // The GIF that is on the keyboard, playing as on its screen (range, framing and speed of the send).
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import { W, H, decodificar, quadroFinal, tempoQuadro } from './tela.js';

  let { item, ajuste, miniatura } = $props();
  let cv = $state(), pronto = $state(false);
  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;

  onMount(() => {
    if (reduce || !item || !ajuste) return;
    let vivo = true, raf, quadros = [];
    (async () => {
      try {
        const buf = await invoke('tela_arquivo', { id: item.id });
        const d = await decodificar(new Uint8Array(buf), item.ext);
        if (!vivo) { d.quadros.forEach(b => b.close()); return; }
        const ini = Math.min(ajuste.ini ?? 0, d.quadros.length - 1);
        const fim = Math.min(ajuste.fim ?? d.quadros.length - 1, d.quadros.length - 1);
        // each frame adjusted only once; after that it is just a swap
        quadros = d.quadros.slice(ini, fim + 1).map(b => createImageBitmap(quadroFinal(b, ajuste, new OffscreenCanvas(W, H))));
        quadros = await Promise.all(quadros);
        d.quadros.forEach(b => b.close());
        if (!vivo || !cv) return;
        const ctx = cv.getContext('2d');
        const dt = tempoQuadro(ajuste.atraso ?? 100, ajuste.area ?? W * H); // the keyboard's real pace
        let i = 0, ultimo = performance.now();
        ctx.drawImage(quadros[0], 0, 0);
        pronto = true;
        const passo = agora => {
          if (agora - ultimo >= dt) {
            ultimo = agora;
            i = (i + 1) % quadros.length;
            ctx.drawImage(quadros[i], 0, 0);
          }
          raf = requestAnimationFrame(passo);
        };
        raf = requestAnimationFrame(passo);
      } catch { /* keeps the still thumbnail */ }
    })();
    return () => { vivo = false; cancelAnimationFrame(raf); quadros.forEach(b => b.close?.()); };
  });
</script>

<img src={miniatura} alt="" class:sumida={pronto}>
<canvas bind:this={cv} width={W} height={H} aria-hidden="true" class:sumida={!pronto}></canvas>

<style>
  img, canvas { position: absolute; inset: 0; display: block; width: 100%; height: 100%; object-fit: cover; image-rendering: pixelated; }
  .sumida { visibility: hidden; }
</style>
