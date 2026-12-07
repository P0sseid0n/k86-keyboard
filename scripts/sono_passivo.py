"""Grava o sono do BT e depois NÃO manda nada: só escuta a col06. No fim, testa se responde. Uso: sono_passivo.py segundos_de_sono escuta arquivo"""
import sys, time, struct, bt, tela_direta as td
sono, dur, arq = int(sys.argv[1]), float(sys.argv[2]), sys.argv[3]
out = open(arq, 'w', encoding='utf-8'); t0 = time.time()
def log(s): out.write('%.1f  %s\n' % (time.time() - t0, s)); out.flush(); print('%.1f  %s' % (time.time() - t0, s), flush=True)
d = bt.BT(); d.cb = lambda r: r[:2] != b'\x06\x55' and log('chegou ' + r[:8].hex(' '))
def pede(c):
    m = bytearray(64); m[0] = c; td.ck(m); return d.pedir(m, espera=1.5)
while pede(128) is None: time.sleep(1)
m = bytearray(64); m[0] = 18; td.ck(m); m[8:16] = struct.pack('<4H', sono, 180, 1620, 1620); d.set(m); time.sleep(1.5)
log('sono gravado: ' + pede(146)[:9].hex(' ') + ' -- agora só escutando')
time.sleep(dur)
r = pede(128); log('teste final: ' + (r[:3].hex(' ') if r else 'sem resposta'))
