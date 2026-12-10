<script>
  // Animated thumbnail of an effect: the K86 in small size, with each key in the simulation's color.
  // cor: (toques) => (k, t) → [r,g,b,a] (main light); lateral: (s, t) → [r,g,b,a] (only the side bands light up).
  // reage: the effect needs a key press; the thumbnail presses keys by itself.
  import { onMount } from 'svelte';
  import { layoutTeclas, LARGURA, ALTURA } from './desenho.js';
  import { animar } from './luz.js';

  // versao: changes when the content changes without swapping the function (frame being painted)
  let { cor = null, lateral = null, reage = false, rodar = true, versao = 0 } = $props();

  const TECLAS = layoutTeclas().map((t, i) => {
    const fila = t.y === 0 ? 0 : Math.round(t.y - .5);
    return { ...t, k: { x: (t.x + t.w / 2) / LARGURA, y: fila / 5, fila, code: t.code, i } };
  });
  const LADO = 2.2; // width in px of the side band, on each side

  let pronto = $state(false); // already has a size: the animation can start
  let canvas, ctx, larg = 0, alt = 0, ultimoToque = 0, fn = null, toques = [];

  function desenhar(t) {
    if (!ctx || !larg) return;
    const u = (larg - LADO * 2 - 2) / LARGURA, ox = LADO + 1, oy = 1;
    ctx.clearRect(0, 0, larg, alt);
    if (reage && t - ultimoToque > .45) {
      const k = TECLAS[Math.floor(Math.random() * TECLAS.length)].k;
      toques = [...toques.slice(-5), { x: k.x, y: k.y, code: k.code, t0: t }];
      ultimoToque = t;
    }
    const f = fn;
    for (const { x, y, w, k } of TECLAS) {
      const px = ox + x * u, py = oy + y * u, pw = w * u - .8, ph = u - .8;
      ctx.fillStyle = '#cbd5e1';
      ctx.fillRect(px, py, pw, ph);
      if (!f) continue;
      const [r, g, b, a] = f(k, t);
      if (a < .02) continue;
      ctx.fillStyle = `rgba(${r},${g},${b},${a})`;
      ctx.fillRect(px, py, pw, ph);
    }
    if (lateral) {
      const l = lateral, n = 6, h = (ALTURA * u) / n;
      for (let i = 0; i < n; i++) {
        const [r, g, b, a] = l((i + .5) / n, t);
        ctx.fillStyle = a > .02 ? `rgba(${r},${g},${b},${a})` : '#cbd5e1';
        for (const x of [0, larg - LADO]) ctx.fillRect(x, oy + i * h + .4, LADO, h - .8);
      }
    }
  }

  // measures again whenever the width changes: the section may mount hidden (keyboard not connected yet,
  // display: none) and then the width is 0; the window can also be resized
  function medir() {
    const w = canvas.clientWidth;
    if (!w || w === larg) return;
    const dpr = devicePixelRatio || 1;
    larg = w; alt = Math.ceil(ALTURA * (larg - LADO * 2 - 2) / LARGURA + 2);
    canvas.width = larg * dpr; canvas.height = alt * dpr; canvas.style.height = alt + 'px';
    ctx = canvas.getContext('2d'); ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    pronto = true;
    desenhar(1.2);
  }

  onMount(() => {
    fn = cor ? cor(() => toques) : null;
    medir();
    const ro = new ResizeObserver(medir);
    ro.observe(canvas);
    return () => ro.disconnect();
  });

  $effect(() => {
    fn = cor ? cor(() => toques) : null; lateral; versao;
    if (!rodar || !pronto) { desenhar(1.2); return; }
    const a = animar(desenhar);
    return () => a.parar();
  });
</script>

<canvas bind:this={canvas} class="block w-full" aria-hidden="true"></canvas>
