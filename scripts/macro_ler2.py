import sys, time; sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb, hid, tela_direta as td
d = hid.Hid(kb.pick("PID_4015&MI_02"))
def q(*b, ck=True):
    m = bytearray(64); m[:len(b)] = bytes(b)
    if ck: td.ck(m)
    d.set(m); time.sleep(0.08); return d.get()
print("128 ->", q(128)[:8].hex(" "))
for c in (150, 139):
    for ck in (True, False):
        print(c, "ck" if ck else "sem", "->", q(c, 0, 0, ck=ck)[:16].hex(" "))
        print("128 ->", q(128)[:4].hex(" "))
