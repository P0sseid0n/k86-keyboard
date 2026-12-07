"""Teste do canal Bluetooth (col06, page FF55, relatório 6, 66 bytes). Leitura e escrita em handles separados."""
import ctypes, ctypes.wintypes as wt, threading, time, sys, hidlist, tela_direta as td
k32=hidlist.k32; hidl=hidlist.hidl
p=[x for x in hidlist.caminhos() if 'pid&4013' in x.lower() and 'col06' in x.lower()][0]
hr=k32.CreateFileW(p,0x80000000,3,None,3,0,None); hw=k32.CreateFileW(p,0x40000000,3,None,3,0,None); print('handles',hr,hw, flush=True)
rx=[]
def ler():
    b=ctypes.create_string_buffer(66); n=wt.DWORD()
    while True:
        if not k32.ReadFile(ctypes.c_void_p(hr),b,66,ctypes.byref(n),None): rx.append((0,'erro %d'%ctypes.get_last_error())); return
        rx.append((time.time(), b.raw[:n.value].hex(' ')))
threading.Thread(target=ler,daemon=True).start()
def env(pacote, nome):
    b=ctypes.create_string_buffer(bytes(pacote).ljust(66,b'\0'),66)
    ok=hidl.HidD_SetOutputReport(ctypes.c_void_p(hw),b,66)
    print(nome,'SetOutputReport ok=%s err=%d'%(ok, ctypes.get_last_error()), flush=True)
    time.sleep(0.8)
    while rx: print('   <-', rx.pop(0)[1][:80], flush=True)
m=bytearray(64); m[0]=128; td.ck(m)
env(bytes([6])+bytes(m), 'A [6]+cmd128')
env(bytes([6,0])+bytes(m), 'B [6,0]+cmd128')
m=bytearray(64); m[0]=135; td.ck(m)
env(bytes([6])+bytes(m), 'A [6]+cmd135')
