"""Lê a bateria (cmd 131) pelo Bluetooth a cada 0,5 s e grava cada mudança. Uso: bateria_monitor.py segundos arquivo"""
import sys, time, bt, tela_direta as td
d = bt.BT(); out = open(sys.argv[2], 'w', encoding='utf-8'); t0 = time.time(); ult = None
while time.time() - t0 < float(sys.argv[1]):
    m = bytearray(64); m[0] = 131; td.ck(m); r = d.pedir(m, espera=1)
    v = r[:3].hex(' ') if r else 'sem resposta'
    if v != ult:
        out.write('%.1f  %s  (%s%%)\n' % (time.time() - t0, v, r[1] if r else '-')); out.flush(); ult = v
    time.sleep(0.5)
out.write('FIM\n'); out.close()
