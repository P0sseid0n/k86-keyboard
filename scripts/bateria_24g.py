"""Lê a bateria pelo receptor 2.4G (cmd 131 e F7) a cada N s. Uso: bateria_24g.py intervalo duração arquivo"""
import sys, time, sem_fio as sf, tela_direta as td
iv, dur, arq = float(sys.argv[1]), float(sys.argv[2]), sys.argv[3]
d = sf.Receptor(); out = open(arq, 'w', encoding='utf-8'); t0 = time.time()
while time.time() - t0 < dur:
    m = bytearray(64); m[0] = 131; td.ck(m); d.set(m); r = d.get()
    m = bytearray(64); m[0] = 143; td.ck(m); d.set(m); i = d.get()
    s = sf.status(d.d)
    out.write('%6.1f  131=%s  143=%s  F7=%s\n' % (time.time() - t0, r[:3].hex(' '), i[:7].hex(' '), s['bruto'])); out.flush()
    time.sleep(iv)
out.write('FIM\n'); out.close()
