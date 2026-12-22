# Porównuje stany po każdym kroku (stan.txt).   python roznice.py PY RS
import json, re, sys
a, b = (open(p, encoding="utf-8").read().splitlines() for p in sys.argv[1:3]); bad = 0; n = len(a) // 2
BEZ = r"\nPodzielony ekran z: .*"   # podpowiedź zrobiona, zanim strona podała tytuł – zależy od szybkości sieci
def rozne(x, y, p=""):
    if isinstance(x, list) and isinstance(y, list) and len(x) == len(y):
        for i, (u, v) in enumerate(zip(x, y)): yield from rozne(u, v, f"{p}/{i}")
    elif isinstance(x, str) and isinstance(y, str) and "127.0.0.1" in x + y and re.sub(BEZ, "", x) == re.sub(BEZ, "", y): return
    elif x != y or type(x) != type(y) and not {type(x), type(y)} <= {int, float}: yield f"{p}: py {json.dumps(x, ensure_ascii=False)[:300]} | rs {json.dumps(y, ensure_ascii=False)[:300]}"
for i in range(0, min(len(a), len(b)) - 1, 2):
    d = list(rozne(json.loads(a[i + 1]), json.loads(b[i + 1])))
    if d:
        bad += 1
        if bad <= 12: print(f"krok {a[i][:160]}"); [print("   ", z) for z in d[:6]]
print(f"STANY: kroków {n} / {len(b) // 2}, różnych {bad}")
