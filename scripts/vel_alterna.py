import sys, time; sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb, hid, luz_teste as lt
a, b = int(sys.argv[1]), int(sys.argv[2])
time.sleep(25)
d = hid.Hid(kb.pick("PID_4015&MI_02"))
for i in range(int(sys.argv[4]) if len(sys.argv) > 4 else 4):
    for v in (a, b):
        print(time.strftime("%H:%M:%S"), "vel", v, lt.luz(d, 4, v, 4, 8, 255, 255, 255), flush=True); time.sleep(float(sys.argv[3]) if len(sys.argv) > 3 else 6.5)
d.close()
