"""Envio de imagens para a tela do K86 direto pelo USB (sem iot_driver), na velocidade máxima."""
import sys, time, struct
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import hid
from tela import rgb565_colunas, bbox, imagem_teste, quadros_gif, W, H

CMD_ANUNCIO, CMD_DADOS = 165, 37


def ck(m):
    m[7] = (255 - (sum(m[0:7]) & 255)) & 255
    return m


def anunciar(dev, total, atraso, tamanho, rect, timeout=10.0, reenvio=0.05):
    l, t, r, b = rect
    n = bytearray(64)
    n[0] = CMD_ANUNCIO; n[2] = total; n[3] = atraso
    ln = struct.pack("<I", tamanho)
    n[4], n[5], n[16], n[17] = ln[0], ln[1], ln[2], ln[3]
    n[8], n[9], n[10], n[11] = l & 255, t & 255, r & 255, b & 255
    n[12], n[13], n[14], n[15] = l >> 8, t >> 8, r >> 8, b >> 8
    ck(n)
    # Ler cedo demais (ex.: a cada 2 ms) atrapalha o teclado. Ele confirma em ~10 ms
    # com 1 quadro; com mais quadros pode demorar. Espera crescente; reenvia como o app.
    # Com muitos quadros, ler cedo ou reenviar logo impede a confirmação.
    # Se a tela ainda está ocupada (gravando a imagem anterior), o teclado responde 0 e
    # não tenta de novo sozinho: é preciso reenviar o anúncio, como o app faz.
    t0 = time.perf_counter()
    primeira = 0.010 + 0.001 * total
    while time.perf_counter() - t0 < timeout:
        dev.set(n)
        time.sleep(primeira)
        resp = dev.get()
        if resp[0] == CMD_ANUNCIO and resp[1] == 1:
            return time.perf_counter() - t0
        time.sleep(reenvio)
    raise RuntimeError("teclado não confirmou o anúncio")


def _espera_ate(t):
    while time.perf_counter() < t:
        pass


def enviar(dev, frames, atraso, rect=None, pausa_pos_anuncio=0.0, intervalo=0.00014):  # ~0,32 ms por pacote; 0,21 perde pacotes, 0,27 funciona
    rect = rect or bbox(frames)
    dados = [rgb565_colunas(f, rect) for f in frames]
    total = len(frames)
    t0 = time.perf_counter()
    t_anuncio = anunciar(dev, total, atraso, len(dados[0]), rect)
    if pausa_pos_anuncio:
        time.sleep(pausa_pos_anuncio)
    pacotes = 0
    msg = bytearray(64)
    prox = time.perf_counter()
    for q, d in enumerate(dados):
        n = (len(d) + 55) // 56
        for c in range(n):
            pedaco = d[56 * c:56 * c + 56]
            msg[0:8] = bytes([CMD_DADOS, q, total, atraso, c & 255, c >> 8, len(pedaco), 0])
            msg[8:64] = pedaco + bytes(56 - len(pedaco))
            ck(msg)
            _espera_ate(prox)
            dev.set(msg)
            prox = time.perf_counter() + intervalo
        pacotes += n
    return time.perf_counter() - t0, t_anuncio, pacotes, rect
