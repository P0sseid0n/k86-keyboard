<script>
  let { a } = $props();
  const rotulo = { sending: 'Sending', ok: 'Confirmed by the keyboard', fail: 'No response from the keyboard' };
</script>

<svg class="ack {a?.show ? 'show' : ''} {a?.fase ?? ''}" viewBox="0 0 16 16" fill="none" stroke="#020617" stroke-width="2"
     stroke-linecap="round" stroke-linejoin="round" role="img" aria-label={a?.show ? rotulo[a.fase] : undefined} aria-hidden={!a?.show}>
  <circle class="ring" cx="8" cy="8" r="6"/><path class="tick" d="M3.5 8.5l3 3 6-7"/><path class="cross" d="M4 4l8 8M12 4l-8 8"/>
</svg>
