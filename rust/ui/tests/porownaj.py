# Porównuje dwa katalogi obrazów piksel po pikselu (RGBA) i info.json; przy różnicach zapisuje obok obraz „roz_…” (oryginał | Rust | różnica ×8).
#   python porownaj.py KATALOG_PYTHON KATALOG_RUST
import json, os, sys
from PyQt6.QtGui import QImage, QPainter
a, b = sys.argv[1:3]; F = QImage.Format.Format_ARGB32
na, nb = ({f for f in os.listdir(d) if f.endswith(".png") and not f.startswith("roz_")} for d in (a, b)); bad = 0; px = 0
for f in sorted(na ^ nb): print("tylko", "python" if f in na else "rust", f); bad += 1
for f in sorted(na & nb):
    x, y = QImage(os.path.join(a, f)), QImage(os.path.join(b, f))
    if x.size() != y.size() or x.isNull(): print(f"{f}: rozmiar {x.width()}x{x.height()} / {y.width()}x{y.height()}"); bad += 1; continue
    x, y = x.convertToFormat(F), y.convertToFormat(F); p, q = (bytes(i.constBits().asarray(i.sizeInBytes())) for i in (x, y)); px += x.width() * x.height()
    if p == q: continue
    d = [abs(m - n) for m, n in zip(p, q)]; w = x.width(); pts = [i // 4 for i, v in enumerate(d) if v]; xs = [i % w for i in pts]; ys = [i // w for i in pts]
    print(f"{f}: pikseli {len(set(pts))}, maks. {max(d)}, obszar {min(xs)},{min(ys)}–{max(xs)},{max(ys)} z {w}x{x.height()}"); bad += 1
    z = QImage(bytes(255 if i % 4 == 3 else min(255, v * 8) for i, v in enumerate(d)), w, x.height(), w * 4, F); o = QImage(w * 3 + 20, x.height(), F); o.fill(0xff555555); g = QPainter(o)
    for i, im in enumerate((x, y, z)): g.drawImage(i * (w + 10), 0, im)
    g.end(); o.save(os.path.join(b, "roz_" + f))
i, j = (json.load(open(os.path.join(d, "info.json"), encoding="utf-8")) for d in (a, b)); nk = 0; i["style"] = i["style"].replace("dom_py", "dom_rs")
for k in sorted(set(i) | set(j)):
    if i.get(k, "-brak-") != j.get(k, "-brak-"): nk += 1; print(f"info {k}:\n  py   {str(i.get(k, '-brak-'))[:400]}\n  rust {str(j.get(k, '-brak-'))[:400]}")
print(f"RAZEM: {len(na & nb)} obrazów, {px} pikseli, różnych {bad}; {len(set(i) | set(j))} wartości, różnych {nk}")
