import os,sys,re
sys.stdout.reconfigure(encoding="utf-8")
s=open(os.path.expandvars(r'%LOCALAPPDATA%/Programs/Attack Shark Driver/resources/app/dist/static/js/main_ce30f667.js'),encoding='utf-8',errors='replace').read()
name=sys.argv[1]
m=re.search(r'[ ,]'+re.escape(name)+r'=function\(e\)\{',s)
i=m.start()+1
seg=s[i:i+300000]
end=re.search(r'\}\((\w+)\)[,;]',seg)
print(name,'at',i,'base',end.group(1),'len',end.end())
open(name+'.js','w',encoding='utf-8').write(seg[:end.end()])
for x in sorted(set(re.findall(r'"(\w+)",function',seg[:end.end()]))): print(x,end=' ')
print()
