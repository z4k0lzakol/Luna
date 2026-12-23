# Porównuje stany (stan.txt) i obrazy po każdym kroku.   python roznice.py KATALOG
import json, os, re, sys
from PyQt6.QtGui import QColor, QImage, QPainter
T = sys.argv[1]; A, B = os.path.join(T, "py"), os.path.join(T, "rs"); F = QImage.Format.Format_ARGB32; ILE = int(os.environ.get("ILE", "10"))
wcz = lambda d: re.sub(r"(-)[0-9a-f]{6}(?=\")", r"\1XXXXXX", open(os.path.join(d, "stan.txt"), encoding="utf-8").read().replace("dom_py", "dom_rs")).splitlines()   # losowa końcówka identyfikatora kontenera
def norm(x, k=""):
    if isinstance(x, dict): return {a: norm(b, a) for a, b in x.items()}
    if isinstance(x, list): return [norm(b) for b in x]
    if isinstance(x, (int, float)) and not isinstance(x, bool) and x > 1.5e9: return "CZAS"
    return float(x) if isinstance(x, int) and not isinstance(x, bool) else x
def rozne(x, y, p=""):
    if isinstance(x, dict) and isinstance(y, dict):
        for k in sorted(set(x) | set(y)): yield from rozne(x.get(k, "-brak-"), y.get(k, "-brak-"), f"{p}/{k}")
    elif isinstance(x, list) and isinstance(y, list):
        if len(x) != len(y):
            a, b = [json.dumps(i, ensure_ascii=False) for i in x], [json.dumps(i, ensure_ascii=False) for i in y]; yield f"{p}: długość {len(x)}/{len(y)}; tylko py {str([i for i in a if i not in b])[:700]} | tylko rs {str([i for i in b if i not in a])[:700]}"
        else:
            for i, (u, v) in enumerate(zip(x, y)): yield from rozne(u, v, f"{p}/{i}")
    elif x != y: yield f"{p}: py {json.dumps(x, ensure_ascii=False)[:260]} | rs {json.dumps(y, ensure_ascii=False)[:260]}"
GODZ = re.compile(r"^\d\d:\d\d(:\d\d|<span.*</span>)?$|^Razem: \d+ MB")   # zegary i zużycie pamięci: porównujemy tylko miejsce
a, b = wcz(A), wcz(B); bad = 0; MASKI = {}
def bez_godz(d, nr):
    def idz(l):
        for e in l:
            if isinstance(e, list) and len(e) == 10 and isinstance(e[6], str) and GODZ.match(e[6]): e[6] = "GODZINA"; yield e[2:6]
    for k in ("shield_days", "privacy_report_at"): d["ust"].pop(k, None)   # zegar co minutę: moment, nie krok
    m = MASKI.setdefault(nr, []); m += list(idz(d["elementy"]))
    for q in d["popupy"]:
        if isinstance(q, list) and len(q) > 4 and isinstance(q[4], list): list(idz(q[4]))
    return d
for i in range(0, min(len(a), len(b)) - 1, 2):
    nr = json.loads(a[i])[0]; d = list(rozne(norm(bez_godz(json.loads(a[i + 1]), nr)), norm(bez_godz(json.loads(b[i + 1]), nr))))
    if d:
        bad += 1
        if bad <= ILE: print(f"krok {a[i][:150]}"); [print("   ", z) for z in d[:8]]
na, nb = ({f for f in os.listdir(d) if f.endswith(".png") and not f.startswith("roz_")} for d in (A, B)); zle = 0; px = 0
for f in sorted(na ^ nb): print("tylko", "py" if f in na else "rs", f); zle += 1
for f in sorted(na & nb):
    x, y = QImage(os.path.join(A, f)), QImage(os.path.join(B, f))
    if x.size() != y.size() or x.isNull(): print(f"{f}: rozmiar {x.width()}x{x.height()} / {y.width()}x{y.height()}"); zle += 1; continue
    x, y = x.convertToFormat(F), y.convertToFormat(F); p, q = (bytes(i.constBits().asarray(i.sizeInBytes())) for i in (x, y)); px += x.width() * x.height()
    if p == q: continue
    if "_okno" in f and MASKI.get(int(f[:3])):
        g = [QPainter(x), QPainter(y)]; k = float(os.environ.get("SKALA", "1"))
        for r in MASKI[int(f[:3])]: [z.fillRect(int(r[0] * k) - 1, int(r[1] * k) - 1, int(r[2] * k) + 3, int(r[3] * k) + 3, QColor("#000")) for z in g]
        [z.end() for z in g]; p, q = (bytes(i.constBits().asarray(i.sizeInBytes())) for i in (x, y))
        if p == q: continue
    w = x.width(); h = x.height(); zle += 1; rz = [r for r in range(h) if p[r * w * 4:(r + 1) * w * 4] != q[r * w * 4:(r + 1) * w * 4]]; pts = [(c, r) for r in rz for c in range(w) if p[(r * w + c) * 4:(r * w + c) * 4 + 4] != q[(r * w + c) * 4:(r * w + c) * 4 + 4]]
    m = max(abs(p[(r * w + c) * 4 + k] - q[(r * w + c) * 4 + k]) for c, r in pts for k in range(4)); xs = [c for c, _ in pts]
    if zle <= ILE * 3: print(f"{f}: pikseli {len(pts)}, maks. {m}, obszar {min(xs)},{rz[0]}–{max(xs)},{rz[-1]} z {w}x{h}")
    o = QImage(w * 2 + 10, h, F); o.fill(0xff555555); g = QPainter(o); g.drawImage(0, 0, x); g.drawImage(w + 10, 0, y); g.end(); o.save(os.path.join(B, "roz_" + f))
print(f"RAZEM: kroków {len(a) // 2} / {len(b) // 2}, stanów różnych {bad}; obrazów {len(na & nb)} ({px} px), różnych {zle}")
