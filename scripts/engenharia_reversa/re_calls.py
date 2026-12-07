import sys, pickle, os
sys.path.insert(0, '.')
import re_hid as R
def callers(target):
    t = hex(target)
    return [k for k,(a,mn,op,sz) in enumerate(R.INS) if mn=='call' and (op==t or op==f'dword ptr [{t}]')]
def show(name, target, depth=3, seen=None):
    seen = seen or set()
    for k in callers(target):
        f = R.func_start(k)
        print('  '*(3-depth) + f'{name}: chamada em {R.INS[k][0]:#x}, função {f or 0:#x}')
        if f and depth>1 and f not in seen:
            seen.add(f); show(f'{f:#x}', f, depth-1, seen)
show('SetFeature', 0xa7d8cc, 4)
print()
show('GetFeature', 0xa7d8d0, 4)
