"""Vigia a conexão do teclado a cada 0,5 s e grava cada mudança (cabo, receptor, status F7, aparelhos HID novos). Uso: monitor_conexao.py segundos arquivo"""
import sys, os, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sem_fio, hid, hidlist
fim = time.time() + float(sys.argv[1]); out = open(sys.argv[2], "w", encoding="utf-8"); t0 = time.time()
base = set(hidlist.caminhos()); ant = None
def log(s): out.write("%7.2f  %s\n" % (time.time() - t0, s)); out.flush()
log("início: %d coleções HID" % len(base))
while time.time() < fim:
    atual = set(hidlist.caminhos())
    for p in sorted(atual - base): log("+ " + p)
    for p in sorted(base - atual): log("- " + p)
    base = atual
    c = sem_fio.caminhos(); est = ["cabo" if "cabo_cmd" in c else "", "receptor" if "receptor" in c else ""]
    if "receptor" in c:
        p = sem_fio.receptor_cmd(c["receptor"])
        if p:
            try:
                d = hid.Hid(p); s = sem_fio.status(d); d.close()
                est.append("F7[%s] online=%s bat=%d" % (s["bruto"], s["teclado_online"], s["bateria"]))
            except Exception as e: est.append("erro %s" % e)
    e = " | ".join(x for x in est if x) or "nada"
    if e != ant: log(e); ant = e
    time.sleep(0.5)
log("FIM"); out.close()
