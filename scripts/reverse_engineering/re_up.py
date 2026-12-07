import sys
sys.path.insert(0,'.')
import re_hid as R
for t in sys.argv[1:]:
    t=int(t,16); h=hex(t)
    ks=[k for k,(a,mn,op,sz) in enumerate(R.INS) if mn in('call','jmp') and op==h]
    print(f'chamadores de {h}: {len(ks)}')
    for k in ks: print(f'   {R.INS[k][0]:#x} {R.INS[k][1]} -> função ~{(R.func_start(k) or 0):#x}')
