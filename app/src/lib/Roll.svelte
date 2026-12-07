<script>
  import { untrack } from 'svelte';
  let { texto, classe = '' } = $props();
  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let itens = $state([]);
  let id = 0;

  $effect(() => {
    const t = texto;
    untrack(() => {
      if (!itens.length || reduce) { itens = [{ id: id++, t, c: '' }]; return; }
      if (itens[itens.length - 1].t === t) return;
      const saindo = itens.map(i => i.id);
      itens.forEach(i => (i.c = 'leave'));
      itens.push({ id: id++, t, c: 'enter' });
      const novo = itens[itens.length - 1];
      requestAnimationFrame(() => requestAnimationFrame(() => (novo.c = '')));
      setTimeout(() => (itens = itens.filter(i => !saindo.includes(i.id))), 340);
    });
  });
</script>

<span class="roll {classe}">{#each itens as i (i.id)}<span class={i.c} aria-hidden={i.c === 'leave'}>{i.t}</span>{/each}</span>
