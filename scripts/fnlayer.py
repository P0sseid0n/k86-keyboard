"""Camada Fn do K86: ler (cmd 144) e gravar inteira (cmd 16, 9 páginas de 56 bytes = 504 bytes)."""
import sys, time; sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import tela_direta as td
def ler(d, camada=0):
    out = b""
    for p in range(8):
        m = bytearray(64); m[0] = 144; m[1] = camada; m[2] = p; td.ck(m); d.set(m); time.sleep(0.08); out += d.get()
    return out
def gravar(d, mapa, camada=0):
    mapa = bytes(mapa)[:504].ljust(504, b"\0")
    for p in range(9):
        m = bytearray(64); m[0] = 16; m[1] = camada; m[2] = 0xF8; m[3] = 1; m[4] = p
        td.ck(m); m[8:] = mapa[56 * p:56 * p + 56]; d.set(m); time.sleep(0.03)
    time.sleep(1.0)

def gravar_mapa(d, mapa, perfil=0):
    """Mapa normal inteiro: cmd 9, mesmo formato do 16 (byte1 = perfil)."""
    mapa = bytes(mapa)[:504].ljust(504, b"\0")
    for p in range(9):
        m = bytearray(64); m[0] = 9; m[1] = perfil; m[2] = 0xF8; m[3] = 1; m[4] = p
        td.ck(m); m[8:] = mapa[56 * p:56 * p + 56]; d.set(m); time.sleep(0.03)
    time.sleep(1.0)
