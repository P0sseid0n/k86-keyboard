"""Espera o teclado voltar pelo Bluetooth, mede o tempo, registra as respostas e restaura o sono 180/180/1620/1620."""
import time, struct, hidlist, tela_direta as td
t0 = time.time(); log = lambda s: print('%.1f  %s' % (time.time() - t0, s), flush=True)
while not any('pid&4013' in x.lower() and 'col06' in x.lower() for x in hidlist.caminhos()): time.sleep(0.2)
log('col06 apareceu')
import bt
d = bt.BT(); outros = []; d.cb = lambda r: r[:2] != b'\x06\x55' and outros.append(r[:4].hex(' '))
while True:
    m = bytearray(64); m[0] = 128; td.ck(m); r = d.pedir(m, espera=1)
    if r: break
    time.sleep(0.3)
log('respondeu; outras mensagens antes: %s' % outros[:6])
m = bytearray(64); m[0] = 18; td.ck(m); m[8:16] = struct.pack('<4H', 180, 180, 1620, 1620); d.set(m); time.sleep(1.5)
m = bytearray(64); m[0] = 146; td.ck(m); log('sono restaurado: ' + d.pedir(m, espera=1.5)[:9].hex(' '))
