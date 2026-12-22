# Porównuje kroki.json obu wersji i wypisuje pierwszą różnicę w każdym ciągu.   python kroki.py KATALOG_PYTHON KATALOG_RUST
import json, os, sys
a, b = (json.load(open(os.path.join(d, "kroki.json"), encoding="utf-8")) for d in sys.argv[1:3]); zle = wart = 0
def roz(x, y, p=""):
    if type(x) is not type(y) and not (isinstance(x, (int, float)) and isinstance(y, (int, float))): return [(p, x, y)]
    if isinstance(x, list) and len(x) == len(y): return [r for i, (m, n) in enumerate(zip(x, y)) for r in roz(m, n, f"{p}/{i}")]
    if isinstance(x, dict) and set(x) == set(y): return [r for k in x for r in roz(x[k], y[k], f"{p}/{k}")]
    return [] if x == y else [(p, x, y)]
for k in sorted(set(a) | set(b)):
    x, y = a.get(k, []), b.get(k, []); wart += max(len(x), len(y)); n = 0
    for i in range(max(len(x), len(y))):
        m, o = (z[i] if i < len(z) else None for z in (x, y))
        if m != o:
            n += 1
            if n <= 1 or (k == "przypadki" and n < 6):
                print(f"{k}[{i}] {str(m[0] if isinstance(m, list) and m else '')[:120]}")
                for q in roz(m, o)[:3]: print("   ", q[0], "\n      py  ", str(q[1])[:300], "\n      rust", str(q[2])[:300])
    if n: zle += n; print(f"  {k}: różnych {n} z {len(x)}")
print(f"KROKI: {len(set(a) | set(b))} ciągów, {wart} stanów, różnych {zle}")
