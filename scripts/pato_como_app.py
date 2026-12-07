"""Reenvia o pato pelo iot_driver (gRPC), com a conexão HTTP reaproveitada e ~10 ms entre pacotes.
A primeira tentativa (uma conexão por pacote, 1 ms) falhou por esgotar as portas do Windows."""
import sys, time
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import kb
envio_original = kb.send
import tela
# conexão reaproveitada (como o Electron do app), mas no ritmo lento do app: ~10 ms por pacote

p = kb.pick("PID_4015&MI_02")
fr = tela.quadros_gif(__import__("os").path.join(__import__("os").path.dirname(__import__("os").path.abspath(__file__)), "..", "backups", "screen", "pato_baila.gif"))
rect = tela.bbox(fr)
dados = [tela.rgb565_colunas(f, rect) for f in fr]
t0 = time.perf_counter()
if not tela.anunciar(p, len(fr), 20, len(dados[0]), rect):
    print("anúncio não confirmado", flush=True); sys.exit(1)
print("anúncio ok, enviando...", flush=True)
time.sleep(0.1)
for i, d in enumerate(dados):
    tela.enviar_quadro(p, d, i, len(fr), 20, 0.010)
    if i % 10 == 0:
        print("quadro %d/%d  %.0f s" % (i + 1, len(fr), time.perf_counter() - t0), flush=True)
print("FIM: %.1f s" % (time.perf_counter() - t0), flush=True)
