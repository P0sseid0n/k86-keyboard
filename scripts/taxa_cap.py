"""Grava o instante (perf_counter, µs) de cada tecla apertada/solta, via gancho de baixo nível. Uso: taxa_cap.py segundos arquivo"""
import ctypes, ctypes.wintypes as wt, time, sys
u32 = ctypes.WinDLL("user32", use_last_error=True); k32 = ctypes.WinDLL("kernel32")
k32.GetModuleHandleW.restype = wt.HMODULE; k32.GetModuleHandleW.argtypes = [wt.LPCWSTR]
PROC = ctypes.WINFUNCTYPE(ctypes.c_long, ctypes.c_int, wt.WPARAM, wt.LPARAM)
class KB(ctypes.Structure): _fields_ = [("vk", wt.DWORD), ("scan", wt.DWORD), ("flags", wt.DWORD), ("time", wt.DWORD), ("extra", ctypes.c_void_p)]
ts = []
def cb(n, w, l):
    if n == 0:
        k = ctypes.cast(l, ctypes.POINTER(KB)).contents
        if not (k.flags & 0x10): ts.append((time.perf_counter(), k.vk, w))   # ignora injetadas
    return u32.CallNextHookEx(None, n, w, l)
f = PROC(cb)
u32.SetWindowsHookExW.argtypes = [ctypes.c_int, PROC, wt.HINSTANCE, wt.DWORD]; u32.SetWindowsHookExW.restype = wt.HHOOK
u32.CallNextHookEx.argtypes = [wt.HHOOK, ctypes.c_int, wt.WPARAM, wt.LPARAM]
h = u32.SetWindowsHookExW(13, f, k32.GetModuleHandleW(None), 0)
k32.timeBeginPeriod = ctypes.WinDLL("winmm").timeBeginPeriod; k32.timeBeginPeriod(1)
msg = wt.MSG(); fim = time.time() + float(sys.argv[1])
while time.time() < fim:
    while u32.PeekMessageW(ctypes.byref(msg), None, 0, 0, 1):
        u32.TranslateMessage(ctypes.byref(msg)); u32.DispatchMessageW(ctypes.byref(msg))
    u32.MsgWaitForMultipleObjects(0, None, False, 5, 0x04FF)
u32.UnhookWindowsHookEx(h)
open(sys.argv[2], "w").write("\n".join("%.6f %d %d" % t for t in ts))
