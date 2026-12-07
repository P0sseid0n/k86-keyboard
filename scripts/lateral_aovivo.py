"""Teste da luz lateral nos modos ao vivo: lateral_aovivo.py 21 (cor da tela) | 20 / 22 (música, estilo 0)."""
import sys, time, math; sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb, hid, tela_direta as td
def lat(d, modo, vel, br, opc, r, g, b):
    m = bytearray(64); m[:8] = bytes([8, modo, vel, br, opc, r, g, b]); m[8] = (255 - (sum(m[:8]) & 255)) & 255; d.set(m); time.sleep(1.5)
    q = bytearray(64); q[0] = 136; td.ck(q); d.set(q); time.sleep(0.1); return d.get()[:8].hex(" ")
modo = int(sys.argv[1]); d = hid.Hid(kb.pick("PID_4015&MI_02"))
if modo == 21:
    print("lateral:", lat(d, 21, 0, 4, 0, 0, 0, 0), flush=True)
    for cor in [(255,0,0),(0,255,0),(0,0,255),(255,255,0)]:
        print(time.strftime("%H:%M:%S"), cor, flush=True)
        for _ in range(125):
            m = bytearray(64); m[:5] = bytes([14, *cor, 255]); td.ck(m); d.set(m); time.sleep(0.04)
else:
    print("lateral:", lat(d, modo, 0, 4, 0x04, 255, 0, 0), flush=True)
    t0 = time.time()
    while time.time() - t0 < 20:
        t = time.time() - t0
        barras = [int(3 + 3 * math.sin(t * 4 + i / 3)) for i in range(32)]
        m = bytearray(64); m[0] = 13; m[7] = 0xF2; m[8:40] = bytes(barras); d.set(m); time.sleep(0.04)
print("lateral volta:", lat(d, 1, 0, 4, 7, 255, 255, 255)); d.close()
