import sys; sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb, hid, macro, teclas
d = hid.Hid(kb.pick("PID_4015&MI_02"))
for i in range(3):
    r = macro.ler(d, i); print(i, r[:24].hex(" "), macro.decodificar(r))
mp = teclas.ler_mapa(d, 0)
print("teclas com macro:", [(k, mp[4*k:4*k+4].hex()) for k in range(128) if mp[4*k] == 9])
