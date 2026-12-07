import sys, time; sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb, hid, luz_teste as lt
time.sleep(20)
d = hid.Hid(kb.pick("PID_4015&MI_02"))
for o in range(0, 9):
    print(time.strftime("%H:%M:%S"), "opcao", o, lt.luz(d, 1, 3, 4, o, 255, 0, 0), flush=True); time.sleep(6.5)
d.close()
