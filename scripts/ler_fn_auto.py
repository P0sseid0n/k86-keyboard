import sys, time; sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb, hid, tela_direta as td
d = hid.Hid(kb.pick("PID_4015&MI_02"))
def q(*b):
    m = bytearray(64); m[:len(b)] = bytes(b); td.ck(m); d.set(m); time.sleep(0.08); return d.get()
print("ref 128:", q(128)[:4].hex(" "))
print("151 auto-os:", q(151)[:16].hex(" "))
print("ref 128:", q(128)[:4].hex(" "))
for idx in (0, 1):
    out = b""
    for p in range(8):
        r = q(144, idx, p); out += r
    open("fn_144_idx%d.bin" % idx, "wb").write(out)
    print("144 idx", idx, "pág0:", out[:32].hex(" "))
    print("   distintos de pág0..7 iguais a 128?", out[:4].hex())
