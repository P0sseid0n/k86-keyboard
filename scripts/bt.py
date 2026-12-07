"""Bluetooth do K86 (3151:4013): canal do fabricante col06 (page FF55, relatório 6, 66 bytes).
Pacote = [06, 55] + mensagem de 64 bytes igual à do cabo (com o checksum do próprio comando).
A resposta chega como relatório de entrada [06, 55] + resposta (~20-50 ms). Avisos do teclado também chegam por aqui."""
import ctypes, ctypes.wintypes as wt, threading, time, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import hidlist
k32 = hidlist.k32; hidl = hidlist.hidl

def caminho():
    return next((x for x in hidlist.caminhos() if 'pid&4013' in x.lower() and 'col06' in x.lower()), None)

class BT:
    def __init__(self, p=None):
        p = p or caminho()
        self.hr = k32.CreateFileW(p, 0x80000000, 3, None, 3, 0, None)
        self.hw = k32.CreateFileW(p, 0x40000000, 3, None, 3, 0, None)
        self.rx = []; self.cb = None
        threading.Thread(target=self._ler, daemon=True).start()
    def _ler(self):
        b = ctypes.create_string_buffer(66); n = wt.DWORD()
        while k32.ReadFile(ctypes.c_void_p(self.hr), b, 66, ctypes.byref(n), None):
            r = b.raw[:n.value]
            if r[:2] == b'\x06\x55': self.rx.append(r[2:])
            if self.cb: self.cb(r)
    def set(self, m64):
        """Envia. Limpa as respostas pendentes (como o Feature do cabo, só vale a resposta mais nova)."""
        self.rx.clear()
        b = ctypes.create_string_buffer((b'\x06\x55' + bytes(m64)).ljust(66, b'\0'), 66)
        return hidl.HidD_SetOutputReport(ctypes.c_void_p(self.hw), b, 66)
    def pedir(self, m64, espera=0.5):
        """Manda uma leitura e devolve a resposta cujo byte 0 é o próprio comando."""
        self.set(m64); t = time.time()
        while time.time() - t < espera:
            for r in list(self.rx):
                if r[0] == m64[0]: return r
            time.sleep(0.005)
        return None
    def get(self, espera=0.5):
        """Compatível com hid.Hid.get(): devolve a próxima resposta (64 bytes) ou 64 zeros."""
        t = time.time()
        while time.time() - t < espera:
            if self.rx: return bytes(self.rx.pop(0)[:64]).ljust(64, b'\0')
            time.sleep(0.003)
        return bytes(64)
    def close(self):
        k32.CloseHandle(ctypes.c_void_p(self.hr)); k32.CloseHandle(ctypes.c_void_p(self.hw))

if __name__ == "__main__":
    import tela_direta as td
    d = BT()
    for c in (128, 135, 136, 134):
        m = bytearray(64); m[0] = c; td.ck(m); r = d.pedir(m); print(c, r[:9].hex(' ') if r else None)
