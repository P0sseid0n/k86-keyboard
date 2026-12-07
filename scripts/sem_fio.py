"""Sem fio: receptor 2.4G (3151:4011) e detecção do modo de conexão.
Receptor (sharkfin): F7 = situação, F6 = escolhe destino (10 = teclado), FC = libera a resposta do teclado. Tudo com checksum BIT7.
"""
import ctypes, time, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import hidlist, hid, tela_direta as td

def caminhos():
    out = {}
    for p in hidlist.caminhos():
        pl = p.lower()
        if "vid&023151_pid&4013" in pl:
            if "col06" in pl: out["bt_cmd"] = p
            continue
        if "vid_3151" not in pl: continue
        if "pid_4015&mi_02" in pl: out["cabo_cmd"] = p
        elif "pid_4015&mi_01&col05" in pl: out["cabo_avisos"] = p
        elif "pid_4011" in pl: out.setdefault("receptor", []).append(p)
        elif "pid_4015" in pl: out["cabo"] = True
        else: out.setdefault("outros", []).append(p)
    return out

def receptor_cmd(lista):
    """Escolhe, entre as coleções do receptor, a de comandos (Feature de 65 bytes, page FFFF usage 2)."""
    for p in lista:
        f = hidlist.k32.CreateFileW(p, 0, 3, None, 3, 0, None)
        pp = ctypes.c_void_p(); c = hidlist.CAPS(); ok = False
        if f and f != ctypes.c_void_p(-1).value and hidlist.hidl.HidD_GetPreparsedData(ctypes.c_void_p(f), ctypes.byref(pp)):
            hidlist.hidl.HidP_GetCaps(pp, ctypes.byref(c)); hidlist.hidl.HidD_FreePreparsedData(pp)
            ok = c.UsagePage == 0xFFFF and c.Feat == 65
        if f: hidlist.k32.CloseHandle(ctypes.c_void_p(f))
        if ok: return p
    return None

def ck_cmd(m):
    """Checksum do próprio comando: BIT8 para a luz principal (7) e a lateral (8); BIT7 para o resto."""
    if m[0] in (7, 8):
        m[8] = (255 - (sum(m[0:8]) & 255)) & 255
    else:
        td.ck(m)
    return m

def _q(d, *b, espera=0.1):
    m = bytearray(64); m[:len(b)] = bytes(b); td.ck(m); d.set(m); time.sleep(espera); return d.get()

def status(d):
    """F7: byte0 resposta pronta, 1 bateria %, 2 bateria mouse, 3 teclado online quando 0, 4 mouse online quando 0,
    5 aceita comando (1), 6 destino (1 teclado), 7/8 boot do RF."""
    r = _q(d, 0xF7)
    return {"bruto": r[:10].hex(" "), "resposta_pronta": r[0], "bateria": r[1], "teclado_online": r[3] == 0,
            "pronto": r[5] == 1, "destino": r[6]}

def repassar(d, *cmd, ler=True, tentativas=10, repeticoes=3):
    """Manda um comando ao teclado pelo receptor e devolve a resposta (ou None).
    Leituras: confere se o byte 0 da resposta é o próprio comando; senão repete (até `repeticoes`)."""
    for _ in range(repeticoes):
        r = _repassar1(d, *cmd, ler=ler, tentativas=tentativas)
        if not ler or (r is not None and r[0] == cmd[0]): return r
    return None

def _repassar1(d, *cmd, ler=True, tentativas=10):
    for _ in range(tentativas):
        if _q(d, 0xF7)[5] == 1: break
    else: return None
    _q(d, 0xF6, 10, espera=0.02)
    m = bytearray(64); m[:len(cmd)] = bytes(cmd); ck_cmd(m); d.set(m); time.sleep(0.1)
    if not ler: return True
    for _ in range(tentativas):
        if _q(d, 0xF7)[0] == 1: break
    else: return None
    m = bytearray(64); m[0] = 0xFC; td.ck(m); d.set(m); time.sleep(0.05)
    return d.get()

def modo():
    """Detecta o modo atual: 'cabo', '2.4G', 'bluetooth', 'receptor sem teclado' ou 'nenhum'.
    Bluetooth: comandos pela col06 (ver bt.py)."""
    c = caminhos()
    if "cabo_cmd" in c: return "cabo", c
    if "bt_cmd" in c: return "bluetooth", c
    if "receptor" in c:
        p = receptor_cmd(c["receptor"])
        if p:
            d = hid.Hid(p); s = status(d); d.close()
            return ("2.4G" if s["teclado_online"] else "receptor sem teclado"), c
    return "nenhum", c

if __name__ == "__main__":
    print(modo())


class Receptor:
    """Adaptador com a mesma interface de hid.Hid (set/get) que repassa tudo ao teclado pelo receptor 2.4G.
    A mensagem já vem com o checksum do próprio comando. Permite usar macro.py, teclas.py, fnlayer.py etc. sem mudança."""
    def __init__(self, caminho=None):
        if caminho is None:
            caminho = receptor_cmd(caminhos()["receptor"])
        self.d = hid.Hid(caminho)
    def set(self, m64, tentativas=20):
        for _ in range(tentativas):
            if _q(self.d, 0xF7, espera=0.02)[5] == 1: break
        else:
            raise TimeoutError("receptor 2.4G não ficou pronto (F7 byte 5 ≠ 1): teclado dormindo ou offline?")
        _q(self.d, 0xF6, 10, espera=0.02)
        self.d.set(bytes(m64)); time.sleep(0.02)
    def get(self, tentativas=20):
        for _ in range(tentativas):
            if _q(self.d, 0xF7, espera=0.02)[0] == 1: break
        else: return bytes(64)
        m = bytearray(64); m[0] = 0xFC; td.ck(m); self.d.set(m); time.sleep(0.03)
        return self.d.get()
    def close(self):
        self.d.close()


def conectar():
    """Devolve um objeto set/get para o teclado: cabo (hid.Hid), Bluetooth (bt.BT) ou receptor 2.4G (Receptor)."""
    m, c = modo()
    if m == "cabo": return hid.Hid(c["cabo_cmd"])
    if m == "bluetooth":
        import bt; return bt.BT(c["bt_cmd"])
    if m == "2.4G": return Receptor(receptor_cmd(c["receptor"]))
    raise RuntimeError("teclado não encontrado: " + m)
