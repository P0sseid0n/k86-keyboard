// Ajustes do app (só desta máquina), guardados no localStorage.
const CHAVE = 'k86.ajustes';
// veu: opacidade do véu slate-50 sobre o acrílico, em %; cores: cores livres salvas na Lighting ([r, g, b])
const PADRAO = { veu: 50, cores: [] };

function ler() {
  try { return { ...PADRAO, ...JSON.parse(localStorage.getItem(CHAVE) || '{}') }; }
  catch { return { ...PADRAO }; }
}

export const A = $state(ler());

export function salvar() {
  try { localStorage.setItem(CHAVE, JSON.stringify(A)); } catch {}
}
