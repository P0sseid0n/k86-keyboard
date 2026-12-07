import sys
for f in sys.argv[1:]:
    t = [float(l.split()[0]) for l in open(f) if l.strip()]
    g = [(b - a) * 1000 for a, b in zip(t, t[1:])]
    g = [x for x in g if x < 40]
    meio = [x for x in g if 0.6 < x < 7.4]
    print("%s: %d eventos, %d intervalos <40 ms, %.0f%% entre 0,6 e 7,4 ms" % (f, len(t), len(g), 100 * len(meio) / max(1, len(g))))
    h = {}
    for x in g: h[int(x)] = h.get(int(x), 0) + 1
    print("   histograma ms:", " ".join("%d:%d" % (k, h[k]) for k in sorted(h)))
