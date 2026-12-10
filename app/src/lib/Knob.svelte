<script>
  import { onMount } from 'svelte';
  import { S, A, K, ack, aoEvento, lerKnob, mudarKnob, mudarPasso, ligarSaida, gestoKnob, escolherApp, alvoKnob, mesmoApp, nomeApp } from './k86.svelte.js';
  import Pick from './Pick.svelte';
  import Ack from './Ack.svelte';
  import Roll from './Roll.svelte';
  import Icone from './Icone.svelte';
  import { criarGiro } from './giro.js';
  import { abrir } from './movimento.js';

  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const off = $derived(S.conn === 'off');

  // kb = the keyboard itself does it (code written to it) and it works without the app
  const GIRO = {
    windows: { label: 'Windows volume', kb: true, grupo: 'Sound' },
    linked: { label: 'Linked outputs volume', grupo: 'Sound' },
    focus: { label: 'Focused app volume', grupo: 'Sound' },
    app: { label: 'Chosen app volume', grupo: 'Sound' },
    scroll: { label: 'Scroll', kb: true, grupo: 'Page' },
    zoom: { label: 'Zoom', kb: true, grupo: 'Page' },
  };
  const APERTO = {
    windowsMute: { label: 'Windows mute', kb: true, grupo: 'Sound' },
    linkedMute: { label: 'Mute linked outputs', grupo: 'Sound' },
    focusMute: { label: 'Mute focused app', grupo: 'Sound' },
    mic: { label: 'Mute microphone', grupo: 'Sound' },
    nextOutput: { label: 'Switch output', grupo: 'Sound' },
    play: { label: 'Play / pause', kb: true, grupo: 'Media' },
    next: { label: 'Next track', kb: true, grupo: 'Media' },
    lightEffect: { label: 'Change light effect', kb: true, grupo: 'Keyboard light' },
  };
  const OUTRA = { label: 'Other key (set elsewhere)', fixa: true, grupo: 'Other' };
  const PRECISA_APP = 'Works only while the app is open';

  const opGiro = $derived([...Object.entries(GIRO), ...(K.giro === 'other' ? [['other', OUTRA]] : [])]);
  const opAperto = $derived([...Object.entries(APERTO), ...(K.aperto === 'other' ? [['other', OUTRA]] : [])]);
  const giroApp = $derived(['linked', 'focus', 'app'].includes(K.giro));
  const giroVolume = $derived(giroApp || K.giro === 'windows');
  const apertoApp = $derived(['linkedMute', 'focusMute', 'mic', 'nextOutput'].includes(K.aperto));
  const usaLigadas = $derived(K.giro === 'linked' || K.aperto === 'linkedMute' || K.aperto === 'nextOutput');

  const ligadas = $derived(A.saidas.filter(s => K.ligadas.includes(s.id)));

  // "Chosen app volume": the apps with sound now, plus the chosen one if it is not playing
  const appEscolhido = $derived(A.apps.find(a => mesmoApp(a.exe, K.app)));
  const opApps = $derived([
    ...A.apps.map(a => [a.exe, { label: a.nome }]),
    ...(K.app && !appEscolhido ? [[K.app, { label: nomeApp(K.app), nota: 'Not playing sound' }]] : []),
  ]);
  async function escolherGiro(v) {
    await mudarKnob('giro', v);
    // no app chosen yet: the focused one, if it plays sound, or the first in the list
    if (K.giro === 'app' && !K.app && A.apps.length) escolherApp((A.apps.find(a => a.nome === A.foco?.nome) ?? A.apps[0]).exe);
  }

  // snapshot: what the turn controls now
  const alvo = $derived(alvoKnob());
  // icon of what the turn controls: the speaker follows the volume and is crossed out when muted
  const iconeAlvo = $derived({ scroll: 'rolar', zoom: 'zoom', other: 'tecla' }[K.giro] ?? 'som');

  // 270° scale, from 7:30 to 4:30; the ends are longer
  const MARCAS = Array.from({ length: 25 }, (_, i) => {
    const a = (-225 + i * 270 / 24) * Math.PI / 180, ponta = i === 0 || i === 24;
    const r1 = ponta ? 60 : 62, r2 = ponta ? 72 : 69, c = Math.cos(a), s = Math.sin(a);
    return [90 + c * r1, 88 + s * r1, 90 + c * r2, 88 + s * r2].map(v => v.toFixed(1));
  });
  const SERRILHA = Array.from({ length: 36 }, (_, i) => {
    const a = i * 10 * Math.PI / 180, c = Math.cos(a), s = Math.sin(a);
    return [90 + c * 42, 88 + s * 42, 90 + c * 47, 88 + s * 47].map(v => v.toFixed(1));
  });
  const acesas = $derived(alvo.vol ? Math.round(alvo.vol / 100 * 24) : -1);

  // ---------- the gesture happened ----------
  // the knob turns endlessly: the drawing only follows each turn; the volume shows on the outer scale
  let rot = $state(0), ultimoGiro = 0, volAntes = null;
  const giro = criarGiro(g => (rot = g));
  // on "Windows volume" the keyboard sends the volume keys, which only arrive with the window focused;
  // without a turn event, the drawing turns from the volume change
  $effect(() => {
    const v = alvo.vol;
    if (v !== null && volAntes !== null && v !== volAntes && Date.now() - ultimoGiro > 400 && !reduce) giro.somar(v > volAntes ? 15 : -15);
    volAntes = v;
  });
  let apertado = $state(false);
  let aceso = $state({}), baixo = $state({});
  function piscar(linha, teclas) {
    if (reduce) return;
    aceso[linha] = true; setTimeout(() => (aceso[linha] = false), 160);
    teclas.forEach(t => { baixo[t] = true; setTimeout(() => (baixo[t] = false), 140); });
  }
  let ultimoGesto = 0;
  function gesto(g) {
    ultimoGesto = Date.now();
    if (g === 'left' || g === 'right') {
      piscar('giro', [g === 'right' ? 'kR' : 'kL']);
      giro.somar(g === 'right' ? 15 : -15);
      ultimoGiro = Date.now();
    }
    if (g === 'press') { if (!reduce) { apertado = true; setTimeout(() => (apertado = false), 140); } piscar('aperto', ['kP']); }
  }

  // mouse wheel over the drawing: does the same as turning the knob (volume actions only)
  function roda(e) {
    if (off || !giroVolume) return;
    e.preventDefault();
    const d = e.deltaY < 0 ? 1 : -1;
    gesto(d > 0 ? 'right' : 'left');
    gestoKnob(K.giro, d);
  }

  $effect(() => { S.perfil; if (S.conn !== 'off') lerKnob(); });

  onMount(() => {
    const sair = aoEvento(ev => {
      if (ev.t === 'knob') gesto(['left', 'right', 'press'][ev.n] ?? '');
      if (ev.t === 'estado' && (ev.boot || ev.mapas)) lerKnob();
    });
    // with the factory map, the knob sends the PC volume keys (they only arrive with the window focused)
    const tecla = e => {
      // the app itself sends volume keys so Windows shows its flyout: the gesture was already animated
      if (Date.now() - ultimoGesto < 400) return;
      if (e.key === 'AudioVolumeUp') gesto('right');
      if (e.key === 'AudioVolumeDown') gesto('left');
      if (e.key === 'AudioVolumeMute') gesto('press');
    };
    addEventListener('keydown', tecla);
    return () => { sair(); removeEventListener('keydown', tecla); giro.parar(); };
  });
</script>

<div class="reveal" class:on={off}><div>
  <p class="mt-6 text-[20px] font-semibold">K86 not found</p>
  <p class="mt-2 max-w-[520px] text-[15px] text-slate-700">Connect the USB cable, or turn on the 2.4G receiver or Bluetooth. This screen comes back on its own once the keyboard responds.</p>
</div></div>

{#if !off}
<div class="mx-auto flex w-full max-w-[720px] flex-col gap-6" transition:abrir>
  <!-- Snapshot: the knob and what it controls now -->
  <section class="flex items-center justify-center gap-6" aria-label="Knob now">
    <div class="knob-btn" class:gira={giroVolume} onwheel={roda} title={giroVolume ? 'Turn the mouse wheel here to turn the knob' : undefined}>
      <svg class="knob-art" viewBox="12 12 156 156" width="156" height="156" aria-hidden="true">
        <g class="escala" class:mudo={alvo.mudo} stroke-linecap="round">
          {#each MARCAS as [x1, y1, x2, y2], i}<line {x1} {y1} {x2} {y2} class:lit={i <= acesas}/>{/each}
        </g>
        <g class="press" class:down={apertado}>
          <!-- skirt: the bottom edge of the Light finish -->
          <circle cx="90" cy="91" r="50" fill="#cbd5e1" stroke="#020617" stroke-width="1.6"/>
          <g class="body" style="transform: rotate({rot}deg)">
            <circle cx="90" cy="88" r="50" fill="#e2e8f0" stroke="#020617" stroke-width="1.6"/>
            <!-- knurled edge: the knob turns endlessly, so there is no mark pointing at a value -->
            <g stroke="#94a3b8" stroke-width="1.4" stroke-linecap="round">
              {#each SERRILHA as [x1, y1, x2, y2]}<line {x1} {y1} {x2} {y2}/>{/each}
            </g>
          </g>
        </g>
      </svg>
    </div>

    <div class="flex w-[260px] flex-col items-start">
      <div class="relative" class:muted-on={alvo.mudo}>
        <span class="big tabular" class:muted={alvo.mudo}><Roll texto={alvo.txt ?? (alvo.vol === null ? '—' : `${alvo.vol}%`)} /></span>
        <svg class="pointer-events-none absolute inset-0 h-full w-full overflow-visible" viewBox="0 0 100 64" preserveAspectRatio="none" aria-hidden="true">
          <line class="mute-line" x1="-4" y1="52" x2="104" y2="12" stroke="#94a3b8" stroke-width="4" stroke-linecap="round" vector-effect="non-scaling-stroke"/></svg>
      </div>
      <p class="mt-1 flex items-center gap-2 text-[15px] text-slate-700"><Icone nome={iconeAlvo} vol={alvo.vol} mudo={alvo.mudo} /><Roll texto={alvo.nome} /></p>
      <p class="mt-1 flex h-5 items-center gap-3 text-[13px] text-slate-600" aria-live="polite">
        {#if alvo.mudo}<span>Muted</span>{/if}
        {#if A.mic}<span class="flex items-center gap-1.5"><Icone nome="mic" mudo classe="sm" />Microphone muted</span>{/if}
      </p>
    </div>
  </section>

  <!-- Gestures -->
  <section class="flex min-w-0 flex-col gap-6" aria-label="Knob settings">
    <div class="reveal" class:on={K.falhou && !K.lendo}><div>
      <div class="flex items-center justify-between gap-4 rounded-lg border border-slate-300 bg-white px-4 py-3" role="status">
        <p class="text-[15px] text-slate-900">Couldn’t read the knob from the keyboard, so it can’t be changed yet.</p>
        <button type="button" class="h-9 flex-none rounded-lg border-2 border-slate-950 px-3 text-[15px] font-semibold hover:bg-slate-100" onclick={lerKnob}>Try again</button>
      </div>
    </div></div>
    <div class="flex flex-col divide-y divide-slate-200 border-y border-slate-200">
      <div class="grow grid grid-cols-[112px_1fr] items-start gap-4 py-3" class:hit={aceso.giro}>
        <span class="flex h-10 items-center gap-2.5">
          <span class="kbds" aria-hidden="true">
            <kbd class="kbd" class:down={baixo.kL}><svg viewBox="0 0 16 16" style="transform:scaleX(-1)"><path d="M12.5 8a4.5 4.5 0 1 1-1.3-3.2"/><path d="M11.6 2.2v2.8H8.8"/></svg></kbd>
            <kbd class="kbd" class:down={baixo.kR}><svg viewBox="0 0 16 16"><path d="M12.5 8a4.5 4.5 0 1 1-1.3-3.2"/><path d="M11.6 2.2v2.8H8.8"/></svg></kbd>
          </span>
          <span id="lGiro" class="text-[15px] font-semibold">Turn</span>
        </span>
        <div>
          <div class="flex items-center gap-3">
            <Pick id="pGiro" opcoes={opGiro} valor={K.giro} rotuloId="lGiro" dicaId="hGiro" desligado={!K.ok}
                  aoEscolher={escolherGiro} />
            <!-- the step only applies when the app changes the volume; for Windows volume, Windows decides -->
            <div class="reveal" class:on={giroApp}><div>
              <div class="step" role="radiogroup" aria-label="Step per notch">
                <span class="ind" style="transform: translateX({[1, 2, 5].indexOf(K.passo) * 100}%)" aria-hidden="true"></span>
                {#each [1, 2, 5] as p}
                  <label><input type="radio" name="passo" value={p} class="sr-only" checked={K.passo === p} onchange={() => mudarPasso(p)}>{p}%</label>
                {/each}
              </div>
            </div></div>
            <Ack a={ack.knobGiro} />
          </div>
          <div class="reveal" class:on={K.giro === 'app'}><div>
            <div class="mt-2 flex items-center gap-3">
              <span id="lApp" class="sr-only">App</span>
              <Pick id="pApp" opcoes={opApps} valor={K.app} rotuloId="lApp" dicaId="hGiro" desligado={!opApps.length}
                    vazio="No app is playing sound" aoEscolher={escolherApp} />
            </div>
          </div></div>
          <p id="hGiro" class="mt-1.5 text-[13px] text-slate-600">{giroApp ? PRECISA_APP : ''}</p>
        </div>
      </div>

      <div class="grow grid grid-cols-[112px_1fr] items-start gap-4 py-3" class:hit={aceso.aperto}>
        <span class="flex h-10 items-center gap-2.5">
          <span class="kbds" aria-hidden="true"><kbd class="kbd" class:down={baixo.kP}><svg viewBox="0 0 16 16"><circle cx="8" cy="8" r="4.5"/><circle cx="8" cy="8" r="1.4" fill="currentColor" stroke="none"/></svg></kbd></span>
          <span id="lAperto" class="text-[15px] font-semibold">Press</span>
        </span>
        <div>
          <div class="flex items-center gap-3">
            <Pick id="pAperto" opcoes={opAperto} valor={K.aperto} rotuloId="lAperto" dicaId="hAperto" desligado={!K.ok}
                  aoEscolher={v => mudarKnob('aperto', v)} />
            <Ack a={ack.knobAperto} />
          </div>
          <p id="hAperto" class="mt-1.5 text-[13px] text-slate-600">{apertoApp ? PRECISA_APP : ''}</p>
        </div>
      </div>

      <div class="grow grid grid-cols-[112px_1fr] items-center gap-4 py-3">
        <span class="flex h-10 items-center gap-2.5">
          <span class="kbds" aria-hidden="true"><kbd class="kbd">Fn</kbd><kbd class="kbd"><svg viewBox="0 0 16 16"><circle cx="8" cy="8" r="4.5"/><circle cx="8" cy="8" r="1.4" fill="currentColor" stroke="none"/></svg></kbd></span>
          <span class="sr-only">Fn + Press:</span>
        </span>
        <span class="text-[15px] text-slate-700">Screen menu</span>
      </div>
    </div>

    <!-- Only appears when a gesture uses the enabled outputs -->
    <div class="reveal" class:on={usaLigadas}><div>
      <section aria-labelledby="outTitulo">
        <h2 id="outTitulo" class="text-[15px] font-semibold">Linked outputs</h2>
        {#if K.aperto === 'nextOutput'}
          <p class="mt-0.5 text-[13px] text-slate-600">{ligadas.length < 2 ? 'Link at least two outputs so Press can switch between them.' : 'Press switches Windows sound to the next one.'}</p>
        {/if}
        <div class="mt-1 flex flex-col divide-y divide-slate-200">
          {#each A.saidas as s (s.id)}
            {@const lig = K.ligadas.includes(s.id)}
            {@const ultima = lig && ligadas.length === 1}
            <div class="out grid grid-cols-[20px_1fr_140px_84px] items-center gap-3 py-2" class:off={!lig} class:muted={s.mudo}>
              <input type="checkbox" class="cb" id="cb-{s.id}" checked={lig} disabled={ultima}
                     title={ultima ? 'At least one output stays linked' : ''} onchange={e => ligarSaida(s.id, e.currentTarget.checked)}>
              <label for="cb-{s.id}" class="truncate text-[15px]">{s.nome}</label>
              <span class="lvl" aria-hidden="true"><i style="width: {s.vol}%"></i></span>
              <span class="flex items-center justify-end gap-1.5 text-[15px] tabular text-slate-700"><Icone nome="som" vol={s.vol} mudo={s.mudo} classe="sm" /><Roll texto={s.mudo ? 'Muted' : `${s.vol}%`} /></span>
            </div>
          {/each}
        </div>
      </section>
    </div></div>
  </section>
</div>
{/if}

<style>
  /* the K86 knob, solid like the keyboard drawing (Light finish) */
  .knob-btn { border-radius: 999px; flex: none; }
  .knob-btn.gira { cursor: ns-resize; }
  .knob-art { display: block; filter: drop-shadow(0 6px 10px rgba(15,23,42,.08)); }
  .body { transform-box: fill-box; transform-origin: center; }
  .press { transition: transform .09s var(--ease); transform-box: fill-box; transform-origin: center; }
  .press.down { transform: translateY(2px) scale(.98); }
  .escala line { stroke: #cbd5e1; stroke-width: 2.5; transition: stroke .2s var(--ease); }
  .escala line.lit { stroke: #020617; }
  .escala.mudo line.lit { stroke: #94a3b8; }

  /* large number: the only place with weight 700 */
  .big { display: inline-block; font-size: 56px; line-height: 64px; font-weight: 700; letter-spacing: -0.02em; transition: color .25s var(--ease); }
  .big.muted { color: #94a3b8; }
  .mute-line { stroke-dasharray: 400; stroke-dashoffset: 400; transition: stroke-dashoffset .3s var(--ease); }
  .muted-on .mute-line { stroke-dashoffset: 0; }

  /* gesture row: lights up when the gesture is used on the keyboard */
  .grow { position: relative; }
  .grow::before { content: ''; position: absolute; inset: 0 -12px; border-radius: 10px; background: #e2e8f0; opacity: 0; transition: opacity .5s var(--ease); pointer-events: none; }
  .grow.hit::before { opacity: 1; transition-duration: .06s; }
  .grow > * { position: relative; }

  :global(.ic.sm) { width: 16px; height: 16px; }
  .kbd svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .kbd { transition: transform .09s var(--ease), background .15s var(--ease); }
  .kbd.down { transform: translateY(1px); border-bottom-width: 1px; background: #f1f5f9; }

  /* step segmented control */
  .step { position: relative; display: inline-grid; grid-template-columns: repeat(3, 44px); height: 40px; border: 2px solid #020617; border-radius: 8px; overflow: hidden; background: #fff; }
  .step .ind { position: absolute; top: 0; bottom: 0; left: 0; width: 44px; background: #020617; transition: transform .3s var(--spring); }
  .step label { position: relative; display: flex; align-items: center; justify-content: center; font-size: 15px; font-weight: 600; cursor: pointer; transition: color .2s var(--ease); }
  .step label:has(:checked) { color: #fff; }
  .step label:has(:focus-visible) { outline: 2px solid #020617; outline-offset: 2px; border-radius: 6px; z-index: 1; }

  .lvl { height: 6px; border-radius: 3px; background: rgba(100,116,139,.22); overflow: hidden; }
  .lvl > i { display: block; height: 100%; border-radius: 3px; background: #020617; transition: width .3s var(--ease), background .25s var(--ease); }
  .out.off .lvl > i, .out.muted .lvl > i { background: #94a3b8; }
</style>
