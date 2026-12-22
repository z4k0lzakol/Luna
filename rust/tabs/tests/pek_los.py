"""Losowe komunikaty stron o kartach, adresach i formularzach: Browser.on_form z luna.py i luna_tabs::on_form muszą dać te same
pytania, kolejkę i sejf.   python -I pek_los.py ŚCIEŻKA/karty.exe KATALOG_ROBOCZY [liczba] [ziarno]"""
import json, os, random, subprocess, sys, tempfile
EXE, W, *r = sys.argv[1:]; N = int(r[0]) if r else 1500; R = random.Random(int(r[1]) if len(r) > 1 else 5); os.makedirs(W, exist_ok=True)
D = tempfile.mkdtemp(prefix="pek_los_", dir=W).replace("\\", "/"); dom = lambda n: (os.makedirs(f"{D}/{n}"), f"{D}/{n}")[1]
os.environ.update(QT_QPA_PLATFORM="offscreen", LUNA_NO_SOUND="1", LUNA_NO_WELCOME="1", QTWEBENGINE_CHROMIUM_FLAGS="--disable-gpu --log-level=3"); h = dom("py"); os.environ.update(USERPROFILE=h, HOME=h)
def luhn(p):
    for c in "0123456789":
        t = sum(sum(divmod(int(x) * (2 if i % 2 else 1), 10)) for i, x in enumerate(reversed(p + c)))
        if t % 10 == 0: return p + c
KARTY = [luhn(R.choice(["4", "51", "2221", "34", "5018", "6", "9"]) + "".join(R.choice("0123456789") for _ in range(R.randrange(9, 14)))) for _ in range(7)]
C = lambda *a: R.choice(a); O = ["https://a.example", "http://b.example:81", "https://żółw.example", "file://", "about:"]; T = ["Polna 1", " polna 1 ", "Żółta 5", "", None, 7, "x" * 400, "\u2003Łódź\x1f", "Jan  Maria\tNowak", "Ola", 0, True, "ŁÓDŹ"]
def msg():
    d = {"origin": C(*O[:3], *O[:3], *O), "k": C("card", "card", "addr", "form", "form", "focus", "focus", "inne", None)}
    if d["k"] == "card": d.update(number=C(*KARTY, KARTY[0][:-1], KARTY[1] + "1", None, "", " " + KARTY[2] + " "), month=C("1", "04", "12", 5, "13", "0", "", None, "٤"), year=C("29", "2030", 31, "3", "", "02029"), name=C(*T))
    elif d["k"] == "addr":
        for k in ("full", "first", "last", "company", "street", "postal", "city", "email", "country", "obce"):
            if R.random() < .6: d[k] = C(*T)
    elif d["k"] == "form": d["f"] = C([{"n": C("a", "b", "c", "a" * 130, "", None), "l": C("Pole", "", None, "ż" * 70), "v": C(*T)} for _ in range(R.randrange(0, 5))] + C([], [], ["zły", None]), None) if R.random() < .1 else [{"n": n, "l": n.upper(), "v": C("1", "2")} for n in R.sample("abcd", R.randrange(1, 5))]
    elif d["k"] == "focus": d.update(t=C("card", "form", "form"), n=C(None, ["a"], ["a", "b"], ["a", "b", "c", "d"], ["c", "d", 5]))
    if R.random() < .05: d.pop(C("k", "origin"))
    return {"d": d, "prywatne": R.random() < .08, "klik": C("Zapisz", "Zapisz", "Zapisz", "Nie teraz", "Nie", "Nigdy", "", "", "") if R.random() < .9 else ""}
M = [msg() for _ in range(N)]; f = f"{D}/dane.json"; json.dump(M, open(f, "w", encoding="utf-8"), ensure_ascii=False)
sys.argv = ["luna.py"]; sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
import luna
from PyQt6.QtCore import QUrl
from PyQt6.QtWidgets import QApplication, QWidget
app = QApplication(["luna"]); store = luna.Store(); assert str(luna.VAULT[0].PATH).replace("\\", "/").startswith(D); B = luna.Browser; V = luna.VAULT[0]
class Widok:
    def url(s): return QUrl("about:blank")
class Okno:
    fill_vault, _ask_save, on_form, _offer_fill = B.fill_vault, B._ask_save, B.on_form, B._offer_fill
    def __init__(s): s.store = store; s.w = QWidget(); s.w.show(); s.notice = luna.NoticeBar(); s.notice.setParent(s.w); s.v = Widok()
    def web(s): return s.v
o = Okno(); py = []; n = o.notice; b = lambda: [n.btns.itemAt(i).widget() for i in range(n.btns.count())] if n.isVisible() else []
for m in M:
    o.private = m["prywatne"]
    try: o.on_form(o.v, json.loads(json.dumps(m["d"])))
    except Exception as e: print("wyjątek w Pythonie:", repr(e), str(m["d"].get("k"))); raise
    x = [n.isVisible(), n.text.text(), [q.text() for q in b()], [[q[0], q[2]] for q in n.queue]]
    q = next((q for q in b() if m["klik"] and q.text().startswith(m["klik"])), None); q and q.click()
    for _ in range(6): app.processEvents()
    py.append(x + [n.text.text(), json.loads(json.dumps(V.data))])
h = dom("rs"); subprocess.run([EXE, "pek-los", f, f"{D}/rs.json"], env={**os.environ, "USERPROFILE": h, "HOME": h}, check=True, timeout=200); rs = json.load(open(f"{D}/rs.json", encoding="utf-8"))
def bez(x): return {k: bez(v) for k, v in x.items() if k != "ts"} if isinstance(x, dict) else [bez(v) for v in x] if isinstance(x, list) else x
zle = 0
for i, (p, q) in enumerate(zip(bez(py), bez(rs))):
    if p != q:
        zle += 1
        if zle < 4: print(i, "RÓŻNICA", json.dumps(M[i], ensure_ascii=False)[:500], *(f"\n  [{j}] py {str(a)[-500:]}\n      rs {str(c)[-500:]}" for j, (a, c) in enumerate(zip(p, q)) if a != c))
d = V.data; print(f"KOMUNIKATY: {len(py)}, pytań {sum(bool(x[2]) for x in py)}, z kolejką {sum(bool(x[3]) for x in py)}, różnych {zle + abs(len(py) - len(rs))}; na końcu kart {len(d.get('cards', []))}, adresów {len(d.get('addresses', []))}, formularzy {len(d.get('forms', []))}, „nigdy” {len(d.get('never_fill', []))}"); sys.stdout.flush(); os._exit(1 if zle else 0)
