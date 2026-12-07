"""Teste rápido da luz principal pelo cabo: luz_teste.py modo vel_bruta brilho opcao R G B (decimal ou 0x..). Sem args: restaura o branco do usuário."""
import sys, time; sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb, hid, tela_direta as td
def luz(d, modo, vel, brilho, opc, r, g, b):
    m = bytearray(64); m[:8] = bytes([7, modo, vel, brilho, opc, r, g, b]); m[8] = (255 - (sum(m[:8]) & 255)) & 255
    d.set(m); time.sleep(1.5)
    q = bytearray(64); q[0] = 135; td.ck(q); d.set(q); time.sleep(0.1); return d.get()[:8].hex(" ")
if __name__ == "__main__":
    a = [int(x, 0) for x in sys.argv[1:]] or [1, 4, 4, 7, 0xB4, 0xB4, 0xB4]
    d = hid.Hid(kb.pick("PID_4015&MI_02")); print("lido:", luz(d, *a)); d.close()
