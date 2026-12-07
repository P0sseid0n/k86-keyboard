// Giro do knob desenhado (seção Knob e tela inicial). Uma mola persegue o ângulo final: giros rápidos
// só empurram o alvo para frente, e o desenho anda contínuo, sem recomeçar a animação a cada passo
// (com transição CSS, cada passo novo reiniciava a curva e o desenho andava aos saltos).
const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
const W = 26, Z = .72, SUB = 1 / 240; // rigidez (rad/s), amortecimento (<1: passa um pouco e volta), passo de cálculo (s)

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
