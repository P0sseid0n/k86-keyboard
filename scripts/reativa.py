"""Luz reativa do K86: modo 21 (cor da tela, cmd 14) e modos 20/22 (música, cmd 13)."""
import sys, time
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import tela_direta as td
from lateral import ck8


def luz(d, modo, vel_byte, brilho, opcao, rgb=(0, 0, 0)):
    m = bytearray(64); m[0] = 7; m[1] = modo; m[2] = vel_byte; m[3] = brilho; m[4] = opcao
    m[5], m[6], m[7] = rgb; ck8(m); d.set(m); time.sleep(0.5)


def ler_luz(d):
    m = bytearray(64); m[0] = 135; td.ck(m); d.set(m); time.sleep(0.1)
    return d.get()[:8]


def cor_tela(d, r, g, b):
    m = bytearray(64); m[0] = 14; m[1] = r; m[2] = g; m[3] = b; m[4] = 255; td.ck(m); d.set(m)


def musica(d, barras):
    m = bytearray(64); m[0] = 13; m[7] = 255 - 13
    m[8:8 + len(barras)] = bytes(barras); d.set(m)
