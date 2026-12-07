import sys
sys.path.insert(0,'.')
import re_hid as R
start=int(sys.argv[1],16); n=int(sys.argv[2])
k=R.IDX[start]
for a,mn,op,sz in R.INS[k:k+n]:
    print(f'{a:08x}  {mn} {op}')
    if mn=='ret' and len(sys.argv)<4: pass
