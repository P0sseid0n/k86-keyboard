import sys,struct,re
sys.path.insert(0,'.')
import re_hid as R
for t in sys.argv[1:]:
    v=int(t,16); pat=struct.pack('<I',v)
    locs=[R.base+m.start() for m in re.finditer(re.escape(pat),R.img)]
    print(hex(v),'aparece como ponteiro em',[hex(x) for x in locs])
    for loc in locs:
        h=hex(loc)
        ks=[k for k,(a,mn,op,sz) in enumerate(R.INS) if h in op]
        for k in ks: print('   referenciado por', hex(R.INS[k][0]), R.INS[k][1], R.INS[k][2], 'função ~', hex(R.func_start(k) or 0))
        # imprime vizinhanca da tabela
        off=loc-R.base
        print('   tabela:', [hex(struct.unpack('<I',R.img[off+4*i:off+4*i+4])[0]) for i in range(-4,6)])
