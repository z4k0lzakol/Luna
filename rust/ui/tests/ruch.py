# To samo co examples/ruch.rs, oryginałem (luna.py). Wynik: KATALOG/ruch.json, czasy.json i dźwięki.    python ruch.py KATALOG [KATALOG_RUST do porównania]
import json, os, sys, wave, struct
out = sys.argv[1]; other = sys.argv[2] if len(sys.argv) > 2 else None; os.makedirs(out, exist_ok=True); sys.argv = ["luna.py"]
assert "Temp" in os.path.expanduser("~"), "tylko tymczasowy katalog domowy"
sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
import luna
from luna import *
from PyQt6.QtGui import QWheelEvent
from PyQt6.QtCore import QEventLoop, QPointF, QPoint, QEvent
app = QApplication(["luna"]); app.setStyleSheet(luna.full_style())
class S:
    settings = {"features": {}}
    def feature(self, n): return S.settings["features"].get(n, FEATURES[n][2])
luna.FEAT_STORE.append(S()); BG.store = S(); r, times = {}, {}; hi = lambda: FluidAnimation._hires
def wait(ms): QTimer.singleShot(ms, app.quit); app.exec()
d = os.path.join(out, "dzwieki"); os.makedirs(d, exist_ok=True)
for name, data in luna._snd_defs().items():
    with wave.open(os.path.join(d, name + ".wav"), "wb") as w:
        w.setnchannels(1); w.setsampwidth(2); w.setframerate(luna._SR); w.writeframes(b"".join(struct.pack("<h", int(max(-1.0, min(1.0, v)) * 32000)) for v in data))
r["klatka"] = FluidAnimation.frame_ms(); T = QEasingCurve.Type; ms_ = lambda t: (time.perf_counter() - t) * 1000
for name, prop, a, b, ms, kind in (("wysokosc", b"maximumHeight", 0, 200, 200, T.InOutCubic), ("zwijanie", b"maximumHeight", 173, 0, 200, T.InOutCubic), ("szerokosc", b"maximumWidth", 0, 300, 300, T.OutCubic), ("krycie", b"opacity", 1.0, 0.0, 380, T.InOutSine)):
    w = QWidget(); eff = QGraphicsOpacityEffect(w); w.setGraphicsEffect(eff); t = eff if prop == b"opacity" else w
    an = FluidAnimation(t, prop, w); an.setDuration(ms); an.setEasingCurve(kind); an.setStartValue(a); an.setEndValue(b); log = []; end = []
    an.valueChanged.connect(lambda v: log.append(v)); t0 = time.perf_counter(); an.finished.connect(lambda: end.append(ms_(t0))); an.start(); held = hi(); wait(ms + 150)
    r[name] = [log[0], log[-1], len(end), an._timer.isActive(), t.property(prop.decode()), held, hi()]; times[name] = [end[0], len(log)]
w = QWidget(); an = FluidAnimation(w, b"maximumHeight", w); n = []; an.finished.connect(lambda: n.append(1)); an.setEndValue(100); an.start(); wait(60); an.stop(); wait(300); r["stop"] = [len(n), an._timer.isActive(), hi()]
S.settings["features"]["animations"] = False; an.start(); r["wylaczone"] = [len(n), an._timer.isActive(), w.maximumHeight()]; k = []; tw = Tween(w, k.append, 200); tw.start(); r["tween_wyl"] = [k, tw.running()]; S.settings["features"]["animations"] = True
host = QObject(); t = QWidget(); an = FluidAnimation(t, b"maximumHeight", host); an.setEndValue(100); an.start(); t.deleteLater(); wait(60); r["cel_usuniety"] = [an._timer.isActive(), hi()]
p = QWidget(); an = FluidAnimation(p, b"maximumHeight", p); an.setDuration(100); an.setEndValue(100); an.start(); p.deleteLater(); wait(40); a = hi(); wait(1700); r["okno_usuniete"] = [a, hi()]
log, done = [], []; tw = Tween(w, log.append, 280, lambda: done.append(1)); tw.start(); wait(420); r["tween"] = [log[0], log[-1], len(done), tw.running(), hi()]
tw.start(); wait(50); tw.stop(True); r["tween_koniec"] = [log[-1], len(done), tw.running(), hi()]; tw.stop(True); r["tween_drugi"] = len(done)
for i, sizes in enumerate(([1, 1], [300, 500, 1])):
    s = QSplitter(); [s.addWidget(QWidget()) for _ in sizes]; s.resize(811, 300); s.show(); wait(30); s.setSizes(sizes); animate_split(s); first = s.sizes(); wait(420); r[f"podzial{i}"] = [first, s.sizes(), hi()]; s.hide()
class Tab(QWidget): pass
tab = Tab(); lay = QVBoxLayout(tab); lay.setContentsMargins(0, 0, 0, 0); sp = QSplitter(); a, b = QWidget(), QWidget(); sp.addWidget(a); sp.addWidget(b); lay.addWidget(sp); tab.resize(800, 300); tab.split, tab.sides = sp, [a, b]; pm = QPixmap(800, 300); pm.fill(QColor("#ff0000"))
wipe_split(tab, pm); r["zjazd_ukryty"] = tab.findChild(QLabel) is not None; tab.show(); wait(30); wipe_split(tab, pm)
def red():
    i = tab.grab().toImage(); return sum(i.pixelColor(x, 150).red() > 128 for x in range(800))
full = red(); wait(450); times["zjazd_srodek"] = red(); wait(260); r["zjazd"] = [full, tab.findChild(QLabel) is not None, red(), hi()]
v = [QWidget() for _ in range(3)]; v[0].show(); v[2].show(); wait(30); soft_reveal(v); on = lambda: [x.graphicsEffect() is not None for x in v]; a = on(); wait(600); r["wylanianie"] = [a, on(), hi()]
inner = QWidget(); inner.setFixedSize(200, 3000); s = scroll_page(inner); s.resize(220, 400); s.show(); wait(30); sb = s.verticalScrollBar()
def wheel(dy, ctrl=False):
    q = QPointF(50, 50); app.sendEvent(s.viewport(), QWheelEvent(q, q, QPoint(0, 0), QPoint(0, dy), Qt.MouseButton.NoButton, Qt.KeyboardModifier.ControlModifier if ctrl else Qt.KeyboardModifier.NoModifier, Qt.ScrollPhase.NoScrollPhase, False))
v = []; wheel(-120); v.append(sb.value()); wait(300); v.append(sb.value())
for _ in range(3): wheel(-120); wait(30)
wait(300); v.append(sb.value()); wheel(1200); wait(300); v.append(sb.value()); wheel(-100000); wait(300); v.append(sb.value()); wheel(120, True); wait(50); v.append(sb.value()); r["kolko"] = v; r["kolko_stop"] = [s._anim._timer.isActive(), hi()]
c = Caption(); first = c.text(); c.next(); hidden = c.phase == "idle"; c.show(); on = c.timer.isActive(); c.next(); c.next(); wait(420); swapped = c.text() == c.pool[1] and c.phase == "in"; wait(420); end = c.phase == "idle"; c.hide()
r["podpis"] = [first == c.pool[0], hidden, on, swapped, end, c.timer.isActive(), len(c.pool), hi()]
class H:   # powitania: podmieniona godzina
    h = 0
    @staticmethod
    def currentDateTime(): return H
    @staticmethod
    def time(): return H
    @staticmethod
    def hour(): return H.h
keep = luna.QDateTime; luna.QDateTime = H; r["powitania"] = [(setattr(H, "h", h), Caption.greeting())[1] for h in range(24)]; luna.QDateTime = keep
k = Skeleton(3); k.show(); wait(170); moved = k.phase > 0; on = k._t.isActive(); k.hide(); r["szkielet"] = [moved, on, k._t.isActive(), k.height()]
n = NoticeBar(); cl = []; n.info("a", 80); a = n.isVisible(); wait(160); b = n.isVisible(); n.info("a", 80); n.ask("b", [("x", lambda: cl.append(1), True)]); wait(160); still = n.isVisible(); n.btns.itemAt(0).widget().click(); r["pasek"] = [a, b, still, n.isVisible(), len(cl), n.btns.count()]
json.dump(r, open(os.path.join(out, "ruch.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1); json.dump(times, open(os.path.join(out, "czasy.json"), "w"))
if other:
    q = json.load(open(os.path.join(other, "ruch.json"), encoding="utf-8")); r = json.loads(json.dumps(r)); bad = [k for k in set(r) | set(q) if r.get(k) != q.get(k)]
    for k in bad: print("RÓŻNICA", k, "\n  py  ", r.get(k), "\n  rust", q.get(k))
    print("czasy py  ", json.dumps(times)); print("czasy rust", open(os.path.join(other, "czasy.json")).read()); print(f"ruch: {len(r)} wyników, różnych {len(bad)}")
    snd = 0
    for f in sorted(os.listdir(d)):
        x, y = (open(os.path.join(z, "dzwieki", f), "rb").read() for z in (out, other))
        if x != y: snd += 1; m = [abs(p - q) for p, q in zip(struct.unpack(f"<{len(x) // 2 - 22}h", x[44:]), struct.unpack(f"<{len(y) // 2 - 22}h", y[44:]))]; print("dźwięk", f, "różnych próbek", sum(map(bool, m)), "maks.", max(m))
    print(f"dźwięki: {len(os.listdir(d))} plików, różnych {snd}")
sys.stdout.flush(); os._exit(0)
