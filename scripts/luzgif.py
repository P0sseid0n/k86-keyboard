"""Luz animada por tecla (modo 66): [24] inicia, [25, pág, quadro, total, pausa cs, 0,0, ck] + 56 bytes RGB (128 teclas, 7 páginas)."""
import sys, time; sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import tela_direta as td, reativa
def enviar(d, quadros, pausa_cs, brilho=4):
    reativa.luz(d, 66, 4, brilho, 0, (0, 0, 0))
    m = bytearray(64); m[0] = 24; td.ck(m); d.set(m); time.sleep(0.5)
    for q, cores in enumerate(quadros):          # cores: lista de 128 (r,g,b)
        dados = bytes(c for rgb in cores for c in rgb)
        for p in range(0, len(dados), 56):
            m = bytearray(64); m[0] = 25; m[1] = p // 56; m[2] = q; m[3] = len(quadros); m[4] = pausa_cs
            td.ck(m); m[8:8 + len(dados[p:p + 56])] = dados[p:p + 56]; d.set(m); time.sleep(0.02)
