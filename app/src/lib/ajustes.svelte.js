// App settings (this machine only), saved in localStorage.
const CHAVE = 'k86.ajustes';
// veu: opacity of the slate-50 veil over the acrylic, in %; cores: free colors saved in Lighting ([r, g, b])
const PADRAO = { veu: 50, cores: [] };

function ler() {
  try { return { ...PADRAO, ...JSON.parse(localStorage.getItem(CHAVE) || '{}') }; }
  catch { return { ...PADRAO }; }
}

export const A = $state(ler());

export function salvar() {
  try { localStorage.setItem(CHAVE, JSON.stringify(A)); } catch {}
}
