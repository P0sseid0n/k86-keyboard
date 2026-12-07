"""Registra teclas (código virtual) por um tempo, via gancho de teclado de baixo nível."""
import ctypes, ctypes.wintypes as wt, time, sys
u32 = ctypes.WinDLL("user32", use_last_error=True); k32 = ctypes.WinDLL("kernel32")
k32.GetModuleHandleW.restype = wt.HMODULE; k32.GetModuleHandleW.argtypes = [wt.LPCWSTR]
class KB(ctypes.Structure):
    _fields_ = [("vk", wt.DWORD), ("scan", wt.DWORD), ("flags", wt.DWORD), ("time", wt.DWORD), ("extra", ctypes.c_void_p)]
PROC = ctypes.WINFUNCTYPE(ctypes.c_long, ctypes.c_int, wt.WPARAM, wt.LPARAM)
NOMES = {0x7C: "F13", 0x7D: "F14", 0x41: "A", 0x42: "B", 0x43: "C", 0xAE: "VOL-", 0xAF: "VOL+", 0xAD: "MUDO"}
out = open(sys.argv[2], "w", encoding="utf-8")
t0 = time.time()
def cb(n, w, l):
    if n == 0 and w in (0x100, 0x104):
        k = ctypes.cast(l, ctypes.POINTER(KB)).contents
        out.write("%.2f  vk=0x%02X  %s\n" % (time.time() - t0, k.vk, NOMES.get(k.vk, ""))); out.flush()
    return u32.CallNextHookEx(None, n, w, l)
f = PROC(cb)
u32.SetWindowsHookExW.argtypes = [ctypes.c_int, PROC, wt.HINSTANCE, wt.DWORD]
u32.SetWindowsHookExW.restype = wt.HHOOK
u32.CallNextHookEx.argtypes = [wt.HHOOK, ctypes.c_int, wt.WPARAM, wt.LPARAM]
h = u32.SetWindowsHookExW(13, f, k32.GetModuleHandleW(None), 0)
out.write("gancho=%s erro=%d\n" % (h, ctypes.get_last_error())); out.flush()
msg = wt.MSG(); fim = time.time() + float(sys.argv[1])
while time.time() < fim:
    while u32.PeekMessageW(ctypes.byref(msg), None, 0, 0, 1):
        u32.TranslateMessage(ctypes.byref(msg)); u32.DispatchMessageW(ctypes.byref(msg))
    time.sleep(0.01)
u32.UnhookWindowsHookEx(h); out.write("FIM\n"); out.close()
