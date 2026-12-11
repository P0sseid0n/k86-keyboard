// What the keyboard's screen is showing now, played on every drawing of the K86 (Home, Lighting and the
// section-change camera's copies). The keyboard can't send its images back, so this follows the app's record:
// the main page is the last slot written. Slot 0 (GIF) plays with the range, framing and speed of the send;
// still images show their adjusted preview. Unknown (sent outside the app) shows "?", empty shows black.
//
// Each drawing has a <canvas class="tela-viva"> in its screen. One loop paints every such canvas in the page,
// including ones that appear later (camera copies are clones and start blank).
import { invoke } from '@tauri-apps/api/core';
import { W, H, decodificar, quadroFinal, tempoQuadro } from './tela.js';

const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;

let atual = { chave: '', modo: '?', quadros: [], dt: 100 };
let i = 0, ultimo = 0, laco = 0, pedidos = 0, pendente = '';
const pintado = new WeakMap(); // canvas → frame index (or -1 for "?"/empty) it last showed

function liberar(q) { q.forEach(b => b.close?.()); }

function pintar(cv) {
  const ctx = cv.getContext('2d');
  if (!ctx) return;
  if (atual.modo === 'imagem') { ctx.drawImage(atual.quadros[i] ?? atual.quadros[0], 0, 0, W, H); return; }
  ctx.fillStyle = '#000';
  ctx.fillRect(0, 0, W, H);
  if (atual.modo === '?') {
    ctx.fillStyle = '#64748b';
    ctx.font = '600 56px Inter, system-ui, sans-serif';
    ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
    ctx.fillText('?', W / 2, H / 2 + 2);
  }
}

function passo() {
  const agora = performance.now();
  const anima = atual.modo === 'imagem' && atual.quadros.length > 1;
  if (anima && agora - ultimo >= atual.dt) { ultimo = agora; i = (i + 1) % atual.quadros.length; }
  const marca = atual.modo === 'imagem' ? i : -1;
  for (const cv of document.querySelectorAll('canvas.tela-viva')) {
    if (pintado.get(cv) === marca && cv.dataset.chave === atual.chave) continue;
    pintar(cv);
    pintado.set(cv, marca);
    cv.dataset.chave = atual.chave;
  }
  // animating: at the frame pace; still: a slow check for new canvases (camera copies)
  laco = setTimeout(passo, anima ? Math.max(30, Math.min(atual.dt, 100)) : 250);
}

async function imagem(url) {
  const blob = await (await fetch(url)).blob();
  return createImageBitmap(blob);
}

/**
 * Updates what the screen shows from the Screen section's record and gallery.
 * Called whenever they change; does nothing when the main page is the same as before.
 */
export async function definirTela(registro, itens) {
  const p = registro?.principal;
  const l = p == null ? null : registro.lugares[p];
  const item = l?.item ? itens.find(x => x.id === l.item) : null;
  const estado = l?.estado === 'cheio' ? 'cheio' : l?.estado === 'vazio' ? 'vazio' : '?';
  const chave = `${p}|${estado}|${l?.quando ?? ''}`;
  if (chave === atual.chave || chave === pendente) return;
  const meu = ++pedidos; pendente = chave;

  let novo = { chave, modo: estado === 'cheio' ? 'imagem' : estado, quadros: [], dt: 100 };
  if (estado === 'cheio') {
    try {
      if (p === 0 && item && l.ajuste && !reduce) {
        const buf = await invoke('tela_arquivo', { id: item.id });
        const d = await decodificar(new Uint8Array(buf), item.ext);
        const a = l.ajuste;
        const ini = Math.min(a.ini ?? 0, d.quadros.length - 1);
        const fim = Math.min(a.fim ?? d.quadros.length - 1, d.quadros.length - 1);
        novo.quadros = await Promise.all(d.quadros.slice(ini, fim + 1)
          .map(b => createImageBitmap(quadroFinal(b, a, new OffscreenCanvas(W, H)))));
        liberar(d.quadros);
        novo.dt = tempoQuadro(a.atraso ?? 100, a.area ?? W * H);
      } else if (l.miniatura) {
        novo.quadros = [await imagem(l.miniatura)];
      } else {
        novo.modo = '?';
      }
    } catch {
      // the file is gone or can't be decoded: fall back to the preview, then to "?"
      try { novo.quadros = l.miniatura ? [await imagem(l.miniatura)] : []; } catch { novo.quadros = []; }
      if (!novo.quadros.length) novo.modo = '?';
    }
  }
  // a newer change arrived while this one was decoding: drop this one
  if (meu !== pedidos) { liberar(novo.quadros); return; }
  pendente = '';
  const velho = atual.quadros;
  atual = novo; i = 0; ultimo = performance.now();
  liberar(velho);
  clearTimeout(laco); passo();
}

passo();
