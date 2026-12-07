"""Acesso direto ao HID do K86 (Feature reports de 65 bytes: ID 0 + 64), sem o iot_driver."""
import ctypes, ctypes.wintypes as wt

k32 = ctypes.WinDLL("kernel32", use_last_error=True)
hidl = ctypes.WinDLL("hid", use_last_error=True)

k32.CreateFileW.restype = wt.HANDLE
k32.CreateFileW.argtypes = [wt.LPCWSTR, wt.DWORD, wt.DWORD, ctypes.c_void_p, wt.DWORD, wt.DWORD, wt.HANDLE]
hidl.HidD_SetFeature.argtypes = [wt.HANDLE, ctypes.c_void_p, wt.ULONG]
hidl.HidD_GetFeature.argtypes = [wt.HANDLE, ctypes.c_void_p, wt.ULONG]
k32.CloseHandle.argtypes = [wt.HANDLE]

GENERIC_RW = 0x80000000 | 0x40000000
SHARE_RW = 0x1 | 0x2
OPEN_EXISTING = 3
INVALID = wt.HANDLE(-1).value


class Hid:
    def __init__(self, path):
        h = k32.CreateFileW(path, GENERIC_RW, SHARE_RW, None, OPEN_EXISTING, 0, None)
        if h in (None, INVALID):
            raise OSError(ctypes.get_last_error(), "não abriu " + path)
        self.h = h
        self.buf = (ctypes.c_ubyte * 65)()

    def set(self, msg64):
        b = self.buf
        b[0] = 0
        for i in range(64):
            b[i + 1] = msg64[i] if i < len(msg64) else 0
        if not hidl.HidD_SetFeature(self.h, b, 65):
            raise OSError(ctypes.get_last_error(), "SetFeature falhou")

    def get(self):
        b = (ctypes.c_ubyte * 65)()
        if not hidl.HidD_GetFeature(self.h, b, 65):
            raise OSError(ctypes.get_last_error(), "GetFeature falhou")
        return bytes(b[1:])

    def close(self):
        k32.CloseHandle(self.h)


def ck7_soma(m):
    m = bytearray(m); m[7] = (255 - (sum(m[0:7]) & 255)) & 255; return m


def ck7_b0(m):
    m = bytearray(m); m[7] = (255 - m[0]) & 255; return m


def ck8_soma(m):
    m = bytearray(m); m[8] = (255 - (sum(m[0:8]) & 255)) & 255; return m
