import sys, time; sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb, hid, luz_teste as lt
vals = [int(x) for x in sys.argv[1].split(",")]; fase = float(sys.argv[2]) if len(sys.argv) > 2 else 8
time.sleep(20)
d = hid.Hid(kb.pick("PID_4015&MI_02"))
for v in vals:
    print(time.strftime("%H:%M:%S"), "vel", v, lt.luz(d, 4, v, 4, 8, 255, 255, 255), flush=True); time.sleep(fase)
d.close()
