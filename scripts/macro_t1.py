import sys, time; sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb, hid, macro, tela_direta as td
d = hid.Hid(kb.pick("PID_4015&MI_02"))
def ler139(idx):
    out = b""
    for p in range(4):
        m = bytearray(64); m[0] = 139; m[1] = idx; m[2] = p; td.ck(m); d.set(m); time.sleep(0.08); out += d.get()
    return out
ev = [(4,"down",10),(4,"up",10),(5,"down",10),(5,"up",10),(6,"down",10),(6,"up",10)]
dados = macro.codificar(ev, 1); print("enviando", dados.hex(" "))
macro.gravar(d, 0, dados)
r = ler139(0); print("139:", r[:32].hex(" ")); print(macro.decodificar(r))
for i in (1,):
    print("139 idx1:", ler139(1)[:16].hex(" "))
