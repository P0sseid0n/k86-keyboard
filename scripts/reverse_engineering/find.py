import os, sys, re
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
s = open(os.path.expandvars(r"%LOCALAPPDATA%/Programs/Attack Shark Driver/resources/app/dist/static/js/main_ce30f667.js"), encoding="utf-8", errors="replace").read()
pat = sys.argv[1]
w = int(sys.argv[2]) if len(sys.argv) > 2 else 300
n = int(sys.argv[3]) if len(sys.argv) > 3 else 5
start = int(sys.argv[4]) if len(sys.argv) > 4 else 0
cnt = 0
for m in re.finditer(pat, s[start:]):
    p = m.start() + start
    print(p, s[max(0, p - w):p + (m.end() - m.start()) + w].replace("\n", " "))
    print("-----")
    cnt += 1
    if cnt >= n:
        break
