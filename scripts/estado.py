"""Salva todo o estado legível do K86 em estado_<nome>.json (luz, lateral, opções, perfil, taxa, debounce, sono, auto-OS, mapa, Fn, macros)."""
import sys, time, json; sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import os, kb, hid, teclas, fnlayer, macro, tela_direta as td
RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "backups")
def q(d, *b):
    m = bytearray(64); m[:len(b)] = bytes(b); td.ck(m); d.set(m); time.sleep(0.1); return d.get()
def ler_tudo(d):
    e = {}
    for nome, c in [("luz",135),("lateral",136),("opcoes",134),("perfil",133),("taxa",132),("debounce",145),("sono",146),("autoos",151),("versao",128),("tela",173)]:
        e[nome] = q(d, c)[:20].hex()
    e["mapa0"] = teclas.ler_mapa(d, 0).hex(); e["fn0"] = fnlayer.ler(d, 0).hex()
    e["macros"] = {i: macro.ler(d, i)[:16].hex() for i in range(50)}
    e["desenho_atual_140"] = b"".join(q(d, 140, 0, p) for p in range(8)).hex()
    return e
if __name__ == "__main__":
    d = hid.Hid(kb.pick("PID_4015&MI_02")); e = ler_tudo(d)
    json.dump(e, open(os.path.join(RAIZ, "estado", "estado_%s.json" % sys.argv[1]), "w"), indent=1)
    for k, v in e.items():
        if k not in ("mapa0", "fn0", "macros", "desenho_atual_140"): print(k, v[:24])
    print("mapa==fábrica", bytes.fromhex(e["mapa0"]) == open(os.path.join(RAIZ, "teclas", "matriz_137.bin"),"rb").read(), " fn==backup", bytes.fromhex(e["fn0"]) == open(os.path.join(RAIZ, "teclas", "fn_144_idx0.bin"),"rb").read())
    print("macros não vazias:", [i for i, v in e["macros"].items() if v.strip("0")])
