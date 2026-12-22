# Porównuje dzienniki krok po kroku. Kolejność zdarzeń równoległych w jednym kroku (np. koniec dwóch pobierań) nie ma znaczenia.
import sys
def steps(f):
    o = []
    for l in open(f, encoding="utf-8").read().split("\n"):
        if l.startswith("  "): o[-1][1].append(l)
        elif l: o.append((l, []))
    return o
a, b = steps(sys.argv[1]), steps(sys.argv[2]); bad = 0; order = 0; part = ""
if [x[0] for x in a] != [x[0] for x in b]: print("INNE KROKI", len(a), len(b)); bad += 1
for (k, x), (_, y) in zip(a, b):
    if k.startswith("=="): part = k
    if x == y: continue
    if sorted(x) == sorted(y): order += 1; continue
    bad += 1; print(f"{part}\n{k}"); [print("  py  ", l[:700]) for l in x if l not in y]; [print("  rust", l[:700]) for l in y if l not in x]
print(f"RAZEM: {len(a)} kroków, {sum(len(x[1]) for x in a)} zdarzeń; różnych kroków {bad}, inna kolejność w kroku {order}")
