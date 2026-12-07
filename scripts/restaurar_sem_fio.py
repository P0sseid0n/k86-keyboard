"""Restaura pelo receptor 2.4G: os 3 desenhos de cor por tecla, a luz principal e o debounce, a partir de um retrato.
Uso: restaurar_sem_fio.py nome  (lê ../backups/estado/estado_<nome>.json)"""
import sys, time, json, sem_fio as sf, estado, lateral, tela_direta as td
e = json.load(open('../backups/estado/estado_%s.json' % sys.argv[1])); d = sf.conectar()
def luz(b): m = bytearray(64); m[:8] = bytes(b); lateral.ck8(m); d.set(m); time.sleep(1.5)
for k in range(3):
    alvo = bytes.fromhex(e['desenho%d' % (k + 1)])[:384]
    luz([7, 13, 0, 4, k * 0x10, 0, 0xC8, 0xC8])
    dados = alvo + bytes(392 - 384)
    for pg in range(7):
        m = bytearray(64); m[0] = 12; m[2] = 0x80; m[3] = 0x01; m[4] = pg; td.ck(m); m[8:64] = dados[56 * pg:56 * pg + 56]; d.set(m)
    time.sleep(2)
    lido = b''.join(estado.q(d, 140, 0, p) for p in range(8))[:384]
    print('desenho', k + 1, 'igual ao retrato:', lido == alvo, flush=True)
luz([7] + list(bytes.fromhex(e['luz'])[1:8]))
deb = bytes.fromhex(e['debounce'])[2]
m = bytearray(64); m[0] = 17; m[2] = deb; td.ck(m); d.set(m); time.sleep(1.5)
print('luz', estado.q(d, 135)[:8].hex(' '), '| debounce', estado.q(d, 145)[:3].hex(' '))
