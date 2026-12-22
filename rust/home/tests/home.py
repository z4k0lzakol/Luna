# Wykonuje kroki z dane.json na oryginale (luna.py) – to samo co examples/home.rs.   python home.py DANE.json KATALOG_WYNIKÓW
import json, os, sys, time
dane, out = sys.argv[1:3]; os.makedirs(out, exist_ok=True); sys.argv = ["luna.py"]
assert "scratchpad" in os.path.expanduser("~").replace("\\", "/") or "Temp" in os.path.expanduser("~"), "tylko tymczasowy katalog domowy"
sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
import luna
from luna import *
from datetime import datetime as DT
from PyQt6.QtTest import QTest
from PyQt6.QtNetwork import QNetworkProxy
from PyQt6.QtWebEngineWidgets import QWebEngineView
D = json.load(open(dane, encoding="utf-8")); PORT = int(os.environ.get("LUNA_PORT", "1"))
app = QApplication(["luna"]); app.setCursorFlashTime(0); QNetworkProxy.setApplicationProxy(QNetworkProxy(QNetworkProxy.ProxyType.HttpProxy, "127.0.0.1", PORT))
luna.load_local_fonts(); app.setStyleSheet(luna.full_style())
class FDT(DT):
    @classmethod
    def now(cls, tz=None): return cls.fromtimestamp(1767441845.25)
luna.datetime = FDT
LOG = []; REQ = []; READ = []; ADD = [None]
class RL:
    @staticmethod
    def get(): return type("L", (), {"items": READ})
luna.ReadLater = RL
class FakeAdd:
    def __init__(self, parent, have): LOG.append(["dodaj", sorted(have)])
    def exec(self): return ADD[0] is not None
    def chosen(self): return [tuple(x) for x in ADD[0]]
luna.AddDialog = FakeAdd
class Strona:
    def __init__(self, t, u): self.t, self.u = t, u
    def title(self): return self.t
    def url(self): return QUrl(self.u)
class Karta(QWidget):
    def __init__(self, i, d):
        super().__init__(); self.i = i; self.d = d; self.title_text, self.pending, self.ws, self.group, self.container, self.asleep = d["title_text"], d["pending"], d["ws"], d["group"], d["container"], d["asleep"]
        self.icon = None
        if d["icon"]: pm = QPixmap(64, 64); pm.fill(QColor(d["icon"])); self.icon = QIcon(pm)
        self.web = Strona(*d["web"]) if d["web"] else None; self.main = Strona(d["title_text"], d["url"]) if d["url"] else None
    def on_home(self): return self.d["home"]
    def go(self, t): LOG.append(["go", self.i, t])
class Stos:
    def __init__(self, b): self.b = b
    def currentWidget(self): return self.b.karty[self.b.nr] if self.b.karty else None
    def count(self): return len(self.b.karty)
    def widget(self, i): return self.b.karty[i]
class Br(QWidget):
    private = "LUNA_TEST_PRYWATNE" in os.environ
    suggest_popup, _suggest_choose, hide_suggest = Browser.suggest_popup, Browser._suggest_choose, Browser.hide_suggest
    def __init__(self, store):
        super().__init__(); self.store = store; self._suggest = None; self.karty = []; self.nr = 0; self.stack = Stos(self); self._closed = []; self.ws = "Główna"; self.strona = None
        self.setObjectName("okno"); v = QVBoxLayout(self); v.setContentsMargins(0, 0, 0, 0); v.setSpacing(0); self.address = QLineEdit(); self.address.setObjectName("address"); v.addWidget(self.address)
        self.addr = SuggestController(self.address, self); self.find_bar = FindBar(self); v.addWidget(self.find_bar)
        self.frame = BgFrame(); h = QHBoxLayout(self.frame); h.setContentsMargins(6, 6, 6, 6); self.home = HomePage(store); self.home.attach_suggest(self); h.addWidget(self.home); v.addWidget(self.frame, 1)
        self.home.opened.connect(lambda t: LOG.append(["opened", t]))
    def cur(self): return self.strona or self.stack.currentWidget()
    def all_tabs(self): return list(self.karty)
    def activate(self, t): LOG.append(["activate", t.i])
    def ai_login_link(self, t): r = "claude.ai/magic-link" in t; LOG.append(["ai", t, r]); return r
    def restore_closed(self, i): LOG.append(["restore", i])
    def open_read_later(self, x): LOG.append(["read", x["id"]])
    def workspaces(self): return ["Główna", "Praca", "Żółta"]
    def switch_ws(self, w): self.ws = w; LOG.append(["ws", w])
    def container_color(self, c): return c
    def palette_entries(self): return [{"kind": k, "rank": r, "icon": glyph(g), "title": t, "sub": s, "fn": (lambda k=k, t=t, i=i: LOG.append(["cmd", k, t, i])), "hay": fold(f"{t} {s} {e}")} for i, (k, r, g, t, s, e) in enumerate(D["palette"])]
    def palette_go(self, t): LOG.append(["palgo", t])
store = luna.Store(); luna.FEAT_STORE.append(store); PRAWDZIWA = store.http
class Odp:
    def abort(self): pass   # przerywanie sprawdza test z prawdziwą siecią
def http(url, cb, headers=None, timeout=12000, raw=False): REQ.append((url, cb)); LOG.append(["net", url, timeout]); return Odp()
store.http = http
w = Br(store); w.setGeometry(40, 30, 1100, 800); w.show(); w.activateWindow()
ts, pal, find = TabSearch(w), CommandPalette(w), w.find_bar
widok = find.view; find.view = lambda: widok() if w.strona else None   # karty z danych testu nie mają prawdziwych stron
def pump(n=4):
    for _ in range(n): app.processEvents()
def wait(ms):
    e = time.monotonic() + ms / 1000
    while time.monotonic() < e: app.processEvents(); time.sleep(.001)
def save(name, x):
    pm = x.grab() if isinstance(x, QWidget) else x
    pm.save(os.path.join(out, name + ".png"), "PNG")
ROLE = Qt.ItemDataRole.UserRole
def rows(l): return [l.item(i).text() for i in range(l.count())]
def dane_pop(p): return [p.list.item(i).data(ROLE) for i in range(p.list.count())]
def lista(x): return [rows(x.list), [x.list.item(i).toolTip() for i in range(x.list.count())], [x.list.item(i).font().bold() for i in range(x.list.count())], x.list.currentRow(), x.list.height(), x.width(), x.height(), x.x(), x.y(), x.edit.text()] if x.isVisible() else None
def stan():
    p = w._suggest; h = w.home; fw = app.focusWidget()
    r = [h.search.text(), h.search.isModified(), w.address.text(), w.address.isModified(),
         ["search" if p.owner is h.sugg else "address", dane_pop(p), p.list.currentRow(), p.x(), p.y(), p.width(), p.height()] if p is not None and p.isVisible() else None,
         [h.sugg.timer.isActive(), h.sugg._hide_t.isActive(), w.addr.timer.isActive(), w.addr._hide_t.isActive(), h._rt.isActive()], lista(ts), lista(pal),
         [rows(h.grid), h.grid.width(), h.grid.height(), h.search.width()], [rows(h.recent), [b.text() for b in h.seg_btns.values()], [b.isChecked() for b in h.seg_btns.values()]], h.count.text(), [find.isVisible(), find.count.text(), find.edit.text()],
         fw.objectName() if fw is not None else "", LOG[:]]
    LOG.clear(); return r
CFG = [None]
def reset(i):
    c = json.loads(json.dumps(D["configs"][i])); CFG[0] = c; ts.hide(); pal.hide(); find.hide()
    for e in (w.home.search, w.address, find.edit): e.clear()
    w.home.sugg.hide(); w.addr.hide(); w.home.sugg.net = []; w.addr.net = []; w.home._rt.stop()
    store.settings.clear(); store.settings.update(c["settings"]); luna.CURRENT[0] = c["engine"]; store.items, store.history, store.recent = c["items"], c["history"], c["recent"]
    w._closed = c["closed"]; READ[:] = c["reading"]; w.home.list_mode = store.settings.get("home_list", "recent")
    for k in w.karty: k.deleteLater()
    w.karty = [Karta(k, d) for k, d in enumerate(c["tabs"])]; w.nr = c["cur"]; w.ws = "Główna"; REQ.clear(); w.home.refresh(); pump(); LOG.clear()
KEYS = {"Down": Qt.Key.Key_Down, "Up": Qt.Key.Key_Up, "Return": Qt.Key.Key_Return, "Enter": Qt.Key.Key_Enter, "Escape": Qt.Key.Key_Escape, "Backspace": Qt.Key.Key_Backspace}
MODS = {0: Qt.KeyboardModifier.NoModifier, "ctrl": Qt.KeyboardModifier.ControlModifier, "shift": Qt.KeyboardModifier.ShiftModifier}
BTN = {1: Qt.MouseButton.LeftButton, 2: Qt.MouseButton.RightButton, 4: Qt.MouseButton.MiddleButton}
def cel(n): return {"main": w, "ts": ts, "pal": pal, "popup": w._suggest, "find": find, "frame": w.frame}[n]
def edit(n): return {"search": w.home.search, "address": w.address, "ts": ts.edit, "pal": pal.edit, "find": find.edit}[n]
def lst(n): return {"grid": w.home.grid, "recent": w.home.recent, "ts": ts.list, "pal": pal.list, "popup": w._suggest.list if w._suggest else None}[n]
def miejsce(n, row):
    l = lst(n)
    if l is None or not l.isVisible() or not 0 <= row < l.count(): return None
    v = l.viewport(); return v, l.visualItemRect(l.item(row)).center()
def okno(v, p): return v.window().windowHandle(), v.mapTo(v.window(), p)
def klawisz(x, k, m=0):
    if x is not None and x.isVisible(): QTest.keyClick(x.window().windowHandle(), KEYS[k], MODS[m])
def mysz(v, p, typ, b=1):
    h, q = okno(v, p)
    if typ == 2: QTest.mousePress(h, BTN[b], MODS[0], q)
    elif typ == 3: QTest.mouseRelease(h, BTN[b], MODS[0], q)
    else: QTest.mouseMove(h, q)
def plik():
    try: return open(luna.DATA, encoding="utf-8", newline="").read()
    except OSError: return ""
def odpowiedzi(v):
    def go():
        d = next((x for x in app.topLevelWidgets() if isinstance(x, QInputDialog) and x.isVisible()), None)
        if d is None: return
        LOG.append(["okienko", f"{d.windowTitle()}|{d.labelText()}|{d.textValue()}"]); odpowiedzi(v[1:])
        if v and v[0] is not None: d.setTextValue(v[0]); d.accept()
        else: d.reject()
    QTimer.singleShot(40, go)
def krok(s):
    k, a = s[0], s[1:]
    if k == "reset": reset(a[0])
    elif k == "focus": edit(a[0]).setFocus(); pump()
    elif k == "ins": edit(a[0]).insert(a[1])
    elif k == "set": edit(a[0]).setText(a[1])
    elif k == "key": klawisz(cel(a[0]), a[1], a[2])
    elif k in ("click", "hover"):
        m = miejsce(a[0], a[1])
        if m is None: LOG.append(["brak"])
        elif k == "hover": mysz(m[0], m[1], 5); pump()
        else: mysz(m[0], m[1], 5); mysz(m[0], m[1], 2, a[2]); mysz(m[0], m[1], 3, a[2])
    elif k == "tick":
        for c in (w.home.sugg, w.addr):
            if c.timer.isActive(): c.timer.stop(); c.fetch_net()
    elif k == "hidetick":
        for c in (w.home.sugg, w.addr):
            if c._hide_t.isActive(): c._hide_t.stop(); c._hide_popup()
    elif k == "net":
        i = a[0] if a[0] >= 0 else len(REQ) + a[0]
        if 0 <= i < len(REQ): REQ[i][1](a[1], None, 200)
    elif k == "settle":
        if w.home._rt.isActive(): w.home._rt.stop(); w.home.refresh()
    elif k == "changed": store.changed.emit()
    elif k == "wait": wait(a[0])
    elif k == "mode": w.home.set_list_mode(a[0])
    elif k == "open": (ts if a[0] == "ts" else pal).open(); pump()
    elif k == "hide": (ts if a[0] == "ts" else pal).hide(); w.activateWindow(); pump()
    elif k == "size": w.resize(*a); pump()
    elif k == "bg": store.settings["bg"] = a[0]; w.home.update()
    elif k == "lista": w.home.recent.setVisible(a[0]); w.home.seg_box.setVisible(a[0]); pump()
    elif k == "priv": w.setWindowTitle("Luna – okno prywatne")
    elif k == "find": find.open(); pump()
    elif k == "found": find.count.setText(f"{a[0]} z {a[1]}" if a[1] else "Brak wyników")
    elif k == "shot":
        pump(); x = cel(a[1])
        if x is None or not x.isVisible(): LOG.append(["brak okna", a[0]])
        else:
            if a[1] == "frame": w.frame._recompute(); pump()
            save(a[0], x)
    elif k == "addans": ADD[0] = a[0]
    elif k == "add": ADD[0] = a[0]; w.home.add_dialog(); LOG.append(["plik", plik()])
    elif k == "drag":
        m = miejsce("grid", a[0])
        if m is None: LOG.append(["brak"]); return
        v, p = m; t = QPoint(a[1], a[2]); QTimer.singleShot(60, lambda: mysz(v, t, 5)); QTimer.singleShot(90, lambda: mysz(v, t + QPoint(1, 0), 5)); QTimer.singleShot(120, lambda: mysz(v, t + QPoint(1, 0), 3))
        mysz(v, p, 2); mysz(v, p + QPoint(4, 0), 5); mysz(v, p + QPoint(14, 0), 5); mysz(v, p + QPoint(20, 0), 5); wait(170); LOG.append(["plik", plik()])
    elif k in ("menu", "menushot"):
        m = miejsce("grid", a[0]); ile = a[1] if k == "menu" else -1
        if m is None: LOG.append(["brak"]); return
        def go():
            x = app.activePopupWidget()
            if not isinstance(x, QMenu): LOG.append(["bez menu"]); return
            LOG.append(["menu", [q.text() for q in x.actions()], x.x(), x.y(), x.width(), x.height()])
            if k == "menushot": save(a[1], x)
            else: odpowiedzi(a[2])
            for _ in range(ile + 1): klawisz(x, "Down")
            klawisz(x, "Return" if ile >= 0 else "Escape")
        QTimer.singleShot(40, go); w.home.grid.customContextMenuRequested.emit(m[1]); wait(60); LOG.append(["plik", plik()])
W = {}; kroki = {}
w.home.sugg.hide(); pump()
# --- podpowiedzi: ten sam tekst i ta sama odpowiedź sieci → ta sama lista
wyn = []; last = None; n0 = time.monotonic()
for c, q, odp in D["cases"]:
    if c != last: reset(c); last = c; w.home.search.setFocus(); pump()
    s = w.home.sugg; s.hide(); s.net = []; REQ.clear(); w.home.search.setText(q); s.on_text(q); v = s.visible(); e1 = s.entries(q.strip()) if q.strip() else []; t = s.timer.isActive(); s.timer.stop()
    r = [q, v, e1, t, luna.normalize(q), s.looks_like_url(q)]
    if t:
        s.fetch_net(); r.append(REQ[-1][0] if REQ else None)
        if REQ: REQ[-1][1](odp, None, 200); r += [s.visible(), dane_pop(w._suggest) if s.visible() else None]
    wyn.append(r)
kroki["przypadki"] = wyn; LOG.clear(); print("python: podpowiedzi", len(wyn), round(time.monotonic() - n0, 1), "s", flush=True)
for name, ss in D["seqs"].items():
    r = []; w.resize(1100, 800); w.activateWindow(); pump()
    for s in ss: krok(s); r.append([s, stan()])
    kroki[name] = r
print("python: kroki", round(time.monotonic() - n0, 1), "s", flush=True)
# --- animacja wejścia, zegar, ukrycie i odświeżenie w tle
reset(1); store.settings["features"]["animations"] = True; w.home.hide(); store.items.append({"name": "W tle", "url": "https://tlo.pl"}); store.changed.emit(); a = [w.home._dirty, w.home._rt.isActive(), w.home._ct.isActive()]
w.home.show(); e = [x.graphicsEffect() is not None for x in (w.home.headbox, w.home.search, w.home.grid)]; b = [w.home._dirty, w.home._ct.isActive()]; wait(1000); w.frame._recompute(); pump(); save("dom_po_animacji", w.frame)
kroki["wejscie"] = [a, e, b, [x.graphicsEffect() is None for x in (w.home.headbox, w.home.search, w.home.grid)], rows(w.home.grid), w.home.clock.text(), w.home.date.text()]; store.settings["features"]["animations"] = False
daty = []
for t in [1767441845 + 86400 * 17 * i + 3671 * i for i in range(60)]:
    FDT.now = classmethod(lambda cls, tz=None, t=t: cls.fromtimestamp(t)); w.home._tick_clock(); daty.append([w.home.clock.text(), w.home.date.text()])
kroki["daty"] = daty
# --- ikony kart, tekst bez polskich znaków
for i, (c, k, s) in enumerate([(None, None, False), ("#ff8800", None, False), ("#ff8800", "#7aa2ff", True), (None, "#ff8a8a", True), (None, "", False)]):
    ic = None
    if c: pm = QPixmap(64, 64); pm.fill(QColor(c)); ic = QIcon(pm)
    save(f"karta_{i}", tab_icon(ic, k, s).pixmap(32, 32))
kroki["fold"] = [fold(x) for x in [c[1] for c in D["cases"]] + ["ZAŻÓŁĆ GĘŚLĄ JAŹŃ", "ﬁ ½ Å ệ ǆ", "ΆΣ", "", "한국어", "İI"]]
for k in ("search", "app", "history", "tabs", "external"): save("gpix_" + k, gpix(k))
# --- zaznaczanie fragmentu
class Malarz(QPainter):   # luna.py: drawPixmap(QRect, QPixmap, QRectF) – PyQt nie ma takiej wersji (TypeError, ramka zaznaczenia się nie rysuje); tu z QRectF, jak zamierzono
    def drawPixmap(self, *a): super().drawPixmap(*((QRectF(a[0]), *a[1:]) if len(a) == 3 and isinstance(a[2], QRectF) else a))
luna.QPainter = Malarz
w.home.clock.setText("12:00"); pump(); src = w.frame.grab()
for d in (1.0, 2.0):
    pm = QPixmap(src); pm.setDevicePixelRatio(d); r = RegionPicker(pm, QRect(20, 20, 500, 300)); got = []; r.picked.connect(got.append); r.show(); pump(); save(f"region_{d:.0f}_pusty", r); log = []
    for x0, y0, x1, y1 in ((50, 60, 250, 180), (300, 200, 100, 5), (10, 10, 12, 12), (450, 280, 700, 500)):
        if not r.isVisible(): r.show(); pump()
        mysz(r, QPoint(x0, y0), 2); mysz(r, QPoint((x0 + x1) // 2, (y0 + y1) // 2), 5); mysz(r, QPoint(x1, y1), 5); save(f"region_{d:.0f}_{x0}", r); q = r.sel(); mysz(r, QPoint(x1, y1), 3)
        log.append([q.x(), q.y(), q.width(), q.height(), r.isVisible(), len(got), [got[-1].width(), got[-1].height(), got[-1].devicePixelRatio()] if got else None])
        if len(got): save(f"region_{d:.0f}_{x0}_wynik", got[-1])
    r.show(); pump(); QTest.keyClick(r.windowHandle(), Qt.Key.Key_Escape); log.append(r.isVisible()); kroki[f"region_{d:.0f}"] = log
luna.QPainter = QPainter
# --- prawdziwa sieć przez pośrednika: opóźnienie, przerwanie poprzedniego zapytania, błędna odpowiedź
if PORT > 1:
    store.http = PRAWDZIWA; reset(1); w.activateWindow(); w.home.search.setFocus(); pump(); r = []
    for n in luna.SUGGEST_URLS: luna.SUGGEST_URLS[n] = "http://" + n.lower() + ".test/ac?q="
    for q, ms in (("wolno", 450), (" kot", 600), ("", 900), ("zepsute", 700), ("latin", 700), ("blad", 700)):
        if q == "": wait(ms); r.append(stan()[4]); continue
        if q[0] != " ": w.home.search.clear()
        w.home.search.insert(q); wait(ms); r.append(stan()[4])
    kroki["siec"] = r; store.http = http; w.home.sugg.hide(); reset(1)
# --- szukanie na prawdziwej stronie
v = QWebEngineView(); ok = []; v.loadFinished.connect(ok.append); v.resize(400, 300); v.setHtml("<p>Kot, kotek i żółw. KOT.</p>" + "<p>inne</p>" * 50 + "<p>kot na końcu</p>"); v.show()
e = time.monotonic() + 20
while not ok and time.monotonic() < e: wait(10)
w.strona = type("T", (), {"web": v, "on_home": lambda self: False})(); w.activateWindow(); find.edit.clear(); find.open(); r = [bool(ok)]
def czekaj(f):
    old = find.count.text(); f(); e = time.monotonic() + 3
    while find.count.text() == old and time.monotonic() < e: wait(10)
    wait(60); r.append(find.count.text())
czekaj(lambda: find.edit.insert("kot")); 
for k, m in (("Return", 0), ("Return", 0), ("Return", "shift"), ("Return", "shift"), ("Enter", 0)): czekaj(lambda: klawisz(w, k, m))
for i in (0, 1): b = find.findChildren(QToolButton)[i]; czekaj(b.click)
czekaj(lambda: find.edit.setText("nie ma")); czekaj(lambda: find.edit.setText("żółw")); klawisz(w, "Escape"); r.append(find.isVisible()); czekaj(find.open); find.findChildren(QToolButton)[2].click(); r.append(find.isVisible()); kroki["na_stronie"] = r
json.dump({"style": full_style()}, open(os.path.join(out, "info.json"), "w", encoding="utf-8")); json.dump(kroki, open(os.path.join(out, "kroki.json"), "w", encoding="utf-8"), ensure_ascii=False)
print("python: gotowe", round(time.monotonic() - n0, 1), "s", flush=True); os._exit(0)
