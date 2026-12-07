"""Escuta tudo que chega na col06 do Bluetooth. Uso: bt_avisos.py segundos arquivo"""
import sys, time, bt
out = open(sys.argv[2], 'w', encoding='utf-8'); t0 = time.time()
d = bt.BT(); d.cb = lambda r: (out.write('%.2f  %s\n' % (time.time() - t0, r[:12].hex(' '))), out.flush())
print('ouvindo', flush=True); time.sleep(float(sys.argv[1])); out.write('FIM\n'); out.close()
