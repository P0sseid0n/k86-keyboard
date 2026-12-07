import sys, time, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sem_fio as sf, hid, lateral, tela_direta as td
rgb = tuple(int(x) for x in sys.argv[1].split(",")) if len(sys.argv) > 1 else (255, 0, 0)
m_, c = sf.modo(); print("modo:", m_)
d = hid.Hid(sf.receptor_cmd(c["receptor"]))
print("status:", sf.status(d))
print("antes:", bytes(sf.repassar(d, 136) or b"")[:8].hex(" "))
# gravar: F7 pronto -> F6 10 -> mensagem com checksum BIT8
for _ in range(10):
    if sf._q(d, 0xF7)[5] == 1: break
sf._q(d, 0xF6, 10, espera=0.02)
m = bytearray(64); m[0] = 8; m[1] = 1; m[2] = 0; m[3] = 4; m[4] = 7; m[5:8] = bytes(rgb); lateral.ck8(m)
d.set(m); time.sleep(0.6)
print("status depois:", sf.status(d))
print("depois:", bytes(sf.repassar(d, 136) or b"")[:8].hex(" "))
d.close()
