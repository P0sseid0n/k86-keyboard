"""Lê a versão a cada N s durante T s (para ver se as consultas impedem o sono). Uso: sono_consulta.py intervalo duração"""
import sys, time, bt, tela_direta as td
iv, dur = float(sys.argv[1]), float(sys.argv[2]); d = bt.BT(); t0 = time.time(); ok = 0; falha = 0
while time.time() - t0 < dur:
    m = bytearray(64); m[0] = 128; td.ck(m); r = d.pedir(m, espera=1.5)
    if r: ok += 1
    else: falha += 1
    time.sleep(iv)
print('respostas', ok, 'sem resposta', falha)
