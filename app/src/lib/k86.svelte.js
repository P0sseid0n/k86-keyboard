import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

export const S = $state({
  conn: 'off', sub: '', firmware: null, bateria: null, perfil: 1,
  win: false, wasd: false, ledoff: false, eco: false, caps: false,
  luz: { modo: 1, vel: 4, brilho: 4, opcao: 7, rgb: [180, 180, 180] },
  lateral: { modo: 1, vel: 4, brilho: 4, opcao: 7, rgb: [255, 255, 255] },
});

export const ack = $state({});

// Windows audio (outputs, focused app, microphone) and what the knob does on the current profile
export const A = $state({ saidas: [], apps: [], foco: null, foco_nome: null, mic: null });
export const K = $state({ ok: false, lendo: false, falhou: false, perfil: 0, giro: 'windows', aperto: 'windowsMute', passo: 2, app: null, ligadas: [] });
// reset: the keyboard reported a factory reset (Fn + Esc) in this session; prog: backup/restore progress
// tela: progress of the send to the keyboard screen; travado: navigation waits for the send to finish
// bloqueio: the app is blocking every key on the PC
export const ui = $state({ secao: 'inicio', pacote: 0, ocupado: false, reset: false, prog: null, tela: null, travado: false, bloqueio: false });

// ---------- what turning the knob controls now (Knob section and the Home drawing) ----------
// what the turn does when it does not touch volume
const GIRO_LIVRE = {
  scroll: { txt: 'Scroll', nome: 'Turn right to scroll down' },
  zoom: { txt: 'Zoom', nome: 'Turn right to zoom in' },
  other: { txt: '—', nome: 'Set to another key elsewhere' },
};
export const mesmoApp = (a, b) => (a ?? '').toLowerCase() === (b ?? '').toLowerCase();
export const nomeApp = exe => { const n = (exe ?? '').replace(/\.exe$/i, ''); return n.charAt(0).toUpperCase() + n.slice(1); };

// call inside $derived: reads K and A
export function alvoKnob() {
  if (K.giro === 'linked') {
    const l = A.saidas.filter(s => K.ligadas.includes(s.id));
    return { vol: l[0]?.vol ?? null, mudo: l.length > 0 && l.every(s => s.mudo), nome: 'Linked outputs' };
  }
  if (K.giro === 'app') {
    const a = A.apps.find(a => mesmoApp(a.exe, K.app));
    return a ? { vol: a.vol, mudo: a.mudo, nome: a.nome }
             : { vol: null, mudo: false, nome: K.app ? `${nomeApp(K.app)} isn’t playing sound` : 'No app chosen' };
  }
  if (GIRO_LIVRE[K.giro]) return { vol: null, mudo: false, ...GIRO_LIVRE[K.giro] };
  if (K.giro === 'focus') {
    return A.foco ? { vol: A.foco.vol, mudo: A.foco.mudo, nome: A.foco.nome || 'Focused app' }
                  : { vol: null, mudo: false, nome: A.foco_nome ? `${A.foco_nome} isn’t playing sound` : 'No app in focus' };
  }
  const p = A.saidas.find(s => s.padrao);
  return { vol: p?.vol ?? null, mudo: !!p?.mudo, nome: 'Windows volume' };
}

// until the send comes back, the requested value counts, not the one from events
const pendente = new Set();
const ouvintes = new Set();

export function aoEvento(f) { ouvintes.add(f); return () => ouvintes.delete(f); }

function aplicar(e) {
  for (const k in e) if (!pendente.has(k)) S[k] = e[k];
}

export async function iniciar() {
  await listen('k86', ({ payload: ev }) => {
    if (ev.t === 'pacote') { ui.pacote++; return; }
    if (ev.t === 'audio') { Object.assign(A, ev.audio); return; }
    if (ev.t === 'backup') { ui.prog = { acao: ev.acao, p: ev.p }; return; }
    if (ev.t === 'tela') { ui.tela = { feito: ev.feito, total: ev.total }; return; }
    if (ev.t === 'bloqueio') { aplicarBloqueio(ev); return; }
    if (ev.t === 'tecla') { desenho.atual?.tecla(ev.code, ev.down); return; }
    if (ev.t === 'barras') { L.barras = ev.b; return; }
    if (ev.t === 'anim') { if (L.animEnvio) L.animEnvio = { feito: ev.feito, total: ev.total }; return; }
    if (ev.t === 'reset') { ui.reset = true; L.desenhos = [null, null, null]; guardarDesenhos(); }
    if (ev.t === 'caps') S.caps = ev.caps;
    if (ev.estado) aplicar(ev.estado);
    ouvintes.forEach(f => f(ev));
  });
  aplicar(await invoke('estado'));
  invoke('bloqueio_estado').then(aplicarBloqueio).catch(() => {});
  invoke('audio_estado').then(a => { if (a) Object.assign(A, a); });
}

let leitura = 0;
export async function lerKnob() {
  const n = ++leitura;
  K.lendo = true;
  const r = await invoke('knob_ler').catch(() => null);
  if (n !== leitura) return;
  K.lendo = false;
  if (r?.ok) { Object.assign(K, r); K.falhou = false; }
  else { K.ok = false; K.falhou = true; }
}

// writes the gesture to the keyboard; until it comes back, the choice already shows
export async function mudarKnob(campo, valor) {
  const chave = campo === 'giro' ? 'knobGiro' : 'knobAperto';
  const antes = K[campo];
  clearTimeout(ack[chave]?.t);
  ack[chave] = { fase: 'sending', show: true };
  K[campo] = valor; leitura++;
  let r;
  try { r = await invoke('knob_mudar', { campo, valor }); } catch { r = null; }
  if (r && r.giro) Object.assign(K, r); else K[campo] = antes;
  const fase = r?.ok ? 'ok' : 'fail';
  ack[chave] = { fase, show: true, t: setTimeout(() => { ack[chave] = { fase, show: false }; }, 1500) };
}

export async function mudarPasso(passo) {
  const antes = K.passo;
  K.passo = passo;
  const r = await invoke('knob_passo', { passo }).catch(() => null);
  if (!r?.ok) K.passo = antes;
}

export async function ligarSaida(id, ligada) {
  const r = await invoke('knob_ligar', { id, ligada }).catch(() => null);
  if (r) K.ligadas = r.ligadas;
}

export async function escolherApp(app) {
  const antes = K.app;
  K.app = app;
  const r = await invoke('knob_app', { app }).catch(() => null);
  if (!r?.ok) K.app = antes;
}

export function gestoKnob(acao, dir) { invoke('knob_gesto', { acao, dir }).catch(() => {}); }

async function enviar(chave, campo, valor, chamada) {
  const antes = S[campo];
  clearTimeout(ack[chave]?.t);
  ack[chave] = { fase: 'sending', show: true };
  pendente.add(campo); S[campo] = valor;
  let r;
  try { r = await chamada(); } catch (e) { r = { ok: false }; }
  pendente.delete(campo);
  if (r?.estado) aplicar(r.estado); else if (!r?.ok) S[campo] = antes;
  const fase = r?.ok ? 'ok' : 'fail';
  ack[chave] = { fase, show: true, t: setTimeout(() => { ack[chave] = { fase, show: false }; }, 1500) };
  return r;
}

export async function mudarOpcao(k, v) {
  // ledOff and power saving go together, as with Fn + ]
  if (k === 'ledoff') { pendente.add('eco'); S.eco = v; }
  const r = await enviar(k, k, v, () => invoke('mudar_opcao', { chave: k, valor: v }));
  if (k === 'ledoff') { pendente.delete('eco'); S.eco = r?.estado ? r.estado.eco : S.ledoff; }
  return r;
}

export const desenho = { atual: null };

export async function trocarPerfil(n) {
  ui.ocupado = true;
  try { return await enviar('perfil', 'perfil', n, () => invoke('trocar_perfil', { n })); }
  finally { ui.ocupado = false; }
}

// ---------- key lock: the app discards every key on the PC (bloqueio.rs) ----------
function aplicarBloqueio(r) {
  const on = !!r?.on;
  if (on === ui.bloqueio) return;
  if (!on) desenho.atual?.soltar();
  ui.bloqueio = on;
  ui.travado = on; // navigation is frozen while keys are locked
}
export async function ligarBloqueio() {
  const r = await invoke('bloqueio_ligar').catch(() => null);
  aplicarBloqueio(r);
  return r ?? { on: false, erro: 'Couldn’t lock the keys.' };
}
export async function desligarBloqueio() {
  aplicarBloqueio(await invoke('bloqueio_desligar').catch(() => ({ on: false })));
}

// ---------- Lighting: main light (cmd 7) and side strip (cmd 8) ----------
// desenhos: what the app saw in each per-key color drawing ({ code: [r,g,b] } or null = unknown).
// The keyboard only returns the drawing on display, so the thumbnail comes from the last time it was chosen here.
function lerDesenhos() {
  try { const d = JSON.parse(localStorage.getItem('k86.desenhos')); if (Array.isArray(d) && d.length === 3) return d; } catch {}
  return [null, null, null];
}
function guardarDesenhos() { try { localStorage.setItem('k86.desenhos', JSON.stringify(L.desenhos)); } catch {} }
// anim: the per-key animation saved in the app ({ quadros: [{ code: LED [r,g,b] }], pausa in hundredths } or null)
// lendoDesenho: n (0–2) while the app reads that drawing from the keyboard
export const L = $state({ barras: Array(32).fill(0), desenhos: lerDesenhos(), musica: { saida: null }, anim: null, lendoDesenho: null, animEnvio: null });

const deHexMapa = m => Object.fromEntries(Object.entries(m).map(([k, v]) => [k, [0, 2, 4].map(i => parseInt(v.slice(i, i + 2), 16))]));
const paraHexMapa = m => Object.fromEntries(Object.entries(m).map(([k, v]) => [k, v.map(x => x.toString(16).padStart(2, '0')).join('')]));
export async function lerAnim() {
  const a = await invoke('animacao_ler').catch(() => null);
  L.anim = a?.quadros?.length ? { quadros: a.quadros.map(deHexMapa), pausa: a.pausa ?? 50 } : null;
}
// use the saved animation: the keyboard does not return the frames and it is unknown whether they survive power-off, so resend everything
export async function tocarAnim(chave) {
  if (!L.anim) return;
  clearTimeout(ack[chave]?.t);
  ack[chave] = { fase: 'sending', show: true };
  return enviarAnim(L.anim.quadros.map(paraHexMapa), L.anim.pausa).then(r => {
    const fase = r?.ok ? 'ok' : 'fail';
    ack[chave] = { fase, show: true, t: setTimeout(() => { ack[chave] = { fase, show: false }; }, 1500) };
    return r;
  });
}
// animation send (frames in LED hex); L.animEnvio shows the progress while the keyboard is frozen
export async function enviarAnim(quadros, pausa) {
  L.animEnvio = { feito: 0, total: quadros.length };
  const r = await invoke('animacao_gravar', { quadros, pausa, brilho: 4 }).catch(() => null);
  L.animEnvio = null;
  if (r?.estado) aplicar(r.estado);
  return r;
}

// one write at a time per light; fast changes (dragging the control) keep only the last one
const fila = { luz: null, lateral: null }, gravando = { luz: false, lateral: false };
export function mudarLuz(qual, campos, chave) {
  const atual = S[qual];
  const novo = { ...atual, ...campos, rgb: [...(campos.rgb ?? atual.rgb)] };
  S[qual] = novo;
  pendente.add(qual);
  fila[qual] = { novo, chave };
  clearTimeout(ack[chave]?.t);
  ack[chave] = { fase: 'sending', show: true };
  if (!gravando[qual]) gravarLuz(qual, atual);
}
async function gravarLuz(qual, antes) {
  gravando[qual] = true;
  let r = null, chave;
  while (fila[qual]) {
    const { novo } = fila[qual]; chave = fila[qual].chave; fila[qual] = null;
    // a drawing the app has never seen: read it for the thumbnail (the keyboard freezes ~1 s); the screen shows it is reading
    const n = (novo.opcao >> 4) & 3, ler = qual === 'luz' && novo.modo === 13 && !L.desenhos[n];
    if (ler) L.lendoDesenho = n;
    try { r = await invoke('luz_mudar', { qual: qual === 'luz' ? 7 : 8, luz: novo, lerDesenho: ler }); } catch { r = null; }
    if (ler) L.lendoDesenho = null;
    if (r?.ok) {
      antes = novo;
      if (qual === 'luz' && novo.modo === 13 && r.desenho) {
        const hex = r.desenho, d = {};
        for (const c in hex) d[c] = [0, 2, 4].map(i => parseInt(hex[c].slice(i, i + 2), 16));
        L.desenhos[(novo.opcao >> 4) & 3] = d; guardarDesenhos();
      }
    }
    if (fila[qual]) ack[chave] = { fase: r?.ok ? 'ok' : 'fail', show: false };
  }
  gravando[qual] = false;
  pendente.delete(qual);
  if (r?.estado) aplicar(r.estado); else S[qual] = antes;
  const fase = r?.ok ? 'ok' : 'fail';
  ack[chave] = { fase, show: true, t: setTimeout(() => { ack[chave] = { fase, show: false }; }, 1500) };
}

export async function lerMusica() {
  const r = await invoke('musica_ler').catch(() => null);
  if (r) L.musica = r;
}
export async function mudarSaidaMusica(id) {
  L.musica.saida = id;
  const r = await invoke('musica_saida', { id }).catch(() => null);
  if (r) L.musica = r;
}
