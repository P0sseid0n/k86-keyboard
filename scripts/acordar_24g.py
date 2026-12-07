"""Espera o teclado voltar a ficar online no receptor 2.4G, mede o tempo e restaura o sono 180/180/1620/1620."""
import time, struct, sem_fio as sf, tela_direta as td
t0 = time.time(); d = sf.Receptor()
while not sf.status(d.d)['teclado_online']: time.sleep(0.3)
print('%.1f  online' % (time.time() - t0), flush=True)
m = bytearray(64); m[0] = 18; td.ck(m); m[8:16] = struct.pack('<4H', 180, 180, 1620, 1620); d.set(m); time.sleep(2)
m = bytearray(64); m[0] = 146; td.ck(m); d.set(m); print('%.1f  sono restaurado: %s' % (time.time() - t0, d.get()[:9].hex(' ')))
