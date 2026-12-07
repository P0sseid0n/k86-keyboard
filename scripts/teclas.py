"""Remapeamento de teclas do K86 (cmd 19 = camada normal, cmd 21 = camada Fn), leitura pelo cmd 137."""
import sys, time
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import tela_direta as td

BOTAO_ESQ, BOTAO_DIR, BOTAO_APERTA = 96, 97, 78
PADRAO = {96: (3, 0, 234, 0), 97: (3, 0, 233, 0), 78: (3, 0, 226, 0)}


def gravar(d, idx, codigo, fn=False, perfil=0):
    m = bytearray(64); m[0] = 21 if fn else 19; m[1] = perfil; m[2] = idx
    m[8:12] = bytes(codigo); td.ck(m); d.set(m); time.sleep(0.5)  # com menos de ~0,5 s as primeiras gravações se perdem


def ler_mapa(d, perfil=0):
    out = b""
    for pg in range(8):
        m = bytearray(64); m[0] = 137; m[1] = perfil; m[2] = pg; td.ck(m); d.set(m); time.sleep(0.1)
        out += d.get()
    return out


def tecla(mapa, idx):
    return tuple(mapa[4 * idx:4 * idx + 4])
