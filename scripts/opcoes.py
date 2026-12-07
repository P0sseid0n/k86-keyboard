"""Lê e interpreta as opções do K86 (cmd 134)."""
import sys, time
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb, hid, tela_direta as td

NOMES = ["winLock(b0)", "bit1(app:'mac')", "bit2(system ao gravar)", "wasd<->setas(b3)", "ledOff(b4)", "sLedOff(b5)", "keyboardMode(b6)", "keyboardLock(b7)"]


def ler(d):
    m = bytearray(64); m[0] = 134; td.ck(m); d.set(m); time.sleep(0.1)
    return d.get()[:8]


def mostrar(r):
    b2 = r[2]
    lig = [NOMES[i] for i in range(8) if b2 >> i & 1]
    return "%s | byte2=0x%02X ligados: %s | byte3=0x%02X | economia=%d" % (r.hex(" "), b2, lig or "nenhum", r[3], r[4])


if __name__ == "__main__":
    d = hid.Hid(kb.pick("PID_4015&MI_02"))
    print(mostrar(ler(d)))
    d.close()


def gravar(d, byte2=None, byte3=None, byte4=None):
    """Grava as opções mantendo o que não for informado (cmd 6, BIT7)."""
    atual = ler(d)
    m = bytearray(64); m[0] = 6; m[1] = atual[1]
    m[2] = atual[2] if byte2 is None else byte2
    m[3] = atual[3] if byte3 is None else byte3
    m[4] = atual[4] if byte4 is None else byte4
    td.ck(m); d.set(m); time.sleep(0.6)
    return ler(d)
