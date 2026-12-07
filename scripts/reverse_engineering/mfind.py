import sys
sys.stdout.reconfigure(encoding="utf-8")
s=open(sys.argv[1],encoding='utf-8',errors='replace').read()
k=sys.argv[2]; n=int(sys.argv[3]) if len(sys.argv)>3 else 30; w=int(sys.argv[4]) if len(sys.argv)>4 else 200
i=0;c=0
while c<n:
    i=s.find(k,i)
    if i<0: break
    print(i, s[max(0,i-w):i+w].replace("\n"," ")); print('---'); i+=len(k); c+=1
