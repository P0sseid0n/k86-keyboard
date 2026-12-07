"""Cor por tecla do K86: cmd 20 [20, desenho, índice, ..., R, G, B em 8..10]; mostrar com modo 13 da luz principal."""
import os, sys, time, re
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import tela_direta as td

_s = open(os.path.expandvars(r"%LOCALAPPDATA%/Programs/Attack Shark Driver/resources/app/dist/static/js/main_ce30f667.js"), encoding="utf-8", errors="replace").read()
LXT = [int(x) for x in re.search(r"[,;\s]Lxt=\[([0-9,]+)\]", _s).group(1).split(",")]
del _s


def indice(hid):
    for i in range(0, 512, 4):
        if LXT[i:i + 4] == [0, 0, hid, 0]:
            return i // 4
    return None


def pintar(d, desenho, idx, rgb, pausa=0.3):
    m = bytearray(64); m[0] = 20; m[1] = desenho; m[2] = idx
    m[8], m[9], m[10] = rgb; td.ck(m); d.set(m); time.sleep(pausa)
