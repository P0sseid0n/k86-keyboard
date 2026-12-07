"""Usa o iot_driver como oráculo no Bluetooth: escuta a col06 enquanto o iot_driver manda uma leitura (cmd 128)."""
import ctypes, ctypes.wintypes as wt, threading, time, sys, subprocess, os
import hidlist, kb
k32 = hidlist.k32
p = [x for x in hidlist.caminhos() if 'pid&4013' in x.lower() and 'col06' in x.lower()][0]
hr = k32.CreateFileW(p, 0x80000000, 3, None, 3, 0, None); print('col06', p, hr, flush=True)
rx = []
def ler():
    b = ctypes.create_string_buffer(66); n = wt.DWORD()
    while k32.ReadFile(ctypes.c_void_p(hr), b, 66, ctypes.byref(n), None):
        rx.append((time.time(), b.raw[:n.value].hex(' ')))
threading.Thread(target=ler, daemon=True).start()
subprocess.Popen([os.path.expandvars(r'%APPDATA%\Attack Shark Driver v4\iot_driver_v215.exe')], creationflags=0x08000000)
time.sleep(4)
for f, part in kb.call("watchDevList", stream=True):
    if f & 0x80: continue
    print('dev:', kb.parse(part), flush=True)
caminhos = kb.paths(); print('caminhos:', caminhos, flush=True)
alvo = next((c for c in caminhos if '4013' in c.lower()), None)
print('alvo:', alvo, flush=True)
if alvo:
    for cmd in (128, 135):
        m = [0]*64; m[0] = cmd
        t = time.time(); print('send', cmd, kb.send(alvo, m, checksum=0), flush=True)
        for f, part in kb.read(alvo):
            print('  readMsg', f, [(n, v.hex(' ')[:100] if isinstance(v, bytes) else v) for n, v in kb.parse(part)] if not f & 0x80 else part, flush=True)
        time.sleep(1)
        for tt, h in rx: print('  col06 +%.3f' % (tt - t), h[:120])
        rx.clear()
subprocess.run('taskkill /F /IM iot_driver_v215.exe', shell=True)
