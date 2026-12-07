import sys,re
sys.path.insert(0,'.')
import re_hid as R
for s in sys.argv[1:]:
    for m in re.finditer(re.escape(s.encode()), R.img):
        va=R.base+m.start(); h=hex(va)
        ks=[k for k,(a,mn,op,sz) in enumerate(R.INS) if h in op]
        print(repr(s),'em',h,'refs:',[(hex(R.INS[k][0]),hex(R.func_start(k) or 0)) for k in ks])
