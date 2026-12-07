"""Teste do sono pelo Bluetooth. Uso: sono_monitor.py segundos_de_sono duração arquivo
Espera o teclado acordar, grava o sono do BT, e registra quando ele para/volta a responder e tudo que chega na col06."""
import sys, time, struct, bt, tela_direta as td
sono, dur, arq = int(sys.argv[1]), float(sys.argv[2]), sys.argv[3]
out = open(arq, 'w', encoding='utf-8'); t0 = time.time()
def log(s): out.write('%.1f  %s\n' % (time.time() - t0, s)); out.flush(); print('%.1f  %s' % (time.time() - t0, s), flush=True)
d = bt.BT(); d.cb = lambda r: r[:2] != b'\x06\x55' and log('chegou ' + r[:8].hex(' '))
def pede(c):
    m = bytearray(64); m[0] = c; td.ck(m); return d.pedir(m, espera=1.5)
log('esperando o teclado acordar')
while pede(128) is None: time.sleep(1)
log('acordado')
m = bytearray(64); m[0] = 18; td.ck(m); m[8:16] = struct.pack('<4H', sono, 180, 1620, 1620); d.set(m); time.sleep(1.5)
log('sono gravado: ' + pede(146)[:9].hex(' '))
ult = True; t0b = time.time()
while time.time() - t0b < dur:
    ok = pede(128) is not None
    if ok != ult: log('responde' if ok else 'PAROU de responder'); ult = ok
    time.sleep(2)
log('FIM')
