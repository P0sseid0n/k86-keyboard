// Transições do Svelte com a mesma curva do --ease do app.css.
// Elas rodam por Web Animations, então a regra global de prefers-reduced-motion
// do CSS não as alcança: aqui a duração vira 0 quando o sistema pede menos movimento.

const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
const dur = ms => (reduce ? 0 : ms);

// cubic-bezier(.2, .8, .2, 1), igual ao --ease
function bezier(x1, y1, x2, y2) {
  const a = (p1, p2) => 1 - 3 * p2 + 3 * p1, b = (p1, p2) => 3 * p2 - 6 * p1, c = p1 => 3 * p1;
  const em = (t, p1, p2) => ((a(p1, p2) * t + b(p1, p2)) * t + c(p1)) * t;
  const inclin = (t, p1, p2) => 3 * a(p1, p2) * t * t + 2 * b(p1, p2) * t + c(p1);
  return x => {
    if (x <= 0 || x >= 1) return x;
    let t = x;
    for (let i = 0; i < 8; i++) {
      const d = inclin(t, x1, x2);
      if (Math.abs(d) < 1e-6) break;
      t -= (em(t, x1, x2) - x) / d;
    }
    return em(t, y1, y2);
  };
}
export const ease = bezier(.2, .8, .2, 1);

// entra deslizando um pouco na vertical (troca galeria ↔ editor, como o .page)
export function surgir(node, { y = 14, duration = 280 } = {}) {
  return { duration: dur(duration), easing: ease, css: (t, u) => `opacity: ${t}; transform: translateY(${u * y}px)` };
}

// abre/recolhe a altura com fade (como o .reveal, para blocos com {#if})
export function abrir(node, { duration = 300 } = {}) {
  const s = getComputedStyle(node);
  const h = parseFloat(s.height);
  const props = ['paddingTop', 'paddingBottom', 'marginTop', 'marginBottom', 'borderTopWidth', 'borderBottomWidth'];
  const v = Object.fromEntries(props.map(p => [p, parseFloat(s[p])]));
  const css = p => p.replace(/[A-Z]/g, m => '-' + m.toLowerCase());
  return {
    duration: dur(duration), easing: ease,
    css: t => `overflow: hidden; opacity: ${Math.min(t * 1.4, 1)}; height: ${t * h}px;` +
      props.map(p => `${css(p)}: ${t * v[p]}px`).join(';')
  };
}

// item de grade que chega: de scale(.97) e transparente
export function chegar(node, { duration = 220 } = {}) {
  return { duration: dur(duration), easing: ease, css: (t, u) => `opacity: ${t}; transform: scale(${1 - u * 0.03})` };
}

export const flipDur = dur(250);

// para blocos que só se escondem com class:hidden (não saem do DOM): reaparece como o surgir.
// Chame logo depois de o bloco voltar a aparecer.
export function voltar(node, { y = -14, duration = 280 } = {}) {
  if (!node || reduce) return;
  node.animate([{ opacity: 0, transform: `translateY(${y}px)` }, { opacity: 1, transform: 'none' }],
    { duration, easing: 'cubic-bezier(.2,.8,.2,1)' });
}
