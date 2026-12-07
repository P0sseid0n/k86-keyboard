"""Varredura de comandos de LEITURA desconhecidos (128–255) pelo cabo. Antes de cada um, lê o 128 (versão) para
marcar o buffer; se a resposta ainda for a versão, o comando não respondeu. Também escuta os avisos (col05).
Uso: varredura.py arquivo [lista de comandos separados por vírgula]"""
import sys, time, threading, ctypes, ctypes.wintypes as wt, hidlist, hid, tela_direta as td
k32 = hidlist.k32
CONHECIDOS = {128,131,132,133,134,135,136,137,138,139,140,143,144,145,146,151,165,172,173}
PERIGO = {0xAC, 0xA5} | set(range(0xF0, 0x100)) - {0xFD}
alvos = [int(x) for x in sys.argv[2].split(',')] if len(sys.argv) > 2 else [c for c in range(128, 256) if c not in CONHECIDOS | PERIGO]
c = hidlist.caminhos()
d = hid.Hid(next(x for x in c if 'pid_4015&mi_02' in x.lower()))
pa = next(x for x in c if 'pid_4015&mi_01&col05' in x.lower())
ha = k32.CreateFileW(pa, 0x80000000, 3, None, 3, 0, None); avisos = []
def esc():
    b = ctypes.create_string_buffer(5); n = wt.DWORD()
    while k32.ReadFile(ctypes.c_void_p(ha), b, 5, ctypes.byref(n), None): avisos.append((time.time(), b.raw[:n.value].hex(' ')))
threading.Thread(target=esc, daemon=True).start()
out = open(sys.argv[1], 'w', encoding='utf-8')
def q(cmd):
    m = bytearray(64); m[0] = cmd; td.ck(m); d.set(m); time.sleep(0.15); return d.get()
for cmd in alvos:
    q(128); avisos.clear()
    r = q(cmd); time.sleep(0.3)
    if r[:3] == bytes([0x80, 0x14, 0x01]): tipo = 'sem resposta'
    elif r[0] == cmd: tipo = 'RESPONDE'
    else: tipo = 'outra'
    linha = '%3d 0x%02X  %-12s %s  avisos=%s' % (cmd, cmd, tipo, r[:16].hex(' '), [a for _, a in avisos])
    out.write(linha + '\n'); out.flush(); print(linha, flush=True)
    if avisos: time.sleep(3)
out.write('FIM\n')
