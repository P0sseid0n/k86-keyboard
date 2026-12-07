// Ajustes do app (só desta máquina), guardados no localStorage.
const CHAVE = 'k86.ajustes';
const PADRAO = { veu: 50 }; // opacidade do véu slate-50 sobre o acrílico, em %

function ler() {
  try { return { ...PADRAO, ...JSON.parse(localStorage.getItem(CHAVE) || '{}') }; }
  catch { return { ...PADRAO }; }
}

export const A = $state(ler());

export function salvar() {
  try { localStorage.setItem(CHAVE, JSON.stringify(A)); } catch {}
}
