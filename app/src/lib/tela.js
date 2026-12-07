// Imagens para a tela 240×135 do K86 (PROTOCOLO.md §12): decodificar, enquadrar, codificar em RGB565.

export const W = 240, H = 135;
export const MAX_QUADROS = 122;

// O teclado gasta um tempo fixo para tirar cada quadro da memória e desenhar, que se soma ao atraso mandado.
// Medido em 2026-12-03 com o Pato (104 quadros, tela cheia): atraso 20 → ~91 ms por quadro; 100 → ~168 ms.
// Para área menor (fundo preto não é enviado), supõe-se proporcional à área: ainda não medido.
export const SOBRECARGA_MS = 70;
export const sobrecarga = (area = W * H) => (SOBRECARGA_MS * area) / (W * H);
/** Tempo real de cada quadro no teclado, em ms. */
export const tempoQuadro = (atraso, area) => atraso + sobrecarga(area);
/** Atraso a mandar para o quadro durar `ms` no teclado. */
export const atrasoPara = (ms, area) => Math.max(10, Math.min(255, Math.round(ms - sobrecarga(area))));

const MIME = { gif: 'image/gif', png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', webp: 'image/webp', bmp: 'image/bmp' };

/** Todos os quadros como ImageBitmap, com a duração de cada um em ms. */
export async function decodificar(bytes, ext) {
  const type = MIME[ext] ?? 'image/png';
  if ('ImageDecoder' in window) {
    const dec = new ImageDecoder({ data: bytes, type });
    await dec.tracks.ready;
    const n = dec.tracks.selectedTrack?.frameCount || 1;
    const quadros = [], duracoes = [];
    for (let i = 0; i < n; i++) {
      const { image } = await dec.decode({ frameIndex: i });
      quadros.push(await createImageBitmap(image));
      duracoes.push(Math.round((image.duration ?? 0) / 1000));
      image.close();
    }
    dec.close();
    return { quadros, duracoes };
  }
  const bmp = await createImageBitmap(new Blob([bytes], { type }));
  return { quadros: [bmp], duracoes: [0] };
}

export function ajustePadrao(n, duracoes = []) {
  const d = duracoes.find(x => x > 0) ?? 100;
  return { modo: 'fill', zoom: 1, x: 0, y: 0, giro: 0, ini: 0, fim: Math.min(n, MAX_QUADROS) - 1, atraso: atrasoPara(d) };
}

/** Escala da imagem na tela de 240×135, antes do zoom. */
export function escalaBase(bmp, a) {
  const deitada = a.giro % 180 !== 0;
  const w = deitada ? bmp.height : bmp.width, h = deitada ? bmp.width : bmp.height;
  return a.modo === 'fit' ? Math.min(W / w, H / h) : Math.max(W / w, H / h);
}

/** Desenha a imagem ajustada num retângulo (ox, oy) de largura 240·k. */
export function desenhar(ctx, bmp, a, k = 1, ox = 0, oy = 0) {
  const s = escalaBase(bmp, a) * a.zoom * k;
  ctx.save();
  ctx.translate(ox + (W / 2 + a.x) * k, oy + (H / 2 + a.y) * k);
  ctx.rotate((a.giro * Math.PI) / 180);
  ctx.drawImage(bmp, (-bmp.width * s) / 2, (-bmp.height * s) / 2, bmp.width * s, bmp.height * s);
  ctx.restore();
}

/** O quadro como o teclado vai mostrar: 240×135, fundo preto. */
export function quadroFinal(bmp, a, cv = new OffscreenCanvas(W, H)) {
  const ctx = cv.getContext('2d', { willReadFrequently: true });
  ctx.imageSmoothingQuality = 'high';
  ctx.fillStyle = '#000';
  ctx.fillRect(0, 0, W, H);
  desenhar(ctx, bmp, a);
  return cv;
}

export async function miniatura(bmp, a) {
  const cv = document.createElement('canvas');
  cv.width = W; cv.height = H;
  quadroFinal(bmp, a, cv);
  return cv.toDataURL('image/png');
}

function rgb565(d, i) {
  return ((d[i] >> 3) << 11) | ((d[i + 1] >> 2) << 5) | (d[i + 2] >> 3);
}

/** Retângulo que cobre todos os pixels não pretos dos quadros. */
function retangulo(px) {
  let l = W, t = H, r = 0, b = 0;
  for (const d of px) {
    for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
      if (rgb565(d, (y * W + x) * 4)) { if (x < l) l = x; if (x >= r) r = x + 1; if (y < t) t = y; if (y >= b) b = y + 1; }
    }
  }
  return r === 0 ? [0, 0, 1, 1] : [l, t, r, b]; // tudo preto: um pixel basta
}

/** Área (px) que o envio vai ocupar com este ajuste: define o tempo real de cada quadro. */
export function areaEnvio(quadros, a) {
  const px = quadros.slice(a.ini, a.fim + 1).map(b => quadroFinal(b, a).getContext('2d').getImageData(0, 0, W, H).data);
  const [l, t, r, b] = retangulo(px);
  return (r - l) * (b - t);
}

/**
 * Quadros escolhidos em RGB565 (byte alto primeiro), coluna por coluna, só do retângulo com conteúdo:
 * o resto da tela fica preto, como o app oficial faz. Devolve o corpo para `tela_enviar`.
 */
export function codificar(lugar, quadros, a) {
  const usados = lugar === 0 ? quadros.slice(a.ini, a.fim + 1) : [quadros[a.ini] ?? quadros[0]];
  const px = usados.map(b => quadroFinal(b, a).getContext('2d').getImageData(0, 0, W, H).data);
  const [l, t, r, b] = retangulo(px);
  const tam = (r - l) * (b - t) * 2;
  const corpo = new Uint8Array(16 + tam * px.length);
  const dv = new DataView(corpo.buffer);
  corpo[0] = lugar; corpo[1] = lugar === 0 ? a.atraso : 0;
  dv.setUint16(4, l, true); dv.setUint16(6, t, true); dv.setUint16(8, r, true); dv.setUint16(10, b, true);
  let o = 16;
  for (const d of px) {
    for (let x = l; x < r; x++) for (let y = t; y < b; y++) {
      const v = rgb565(d, (y * W + x) * 4);
      corpo[o++] = v >> 8; corpo[o++] = v & 255;
    }
  }
  return { corpo, quadros: px.length, rect: [l, t, r, b] };
}

/** Segundos, pelo ritmo seguro medido (GIF de 104 quadros cheios ≈ 92 s). */
export function estimar(n, area = W * H) {
  const pacotes = Math.ceil((area * 2) / 56);
  return 1 + n * (pacotes * 0.0005) + Math.max(0, n - 1) * 0.3;
}

export function duracao(s) {
  s = Math.max(1, Math.round(s));
  if (s < 60) return `${s} s`;
  const m = Math.floor(s / 60), r = s % 60;
  return r ? `${m} min ${r} s` : `${m} min`;
}
