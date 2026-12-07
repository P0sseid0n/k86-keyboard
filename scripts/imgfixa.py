"""Grava uma imagem fixa (total=1) num espaço, com um único anúncio, como o app faz para PNG."""
import sys, time, struct
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb, hid, tela_direta as td
from tela import rgb565_colunas


def gravar(d, img, espaco, rect=(0, 0, 240, 135), intervalo=0.0001):
    dados = rgb565_colunas(img, rect)
    l, t, r, b = rect
    n = bytearray(64); n[0] = 165; n[1] = espaco; n[2] = 1; n[3] = 0
    ln = struct.pack("<I", len(dados)); n[4], n[5], n[16], n[17] = ln
    n[8], n[9], n[10], n[11] = l & 255, t & 255, r & 255, b & 255
    n[12], n[13], n[14], n[15] = l >> 8, t >> 8, r >> 8, b >> 8
    td.ck(n)
    t0 = time.perf_counter()
    while True:
        d.set(n); time.sleep(0.02); resp = d.get()
        if resp[0] == 165 and resp[1] == 1:
            break
        if time.perf_counter() - t0 > 120:
            raise RuntimeError("anúncio não confirmado")
        time.sleep(0.1)
    ta = time.perf_counter() - t0
    msg = bytearray(64); nn = (len(dados) + 55) // 56; prox = time.perf_counter()
    for c in range(nn):
        ped = dados[56 * c:56 * c + 56]
        msg[0:8] = bytes([37, espaco, 1, 0, c & 255, c >> 8, len(ped), 0])
        msg[8:64] = ped + bytes(56 - len(ped)); td.ck(msg)
        td._espera_ate(prox); d.set(msg); prox = time.perf_counter() + intervalo
    return ta
