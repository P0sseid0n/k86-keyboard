<script>
  // Miniatura animada de um efeito: o K86 em ponto pequeno, com cada tecla na cor da simulação.
  // cor: (toques) => (k, t) → [r,g,b,a] (luz principal); lateral: (s, t) → [r,g,b,a] (só as faixas laterais acendem).
  // reage: o efeito precisa de tecla apertada; a miniatura aperta teclas sozinha.
  import { onMount } from 'svelte';
  import { layoutTeclas, LARGURA, ALTURA } from './desenho.js';
  import { animar } from './luz.js';

  // versao: muda quando o conteúdo muda sem trocar a função (quadro sendo pintado)
  let { cor = null, lateral = null, reage = false, rodar = true, versao = 0 } = $props();

  const TECLAS = layoutTeclas().map((t, i) => {
    const fila = t.y === 0 ? 0 : Math.round(t.y - .5);
    return { ...t, k: { x: (t.x + t.w / 2) / LARGURA, y: fila / 5, fila, code: t.code, i } };
  });
  const LADO = 2.2; // largura em px da faixa lateral, de cada lado

  let pronto = $state(false); // já tem tamanho: a animação pode começar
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

  // mede de novo sempre que a largura muda: a seção pode montar escondida (teclado ainda não conectado,
  // display: none) e aí a largura é 0; a janela também pode mudar de tamanho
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
