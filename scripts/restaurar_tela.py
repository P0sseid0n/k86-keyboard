"""Limpa a tela (cmd 172) e reenvia um GIF pelo cabo no ritmo seguro. Uso: restaurar_tela.py <gif> [atraso_ms]"""
import sys, os, time; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kb, hid, tela_direta as td, gif_pausa
from tela import quadros_gif
if len(sys.argv) < 2:
    sys.exit("uso: restaurar_tela.py <gif> [atraso_ms]")
gif = sys.argv[1]
atraso = int(sys.argv[2]) if len(sys.argv) > 2 else 20
d = hid.Hid(kb.pick("PID_4015&MI_02"))
m = bytearray(64); m[0] = 172; td.ck(m); d.set(m); time.sleep(0.2); print("limpeza:", d.get()[:5].hex(" ")); d.close()
time.sleep(25)  # o aviso 05 2C chega ~15 s depois
fr = quadros_gif(gif); print(len(fr), "quadros")
t, ta = gif_pausa.enviar_gif(fr, atraso, 0.3, 0.00032); print("enviado em %.1f s (anúncio %.2f s)" % (t, ta))
