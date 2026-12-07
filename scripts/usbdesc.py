"""Lê o descritor de configuração do teclado pelo hub (IOCTL_USB_GET_DESCRIPTOR_FROM_NODE_CONNECTION) e mostra os endpoints."""
import ctypes, ctypes.wintypes as wt, struct, sys
sa = ctypes.WinDLL("setupapi"); k32 = ctypes.WinDLL("kernel32", use_last_error=True)
k32.CreateFileW.restype = ctypes.c_void_p
class GUID(ctypes.Structure): _fields_=[("a",wt.DWORD),("b",wt.WORD),("c",wt.WORD),("d",ctypes.c_ubyte*8)]
class IFD(ctypes.Structure): _fields_=[("cb",wt.DWORD),("g",GUID),("f",wt.DWORD),("r",ctypes.c_void_p)]
HUB = GUID(0xf18a0e88, 0xc30c, 0x11d0, (ctypes.c_ubyte*8)(0x88,0x15,0x00,0xa0,0xc9,0x06,0xbe,0xd8))
sa.SetupDiGetClassDevsW.restype = ctypes.c_void_p
def hub_path(inst):
    h = sa.SetupDiGetClassDevsW(ctypes.byref(HUB), inst, None, 0x12)
    d = IFD(); d.cb = ctypes.sizeof(IFD)
    if not sa.SetupDiEnumDeviceInterfaces(ctypes.c_void_p(h), None, ctypes.byref(HUB), 0, ctypes.byref(d)): return None
    n = wt.DWORD(); sa.SetupDiGetDeviceInterfaceDetailW(ctypes.c_void_p(h), ctypes.byref(d), None, 0, ctypes.byref(n), None)
    buf = ctypes.create_string_buffer(n.value); ctypes.cast(buf, ctypes.POINTER(wt.DWORD))[0] = 8
    sa.SetupDiGetDeviceInterfaceDetailW(ctypes.c_void_p(h), ctypes.byref(d), buf, n, None, None)
    return ctypes.wstring_at(ctypes.addressof(buf) + 4)
def descritor(hub, porta, tipo, idx=0, tam=1024):
    f = k32.CreateFileW(hub, 0x40000000, 2, None, 3, 0, None)
    req = struct.pack("<IBBHHH", porta, 0x80, 6, (tipo << 8) | idx, 0, tam) + bytes(tam)
    buf = ctypes.create_string_buffer(req, len(req)); n = wt.DWORD()
    ok = k32.DeviceIoControl(ctypes.c_void_p(f), 0x220410, buf, len(req), buf, len(req), ctypes.byref(n), None)
    k32.CloseHandle(ctypes.c_void_p(f))
    if not ok: raise OSError(ctypes.get_last_error())
    return buf.raw[12:n.value]
hub = hub_path(sys.argv[1]); porta = int(sys.argv[2]); print("hub:", hub, "porta", porta)
dv = descritor(hub, porta, 1); print("device: bcdUSB=%04x vid=%04x pid=%04x bcdDevice=%04x" % (struct.unpack_from("<H", dv, 2)[0], *struct.unpack_from("<HHH", dv, 8)))
c = descritor(hub, porta, 2); tot = struct.unpack_from("<H", c, 2)[0]; c = c[:tot]
i = 0
while i < len(c):
    L, T = c[i], c[i + 1]
    if T == 4: print("interface %d alt %d: %d endpoints, classe %02x sub %02x prot %02x" % (c[i+2], c[i+3], c[i+4], c[i+5], c[i+6], c[i+7]))
    elif T == 5:
        ep, at, mps, iv = c[i+2], c[i+3], struct.unpack_from("<H", c, i+4)[0], c[i+6]
        print("   endpoint 0x%02x %s %s maxpacket=%d bInterval=%d" % (ep, "IN" if ep & 0x80 else "OUT", ["ctrl","iso","bulk","interrupt"][at & 3], mps, iv))
    elif T == 0x21: print("   HID: relatório de %d bytes" % struct.unpack_from("<H", c, i + 7)[0])
    i += L
open("usb_config.bin", "wb").write(c)
