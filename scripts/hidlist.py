"""Lista as coleções HID do teclado com usage page e tamanhos de relatório."""
import ctypes, ctypes.wintypes as wt, sys
sa = ctypes.WinDLL("setupapi"); hidl = ctypes.WinDLL("hid"); k32 = ctypes.WinDLL("kernel32", use_last_error=True)
class GUID(ctypes.Structure): _fields_=[("a",wt.DWORD),("b",wt.WORD),("c",wt.WORD),("d",ctypes.c_ubyte*8)]
class IFD(ctypes.Structure): _fields_=[("cb",wt.DWORD),("g",GUID),("f",wt.DWORD),("r",ctypes.c_void_p)]
class CAPS(ctypes.Structure): _fields_=[("Usage",wt.USHORT),("UsagePage",wt.USHORT),("In",wt.USHORT),("Out",wt.USHORT),("Feat",wt.USHORT),("res",wt.USHORT*17),("x",wt.USHORT*10)]
g=GUID(); hidl.HidD_GetHidGuid(ctypes.byref(g))
sa.SetupDiGetClassDevsW.restype=ctypes.c_void_p
k32.CreateFileW.restype=ctypes.c_void_p
def caminhos():
    """Lista atual (refeita a cada chamada) dos caminhos HID presentes."""
    h=sa.SetupDiGetClassDevsW(ctypes.byref(g),None,None,0x12)
    i=0
    while True:
        d=IFD(); d.cb=ctypes.sizeof(IFD)
        if not sa.SetupDiEnumDeviceInterfaces(ctypes.c_void_p(h),None,ctypes.byref(g),i,ctypes.byref(d)): break
        n=wt.DWORD(); sa.SetupDiGetDeviceInterfaceDetailW(ctypes.c_void_p(h),ctypes.byref(d),None,0,ctypes.byref(n),None)
        buf=ctypes.create_string_buffer(n.value); ctypes.cast(buf,ctypes.POINTER(wt.DWORD))[0]=8 if ctypes.sizeof(ctypes.c_void_p)==8 else 6
        sa.SetupDiGetDeviceInterfaceDetailW(ctypes.c_void_p(h),ctypes.byref(d),buf,n,None,None)
        yield ctypes.wstring_at(ctypes.addressof(buf)+4); i+=1
    sa.SetupDiDestroyDeviceInfoList(ctypes.c_void_p(h))
if __name__=="__main__":
    for p in caminhos():
        if "vid_3151" not in p.lower(): continue
        f=k32.CreateFileW(p,0,3,None,3,0,None)
        pp=ctypes.c_void_p(); c=CAPS()
        if f and f!=ctypes.c_void_p(-1).value and hidl.HidD_GetPreparsedData(ctypes.c_void_p(f),ctypes.byref(pp)):
            hidl.HidP_GetCaps(pp,ctypes.byref(c)); hidl.HidD_FreePreparsedData(pp)
            print("page=%04X usage=%04X in=%d out=%d feat=%d  %s"%(c.UsagePage,c.Usage,c.In,c.Out,c.Feat,p))
        else: print("sem acesso", p)
        if f: k32.CloseHandle(ctypes.c_void_p(f))
