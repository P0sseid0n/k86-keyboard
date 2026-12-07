import sys,time; sys.path.insert(0,__import__("os").path.dirname(__import__("os").path.abspath(__file__))); import kb, hid, tela_direta as td
passos=int(sys.argv[1]); intervalo=float(sys.argv[2]); atraso=float(sys.argv[3])
d=hid.Hid(kb.pick('PID_4015&MI_02'))
def gravar(dados):
    dados=bytes(dados)+bytes(392-len(dados))
    for pg in range(7):
        m=bytearray(64); m[0]=12; m[2]=0x80; m[3]=0x01; m[4]=pg; m[8:64]=dados[56*pg:56*pg+56]; td.ck(m); d.set(m); time.sleep(0.02)
time.sleep(atraso)
t00=time.time()
for k in range(1,passos+1):
    lim=round(22*k/passos)
    dados=bytearray()
    for i in range(128): dados+=bytes([0,200,0]) if i//6 < lim else bytes([0,0,0])
    t0=time.perf_counter(); gravar(dados); print('passo',k,'colunas',lim,'%.2f s'%(time.perf_counter()-t0),'t=%.1f'%(time.time()-t00),flush=True)
    time.sleep(intervalo)
d.close()
