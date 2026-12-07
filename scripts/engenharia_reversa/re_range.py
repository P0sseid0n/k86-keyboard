import sys
sys.path.insert(0,'.')
import re_hid as R
a0=int(sys.argv[1],16); a1=int(sys.argv[2],16)
for a,mn,op,sz in R.INS:
    if a0<=a<=a1: print(f'{a:08x}  {mn} {op}')
