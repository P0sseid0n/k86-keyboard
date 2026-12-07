"""Luz lateral do K86: cmd 8 (gravar, checksum BIT8 no byte 8), cmd 136 (ler)."""
import sys, time
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import tela_direta as td


def ck8(m):
    m[8] = (255 - (sum(m[0:8]) & 255)) & 255
    return m


def gravar(d, modo, velocidade=0, brilho=4, opcao=7, rgb=(255, 255, 255)):
    m = bytearray(64); m[0] = 8; m[1] = modo; m[2] = velocidade; m[3] = brilho; m[4] = opcao
    m[5], m[6], m[7] = rgb; ck8(m); d.set(m); time.sleep(0.5)


def ler(d):
    m = bytearray(64); m[0] = 136; td.ck(m); d.set(m); time.sleep(0.1)
    return d.get()[:8]
