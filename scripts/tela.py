"""Envio de imagens para a tela do K86 pelo iot_driver (mesmo protocolo do app oficial)."""
import sys, time, struct
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb
from PIL import Image, ImageDraw, ImageFont

import http.client

_conn = None


def _send_rapido(path, msg, checksum=1):
    """sendMsg reaproveitando a conexão HTTP (0,4 ms em vez de ~6 ms por chamada)."""
    global _conn
    pl = kb.field_bytes(1, path.encode()) + kb.field_bytes(2, bytes(msg)) + kb.field_int(3, checksum)
    body = b"\x00" + struct.pack(">I", len(pl)) + pl
    for tent in range(2):
        try:
            if _conn is None:
                _conn = http.client.HTTPConnection("127.0.0.1", 3814, timeout=5)
            _conn.request("POST", "/driver.DriverGrpc/sendMsg", body,
                          {"Content-Type": "application/grpc-web+proto", "X-Grpc-Web": "1"})
            data = _conn.getresponse().read()
            break
        except (http.client.HTTPException, OSError):
            _conn = None
            if tent:
                raise
    msgs, i = [], 0
    while i + 5 <= len(data):
        ln = struct.unpack(">I", data[i + 1:i + 5])[0]
        msgs.append((data[i], data[i + 5:i + 5 + ln])); i += 5 + ln
    return msgs


kb.send = _send_rapido

W, H = 240, 135
CMD_ANUNCIO, CMD_DADOS = 165, 37


def rgb565_colunas(img, rect):
    """Pixels do retângulo, coluna por coluna, RGB565 com byte alto primeiro (como o app)."""
    l, t, r, b = rect
    px = img.convert("RGB").load()
    out = bytearray()
    for x in range(l, r):
        for y in range(t, b):
            R, G, B = px[x, y]
            v = ((R >> 3) << 11) | ((G >> 2) << 5) | (B >> 3)
            out += bytes([v >> 8, v & 0xFF])
    return bytes(out)


def bbox(frames):
    """Retângulo que cobre todos os pixels não pretos (como o Gmr do app)."""
    l, t, r, b = W, H, 0, 0
    for f in frames:
        bb = f.convert("RGB").getbbox()
        if bb:
            l, t = min(l, bb[0]), min(t, bb[1])
            r, b = max(r, bb[2]), max(b, bb[3])
    return (0, 0, W, H) if r == 0 else (l, t, r, b)


def anunciar(path, total, atraso, tamanho, rect):
    l, t, r, b = rect
    n = bytearray(18)
    n[0] = CMD_ANUNCIO; n[1] = 0; n[2] = total; n[3] = atraso
    ln = struct.pack("<I", tamanho)
    n[4], n[5], n[16], n[17] = ln[0], ln[1], ln[2], ln[3]
    n[8], n[9], n[10], n[11] = l & 255, t & 255, r & 255, b & 255
    n[12], n[13], n[14], n[15] = l >> 8, t >> 8, r >> 8, b >> 8
    msg = bytes(n) + bytes(64 - 18)
    for tent in range(11):
        kb.send(path, msg, 0)  # CheckSumType.BIT7, como o app (writeFeatureCmd(n, 0))
        time.sleep(0.1)
        resp = [x for f, x in kb.read(path) if not f & 0x80]
        d = dict(kb.parse(resp[0])).get(2, b"") if resp else b""
        if d and d[0] == CMD_ANUNCIO and d[1] == 1:
            return True
        if d and d[0] == CMD_ANUNCIO and d[1] != 0:
            return False
    return False


def enviar_quadro(path, dados, quadro, total, atraso, espera):
    n = (len(dados) + 55) // 56
    for c in range(n):
        pedaco = dados[56 * c:56 * c + 56]
        hdr = bytes([CMD_DADOS, quadro, total, atraso, c & 255, c >> 8, len(pedaco), 0])
        msg = hdr + pedaco + bytes(56 - len(pedaco))
        if espera:
            time.sleep(espera)
        r = kb.send(path, msg, 0)  # BIT7, como o app
        if r and r[0][1]:
            erro = dict(kb.parse(r[0][1])).get(1)
            if erro:
                raise RuntimeError(f"erro no pacote {c}: {erro}")
    return n


def enviar(path, frames, atraso, rect=None, espera=0.001):
    rect = rect or bbox(frames)
    dados = [rgb565_colunas(f, rect) for f in frames]
    t0 = time.perf_counter()
    if not anunciar(path, len(frames), atraso, len(dados[0]), rect):
        raise RuntimeError("teclado não confirmou o anúncio")
    time.sleep(0.1)
    pacotes = 0
    for i, d in enumerate(dados):
        pacotes += enviar_quadro(path, d, i, len(frames), atraso, espera)
    return time.perf_counter() - t0, pacotes, rect


def imagem_teste(texto, cor=(0, 90, 200)):
    img = Image.new("RGB", (W, H), cor)
    d = ImageDraw.Draw(img)
    try:
        f = ImageFont.truetype("arialbd.ttf", 34)
    except OSError:
        f = ImageFont.load_default()
    d.rectangle([2, 2, W - 3, H - 3], outline=(255, 255, 255), width=3)
    d.text((W // 2, H // 2), texto, fill=(255, 255, 255), font=f, anchor="mm")
    return img


def quadros_gif(caminho):
    im = Image.open(caminho)
    fr, i = [], 0
    try:
        while True:
            fr.append(im.convert("RGB").copy()); i += 1; im.seek(i)
    except EOFError:
        pass
    return fr
