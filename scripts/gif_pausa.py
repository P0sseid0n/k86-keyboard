"""Envia GIF direto pelo USB: pacotes rápidos dentro do quadro, pausa entre quadros."""
import sys, time
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb, hid, tela_direta as td
from tela import rgb565_colunas, bbox


def enviar_gif(frames, atraso, pausa=0.3, intervalo=0.00032, rect=None):  # padrão seguro validado (CUIDADOS.md)
    p = kb.pick("PID_4015&MI_02"); d = hid.Hid(p)
    rect = rect or bbox(frames)
    dados = [rgb565_colunas(f, rect) for f in frames]; total = len(frames)
    t0 = time.perf_counter()
    ta = td.anunciar(d, total, atraso, len(dados[0]), rect, timeout=120.0, reenvio=0.1)
    msg = bytearray(64)
    for q, dd in enumerate(dados):
        if q > 0:
            time.sleep(pausa)
        n = (len(dd) + 55) // 56; prox = time.perf_counter()
        for c in range(n):
            ped = dd[56 * c:56 * c + 56]
            msg[0:8] = bytes([37, q, total, atraso, c & 255, c >> 8, len(ped), 0])
            msg[8:64] = ped + bytes(56 - len(ped)); td.ck(msg)
            td._espera_ate(prox); d.set(msg); prox = time.perf_counter() + intervalo
    d.close()
    return time.perf_counter() - t0, ta
