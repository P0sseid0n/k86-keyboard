// Turning of the drawn knob (Knob section and Home). A spring chases the final angle: fast turns
// only push the target forward, and the drawing moves continuously, without restarting the animation at each step
// (with a CSS transition, each new step restarted the curve and the drawing moved in jumps).
const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
const W = 26, Z = .72, SUB = 1 / 240; // stiffness (rad/s), damping (<1: overshoots a little and comes back), calculation step (s)

export function criarGiro(aplicar) {
  let alvo = 0, x = 0, v = 0, raf = 0, antes = 0;
  function quadro(t) {
    let dt = Math.min(.05, (t - antes) / 1000); antes = t;
    for (; dt > 0; dt -= SUB) {
      const h = Math.min(SUB, dt);
      v += (W * W * (alvo - x) - 2 * Z * W * v) * h;
      x += v * h;
    }
    if (Math.abs(alvo - x) < .05 && Math.abs(v) < 1) { x = alvo; v = 0; raf = 0; }
    else raf = requestAnimationFrame(quadro);
    aplicar(x);
  }
  return {
    somar(graus) {
      alvo += graus;
      if (reduce) { x = alvo; aplicar(x); return; }
      if (!raf) { antes = performance.now(); raf = requestAnimationFrame(quadro); }
    },
    parar() { cancelAnimationFrame(raf); raf = 0; },
  };
}
