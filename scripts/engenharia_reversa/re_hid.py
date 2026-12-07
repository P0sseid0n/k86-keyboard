"""Análise estática leve do iot_driver (PE x86): quem chama as funções HID."""
import os, sys, re, struct, pefile
from capstone import Cs, CS_ARCH_X86, CS_MODE_32
sys.stdout.reconfigure(encoding="utf-8")

PATH = os.path.expandvars(r"%APPDATA%/Attack Shark Driver/iot_driver_v162.exe")
pe = pefile.PE(PATH)
base = pe.OPTIONAL_HEADER.ImageBase
img = pe.get_memory_mapped_image()
text = next(s for s in pe.sections if s.Name.startswith(b".text"))
tva, tsz = base + text.VirtualAddress, text.Misc_VirtualSize
code = img[text.VirtualAddress:text.VirtualAddress + tsz]
md = Cs(CS_ARCH_X86, CS_MODE_32)
md.skipdata = True

print("disassemblando .text ...", file=sys.stderr)
INS = [(i.address, i.mnemonic, i.op_str, i.size) for i in md.disasm(code, tva)]
IDX = {a: k for k, (a, *_r) in enumerate(INS)}
print("instruções:", len(INS), file=sys.stderr)


def va_of_string(s):
    out = []
    for m in re.finditer(re.escape(s.encode()) + b"\x00", img):
        out.append(base + m.start())
    return out


def refs_to(value):
    h = hex(value)
    return [k for k, (a, mn, op, sz) in enumerate(INS) if h in op]


def func_start(k):
    """Volta até um prólogo plausível (push ebp; mov ebp, esp) ou alinhamento int3/nop."""
    j = k
    while j > 0:
        a, mn, op, sz = INS[j]
        if mn == "push" and op == "ebp" and INS[j + 1][1] == "mov" and INS[j + 1][2] == "ebp, esp":
            return INS[j][0]
        if INS[j - 1][1] in ("int3",) and mn != "int3":
            return a
        j -= 1
    return None


def dump(addr, n=60):
    k = IDX[addr]
    for a, mn, op, sz in INS[k:k + n]:
        print(f"  {a:08x}  {mn} {op}")


if __name__ == "__main__":
    for name in sys.argv[1:]:
        for sva in va_of_string(name):
            print(f"== string {name!r} em {sva:#x}")
            for k in refs_to(sva):
                a = INS[k][0]
                print(f"   ref em {a:#x} ({INS[k][1]} {INS[k][2]}), função ~{func_start(k) or 0:#x}")
                for a2, mn, op, sz in INS[k:k + 6]:
                    print(f"      {a2:08x}  {mn} {op}")
