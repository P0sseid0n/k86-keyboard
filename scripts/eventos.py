"""Escuta os avisos do teclado (mi_01 col05, page FFFF) e grava com horário. Uso: eventos.py segundos arquivo"""
import ctypes, ctypes.wintypes as wt, sys, time, threading
import hidlist
k32 = ctypes.WinDLL("kernel32", use_last_error=True); k32.CreateFileW.restype = ctypes.c_void_p
_c = [x for x in hidlist.caminhos() if "vid_3151" in x.lower() and "mi_01&col05" in x.lower()]
p = next((x for x in _c if "pid_4015" in x.lower()), None) or next(x for x in _c if "pid_4011" in x.lower())  # cabo; senão, receptor 2.4G
print("ouvindo:", p, flush=True)
h = k32.CreateFileW(p, 0x80000000, 3, None, 3, 0, None)
out = open(sys.argv[2], "w", encoding="utf-8"); t0 = time.time()
out.write("aberto=%s erro=%d\n" % (h, ctypes.get_last_error())); out.flush()
def ler():
    b = ctypes.create_string_buffer(4); n = wt.DWORD()
    while True:
        if not k32.ReadFile(ctypes.c_void_p(h), b, 4, ctypes.byref(n), None):
            out.write("erro leitura %d\n" % ctypes.get_last_error()); out.flush(); return
        out.write("%.2f  %s\n" % (time.time() - t0, b.raw[:n.value].hex(" "))); out.flush()
threading.Thread(target=ler, daemon=True).start()
time.sleep(float(sys.argv[1])); out.write("FIM\n"); out.close()
