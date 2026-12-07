import sys,time,math; sys.path.insert(0,__import__("os").path.dirname(__import__("os").path.abspath(__file__))); import kb, hid, reativa as R
modo=int(sys.argv[1]); opc=int(sys.argv[2],16); rgb=tuple(int(x) for x in sys.argv[3].split(',')); dur=float(sys.argv[4])
d=hid.Hid(kb.pick('PID_4015&MI_02'))
R.luz(d,modo,4,4,opc,rgb); print('luz', R.ler_luz(d).hex(' '), flush=True)
t0=time.time(); n=0
while time.time()-t0<dur:
    t=time.time()-t0
    barras=[max(0,min(6,round(3+3*math.sin(2*math.pi*(i/32.0 - t/3.0))))) for i in range(32)]
    R.musica(d,barras); n+=1; time.sleep(0.04)
print('enviados',n)
d.close()
