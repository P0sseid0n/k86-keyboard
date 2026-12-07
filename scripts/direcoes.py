import sys, time; sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb, hid, luz_teste as lt
time.sleep(20)
d = hid.Hid(kb.pick("PID_4015&MI_02"))
for dr in range(4):
    print(time.strftime("%H:%M:%S"), "direcao", dr, lt.luz(d, 4, 3, 4, dr << 4 | 8, 255, 0, 0), flush=True); time.sleep(10)
d.close()
