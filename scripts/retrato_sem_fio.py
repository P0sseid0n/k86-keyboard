"""Retrato completo pelo receptor 2.4G (ou outro adaptador): estado.ler_tudo + os 3 desenhos de cor por tecla.
ATENÇÃO: para ler os desenhos, exibe cada um por ~1,5 s (o teclado pisca e mostra as cores dos desenhos) e depois volta a luz original.
Uso: retrato_sem_fio.py nome  -> ../backups/estado/estado_<nome>.json"""
import sys, time, json, sem_fio as sf, estado, lateral, tela_direta as td
d = sf.conectar(); e = estado.ler_tudo(d)
luz = bytes.fromhex(e['luz'])[:8]
for k in range(3):
    m = bytearray(64); m[:8] = bytes([7, 13, 0, 4, k * 0x10, 0, 0xC8, 0xC8]); lateral.ck8(m); d.set(m); time.sleep(1.5)
    e['desenho%d' % (k + 1)] = b''.join(estado.q(d, 140, 0, p) for p in range(8)).hex()
m = bytearray(64); m[:8] = bytes([7]) + luz[1:8]; lateral.ck8(m); d.set(m); time.sleep(1.5)
e['luz_restaurada'] = estado.q(d, 135)[:8].hex()
json.dump(e, open('../backups/estado/estado_%s.json' % sys.argv[1], 'w'), indent=1)
print({k: (v[:24] if isinstance(v, str) else '...') for k, v in e.items() if k not in ('mapa0', 'fn0', 'macros')})
