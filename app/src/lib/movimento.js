// Svelte transitions with the same curve as --ease in app.css.
// They run through Web Animations, so the global prefers-reduced-motion rule
// in the CSS does not reach them: here the duration becomes 0 when the system asks for less motion.

const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
const dur = ms => (reduce ? 0 : ms);

// cubic-bezier(.2, .8, .2, 1), same as --ease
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

// enters sliding a little vertically (gallery ↔ editor switch, like .page)
export function surgir(node, { y = 14, duration = 280 } = {}) {
  return { duration: dur(duration), easing: ease, css: (t, u) => `opacity: ${t}; transform: translateY(${u * y}px)` };
}

// opens/collapses the height with a fade (like .reveal, for blocks with {#if})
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

// incoming grid item: from scale(.97) and transparent
export function chegar(node, { duration = 220 } = {}) {
  return { duration: dur(duration), easing: ease, css: (t, u) => `opacity: ${t}; transform: scale(${1 - u * 0.03})` };
}

export const flipDur = dur(250);

// for blocks that are only hidden with class:hidden (they don't leave the DOM): reappears like surgir.
// Call right after the block becomes visible again.
export function voltar(node, { y = -14, duration = 280 } = {}) {
  if (!node || reduce) return;
  node.animate([{ opacity: 0, transform: `translateY(${y}px)` }, { opacity: 1, transform: 'none' }],
    { duration, easing: 'cubic-bezier(.2,.8,.2,1)' });
}
