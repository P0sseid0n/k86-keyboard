"""Macros do K86: grava (cmd 22), lê (cmd 139; o 150 do app não responde no K86) e codifica/decodifica eventos como o app oficial."""
import sys, time, struct
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
import tela_direta as td

def codificar(eventos, repeticoes=1):
    """eventos: lista de (hid, 'down'/'up', atraso_ms). Atraso 1..127 vai no próprio byte; senão u16 LE à parte."""
    b = bytearray(struct.pack("<H", repeticoes))
    for hid, acao, atraso in eventos:
        b.append(hid)
        down = 0x80 if acao == "down" else 0
        if 1 <= atraso <= 127:
            b.append(down | atraso)
        else:
            b.append(down); b += struct.pack("<H", atraso)
    return bytes(b)

def decodificar(buf):
    rep = struct.unpack_from("<H", buf, 0)[0]; a = 2; ev = []
    while a + 4 <= len(buf):
        n = buf[a:a + 4]
        if n == b"\0\0\0\0": break
        if n[1] & 127: ev.append((n[0], "down" if n[1] & 128 else "up", n[1] & 127)); a += 2
        else: ev.append((n[0], "down" if n[1] & 128 else "up", n[2] | n[3] << 8)); a += 4
    return rep, ev

def gravar(d, idx, dados):
    paginas = max(1, -(-len(dados.rstrip(b"\0")) // 56))
    for p in range(paginas):
        pedaco = dados[56 * p:56 * p + 56].ljust(56, b"\0")
        m = bytearray(64); m[0] = 22; m[1] = idx; m[2] = p; m[3] = len(dados.rstrip(b"\0")) & 255
        m[4] = 1 if p == paginas - 1 else 0
        td.ck(m); m[8:] = pedaco; d.set(m); time.sleep(0.05)
    time.sleep(0.5)

def ler(d, idx):
    out = b""
    for p in range(4):
        m = bytearray(64); m[0] = 139; m[1] = idx; m[2] = p; td.ck(m); d.set(m); time.sleep(0.08)
        out += d.get()
    return out
