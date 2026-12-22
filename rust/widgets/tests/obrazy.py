# Rysuje i klika oryginał (luna.py) według tests/scenariusz.json – to samo robi examples/obrazy.rs; porównuje ../ui/tests/porownaj.py.
#   python obrazy.py KATALOG_WYNIKÓW      (USERPROFILE i HOME muszą wskazywać na katalog tymczasowy)
import json, os, sys, time as rtime
out = sys.argv[1]; os.makedirs(out, exist_ok=True); sys.argv = ["luna.py"]; HERE = os.path.dirname(os.path.abspath(__file__))
assert "Temp" in os.path.expanduser("~"), "tylko tymczasowy katalog domowy"
sys.path.insert(0, os.path.join(HERE, "..", "..", ".."))
import luna
from luna import *
from types import SimpleNamespace as NS
from PyQt6.QtGui import QMouseEvent, QKeyEvent, QEnterEvent
from PyQt6.QtCore import QEventLoop, QPointF, QEvent, QPoint, QRect
from PyQt6.QtNetwork import QNetworkProxy
from PyQt6.QtCore import qInstallMessageHandler
qInstallMessageHandler(lambda t, c, m: None if 'propagateSizeHints' in m else print('QT', m, flush=True))
app = QApplication(["luna"]); QNetworkProxy.setApplicationProxy(QNetworkProxy(QNetworkProxy.ProxyType.HttpProxy, "127.0.0.1", 1))
luna.load_local_fonts(); app.setStyleSheet(luna.full_style()); info = {}; T0 = 1773039907; NOW = [T0]; NET = {}; LOG = []
class Tm:
    def __getattr__(self, n): return getattr(rtime, n)
    def time(self): return NOW[0]
class QDT(QDateTime):
    @staticmethod
    def currentDateTime(): return QDateTime.fromMSecsSinceEpoch(int(NOW[0] * 1000))
luna.time = Tm(); luna.QDateTime = QDT; SYS = [None]; luna.read_system = lambda prev=[None]: tuple(SYS[0]); luna.gen_password = lambda n=20: "Ab3-" * (n // 4)
def pump(n=6):
    for _ in range(n): app.processEvents()
def wait(ms):
    t = rtime.monotonic()
    while rtime.monotonic() - t < ms / 1000: app.processEvents(); rtime.sleep(0.001)
KINDS = ["QLabel", "QPushButton", "QToolButton", "QCheckBox", "QLineEdit", "QPlainTextEdit", "QComboBox", "QProgressBar", "QSlider", "QDateTimeEdit", "QListWidget", "QDialog", "QFrame", "QWidget"]
def tree(root):
    r = []
    for w in root.findChildren(QWidget):
        if not w.isVisibleTo(root): continue
        p = w.mapTo(root, QPoint(0, 0)); s = lambda n: w.property(n) if isinstance(w.property(n), str) else ""
        r.append([p.y(), p.x(), next(k for k in KINDS if w.inherits(k)), w.objectName(), w.width(), w.height(), w.isEnabled(), s("text"), s("plainText"), s("placeholderText"), s("currentText"), s("toolTip"), s("styleSheet"), bool(w.property("checked"))])
    return sorted("|".join(json.dumps(x, ensure_ascii=False) for x in v) for v in r)
def save(name, w, root=None):
    for s in w.findChildren(luna.Skeleton): s.phase = 0.0
    w.setFocus(); pm = w if isinstance(w, QPixmap) else w.grab(); pm.save(os.path.join(out, name + ".png"), "PNG"); info["drzewo_" + name] = tree(w)
def els(root, k):
    v = [w for w in root.findChildren(QWidget) if w.inherits(k) and w.isVisibleTo(root)]; return sorted(v, key=lambda w: (w.mapTo(root, QPoint(0, 0)).y(), w.mapTo(root, QPoint(0, 0)).x()))
NO = Qt.MouseButton.NoButton; LB = Qt.MouseButton.LeftButton; NM = Qt.KeyboardModifier.NoModifier
def click(w, x=None, y=None, b=LB):
    q = QPointF(w.width() // 2 if x is None else x, w.height() // 2 if y is None else y); g = QPointF(w.mapToGlobal(q.toPoint()))
    app.sendEvent(w, QMouseEvent(QEvent.Type.MouseButtonPress, q, g, b, b, NM)); app.sendEvent(w, QMouseEvent(QEvent.Type.MouseButtonRelease, q, g, b, NO, NM))
def key(w, k, t=""):
    for e in (QEvent.Type.KeyPress, QEvent.Type.KeyRelease): app.sendEvent(w, QKeyEvent(e, k, NM, t))
def typ(w, t):
    for c in t: key(w, 0x01000004 if c == "\n" else ord(c.upper()) if ord(c) < 128 else 0, "\r" if c == "\n" else c)
KEYS = {"Return": (0x01000004, "\r"), "Backspace": (0x01000003, "\b"), "End": (0x01000011, "")}

class Page:
    def __init__(s, v): s.v = v; s.mut = v[2]
    def recentlyAudible(s): return s.v[1]
    def isAudioMuted(s): return s.mut
    def setAudioMuted(s, on): s.mut = on; LOG.append(["mute", s.v[0], on])
    def runJavaScript(s, js, w=None, cb=None):
        if cb is None: LOG.append(["js", s.v[0], js]); return
        assert w == 0; cb(json.dumps({"t": s.v[0] + "!", "a": "Kanał", "playing": s.v[1], "n": 1}) if s.v[0] else None)
class Web:
    def __init__(s, v): s.p = Page(v)
    def page(s): return s.p
    def title(s): return s.p.v[0]
    def url(s): return QUrl("https://www.muzyka.pl/x")
class Tab:
    def views(s): return s.v
class Media(QObject):
    updated = pyqtSignal(dict); cover_ready = pyqtSignal(bytes); available = True
    def __init__(s): super().__init__(); s.state = {}; s.subs = 0
    def register(s): s.subs += 1
    def unregister(s): s.subs -= 1
    def cmd(s, c): LOG.append(["media", c])
class Br(QWidget):
    audio_changed = pyqtSignal()
    def __init__(s, store): super().__init__(); s.store = store; s.adr = None; s.tabs = []; s._focus_pomo = False; s.notice = NS(info=lambda t, *a: LOG.append(["notice", t])); s.stack = NS(count=lambda: len(s.tabs), widget=lambda i: s.tabs[i])
    def web(s): return None if s.adr is None else NS(url=lambda: QUrl(s.adr))
    def open_url_new_tab(s, u): LOG.append(["open", u])
    def open_market(s): LOG.append(["market"])
    def toggle_sidebar(s, x): LOG.append(["toggle", x])
    def update_sidebars(s): pass
    def start_focus(s, n, from_pomodoro=False): s._focus_pomo = from_pomodoro; LOG.append(["focus", n])
    def end_focus(s, done=True): s._focus_pomo = False; LOG.append(["unfocus", done])
    def activate(s, t): LOG.append(["activate", s.tabs.index(t)])
store = Store(); store.settings["weather_city"] = {"name": "", "lat": 0, "lon": 0}; store.fetch_weather = lambda: None
def http(url, cb, headers=None, timeout=12000, raw=False):
    LOG.append(["http", url, raw]); v = next((v for k, v in NET.items() if k in url), None); st = 200 if v is not None else None
    if isinstance(v, dict) and "_status" in v: st, v = v["_status"], v["_json"]
    d = (v.encode() if isinstance(v, str) else b"") if raw else json.loads(json.dumps(v)); QTimer.singleShot(0, lambda: cb(d, None if st else "brak", st))
store.http = http; br = Br(store); host = br.host = WidgetHost(store, br); BR = [br]; luna.browser_windows = lambda: BR; luna.LINK[:] = [NS(touch=lambda *a: None, notify_phones=lambda *a: LOG.append(["telefon", *a]))]
LOGO = open(os.path.join(HERE, "..", "..", "ui", "dane", "logo.png"), "rb").read(); TABS = [Tab() for _ in range(4)]

def call(f, a, w):
    if f == "tick": w.tick()
    elif f == "weather": store.weather = a[0]; store.weather_changed.emit()
    elif f == "refresh": w.refresh_now()
    elif f == "finish": w.finish()
    elif f == "secret": copy_secret(a[0])
    elif f == "clipread": LOG.append(["schowek", QApplication.clipboard().text()])
    elif f == "system": SYS[0] = a[0]; w.tick()
    elif f == "media": s = dict(a[0]); s.update(at=NOW[0] + s["at"]) if "at" in s else None; host.media.state = s; host.media.updated.emit(s)
    elif f == "cover": host.media.cover_ready.emit(LOGO)
    elif f == "tabs":
        br.tabs = TABS[:len(a[0])]
        for t, v in zip(br.tabs, a[0]): t.v = [Web(v)]
        br.audio_changed.emit()
    elif f == "ping":
        w.lost, w.sent = a[0], a[1]
        for m in a[2]: w.record(m)
    elif f == "color": w.show_color(QColor(a[0]))
    else: raise ValueError(f)
def timers(f): return sorted(t.interval() for t in f.findChildren(QTimer) if t.isActive())
def scenario(n, wid, sett, steps):
    global f
    for k in ("days", "watch", "notes", "todo", "countdown", "colors", "audio_mode", "rss", "parcels", "features", "widgets"): store.settings.pop(k, None)
    if sett.get("days") == "DNI": sett = {"days": {(date.today() - timedelta(days=i)).isoformat(): (i * 13) % 20 + 1 for i in range(200) if i < 5 or i * 7 % 5}}
    store.settings.update(json.loads(json.dumps(sett))); store.weather = {}; NOW[0] = T0; NET.clear(); LOG.clear(); SYS[0] = (12.4, 63.5, 87.0, True); luna.ParcelsWidget.STATUSES.clear(); host._media = Media(); br.tabs = []; br.adr = None; QApplication.clipboard().setText(""); pump()
    bg = BgFrame(); bg.setFocusPolicy(Qt.FocusPolicy.StrongFocus); l = QVBoxLayout(bg); l.setContentsMargins(14, 14, 22, 14); f = make_widget(wid, store, host); l.addWidget(f); l.addStretch(1); bg.resize(320, 700); name = f"{n:02d}_{wid}"
    if ["show"] not in steps: bg.show(); wait(20)
    for i, (op, *a) in enumerate(steps):
        if os.environ.get('KROKI'): print(n, i, op, str(a)[:80], flush=True)
        if op == "shot": pump(); save(f"{name}_{a[0]}", bg)
        elif op == "show": bg.show(); pump(1); pump(1)
        elif op == "net": NET.clear(); NET.update(a[0])
        elif op == "wait": wait(a[0])
        elif op == "time": NOW[0] = a[0]
        elif op == "fold": f.toggle(); wait(320)
        elif op == "click": click([w for w in els(f.body, a[0]) if len(a) < 3 or w.toolTip() == a[2]][a[1]])
        elif op == "type": typ(els(f.body, a[0])[a[1]], a[2])
        elif op == "key": key(els(f.body, a[0])[a[1]], *KEYS[a[2]])
        elif op == "combo": els(f.body, "QComboBox")[a[0]].setCurrentIndex(a[1])
        elif op == "url": br.adr = a[0]
        elif op == "clip": QApplication.clipboard().setText(a[0])
        elif op == "menu":
            v = [x for x in f.menu.actions() + [y for m in f.menu.actions() if m.menu() for y in m.menu().actions()] if x.text() == a[0]]; assert len(v) == 1, a; QTimer.singleShot(0, v[0].trigger); wait(5)
        elif op == "call": call(a[0], a[1:], f)
        else: raise ValueError(op)
    wait(5); on = timers(f); subs = host._media.subs; info["menu_" + name] = [[x.text(), [y.text() for y in x.menu().actions()] if x.menu() else None] for x in f.menu.actions()]; bg.hide(); pump(); off = timers(f); f.shutdown(); info["stan_" + name] = {"timery": on, "timery_po_stop": off, "timery_na_koniec": timers(f), "nasluch": [subs, host._media.subs], "log": list(LOG), "badge": f.badge.text()}
    info["ust_" + name] = json.loads(json.dumps({k: v for k, v in store.settings.items() if k != "weather_city"})); bg.deleteLater(); pump()
only = os.environ.get("TYLKO")
for i, s in enumerate(json.load(open(os.path.join(HERE, "scenariusz.json"), encoding="utf-8"))):
    if not only or s[0] in only.split(","): scenario(i, *s)

# --- obrazki i okna
if not only:
    for k in ("sun", "moon", "partly", "cloud", "rain", "snow", "storm", "fog", "inne"): weather_pixmap(k).save(os.path.join(out, f"pogoda_{k}.png"), "PNG")
    for i, (t, px, b) in enumerate((("https://luna.pl", 4, 4), ("a", 7, 0), ("ż" * 300, 3, 2))): qr_pixmap(t, px, b, *(("#111111", "#ffffff") if i else ("#123456", "#fedcba"))).save(os.path.join(out, f"qr_{i}.png"), "PNG")
    for k in ("widgets", "features"): store.settings.pop(k, None)
    NET.clear(); LOG.clear(); SYS[0] = (12.4, 63.5, 87.0, True); store.weather = {}; NOW[0] = T0; host._media = Media()
    d = AddDialog(None, ["https://www.youtube.com", CATALOG[3][1]]); d.show(); pump(); save("dodaj", d); typ(d.url, "wp.pl"); d.list.item(1).setCheckState(Qt.CheckState.Checked); pump(); save("dodaj2", d); info["dodaj"] = [list(x) for x in d.chosen()]; typ(d.name, " Poczta "); info["dodaj2"] = [list(x) for x in d.chosen()]; d.hide()
    CITY = [{"name": "Olsztyn", "region": "warmińsko-mazurskie", "county": "Olsztyn", "country": "Polska", "lat": 53.77995, "lon": 20.49416, "pop": 171803}, {"name": "Olsztyn", "region": "śląskie", "county": "powiat częstochowski", "country": "Polska", "lat": 50.75, "lon": 19.26667, "pop": 0}]
    CITY = luna.city_results({"results": [{"name": c["name"], "admin1": c["region"], "admin2": c["county"], "country": c["country"], "latitude": c["lat"], "longitude": c["lon"], "population": c["pop"]} for c in CITY]}); FOUND = []
    store.find_cities = lambda q, cb: FOUND.append((q, cb))
    for j, c in enumerate((None, {"name": "Kraków", "region": "małopolskie", "lat": 1, "lon": 2})):
        store.settings["weather_city"] = c; d = WeatherPlaceDialog(None, store); d.show(); pump(); save(f"miejsce_{j}", d)
    typ(d.search, "O"); wait(400); typ(d.search, "lsztyn"); wait(400); info["szukane"] = [x[0] for x in FOUND]; FOUND[-1][1]([]); wait(1000); save("miejsce_brak", d); d.find(); save("miejsce_szukam", d); FOUND[-1][1]([]); wait(1000); d.fill(CITY, 1); info["stare"] = d.list.count(); d.fill(CITY, 2); pump(); save("miejsce_lista", d)
    d.list.setCurrentRow(1); d.ok(); info["miasto0"] = [json.loads(json.dumps(store.settings["weather_city"])), d.isVisible(), d.result()]; d = WeatherPlaceDialog(None, store); d.show(); pump(); d.fill(CITY, 0); key(d.search, *KEYS["Return"]); pump(); info["miasto"] = [json.loads(json.dumps(store.settings["weather_city"])), d.isVisible(), d.result()]
    store.settings["weather_city"] = {"name": "", "lat": 0, "lon": 0}
    class Scr:
        def __init__(s): s.pm = QPixmap(500, 360); p = QPainter(s.pm); g = QLinearGradient(0, 0, 500, 360); g.setColorAt(0, QColor("#103050")); g.setColorAt(1, QColor("#f0a020")); p.fillRect(QRect(0, 0, 500, 360), QBrush(g)); p.end()
        def grabWindow(s, i): return s.pm
        def geometry(s): return QRect(0, 0, 500, 360)
    o = ScreenPicker(Scr()); got = []; o.picked.connect(lambda c: got.append(c.name())); o.cancelled.connect(lambda: got.append(None)); o.show(); pump()
    for i, (x, y) in enumerate(((60, 80), (480, 60), (30, 340), (499, 359), (0, 0))): app.sendEvent(o, QMouseEvent(QEvent.Type.MouseMove, QPointF(x, y), QPointF(x, y), NO, NO, NM)); pump(); save(f"probnik_{i}", o); click(o, x, y)
    app.sendEvent(o, QEvent(QEvent.Type.Leave)); pump(); save("probnik_poza", o); click(o, 5, 5, Qt.MouseButton.RightButton); key(o, 0x01000000); key(o, 65, "a"); info["probnik"] = got; o.close(); pump()

    # --- Rynek Widgetów i wspólne dane dwóch okien
    br2 = Br(store); br2.host = WidgetHost(store, br2); BR.append(br2); br.resize(1100, 800)
    store.settings["widgets"] = {w: {"on": i % 4 == 0, "side": "left" if i % 3 else "right", "order": i, "collapsed": False} for i, w in enumerate(WIDGETS)}; ORG = json.loads(json.dumps(store.settings["widgets"]))
    host.sync(); m = WidgetMarket(br); m.show(); pump(); save("rynek", m); m.cat_area.verticalScrollBar().setValue(500); pump(); save("rynek2", m); m.cat_area.verticalScrollBar().setValue(5000); pump(); save("rynek3", m)
    typ(m.search, "poGoda"); pump(); save("rynek_szukaj", m); typ(m.search, "zzz"); pump(); save("rynek_brak", m); m.search.clear(); click(m.tabs["inst"]); pump(); save("rynek_zainst", m); st = lambda: json.loads(json.dumps(store.settings["widgets"])); info["rynek0"] = st()
    def tb(t, i): click([w for w in els(m, "QToolButton") if w.toolTip() == t][i]); wait(60)
    tb("W dół", 0); info["rynek1"] = st(); tb("W górę", 1); info["rynek2"] = st(); tb("Przenieś do prawego panelu", 0); info["rynek3"] = st(); tb("Odinstaluj", 2); info["rynek4"] = st(); pump(); save("rynek_zainst2", m)
    host.right.user_collapsed = True; click(m.tabs["cat"]); pump(); store.settings["features"] = {"right": False}
    for i in (0, 1): click([w for w in els(m, "QPushButton") if w.text() == "+ Prawy panel"][i]); wait(60); info[f"rynek_dodaj{i}"] = [st(), json.loads(json.dumps(store.settings["features"]))]
    click([w for w in els(m, "QPushButton") if w.text() == "Odinstaluj"][0]); wait(60); info["rynek_usun"] = [st(), list(LOG)]; save("rynek_po", m)
    for w in list(WIDGETS): store.set_wcfg(w, on=False, emit=False)
    store.layout_changed.emit(); wait(60); click([w for w in els(m, "QToolButton") if w.text().startswith("Zainst")][0]); pump(); save("rynek_pusty", m); m.accept(); n = LOG[:]; LOG.clear()
    for w in ("notes", "todo"): store.set_wcfg(w, on=True, emit=False)
    store.settings["notes"] = "a"; store.settings["todo"] = []; store.layout_changed.emit(); wait(60); br2.host.sync(); a, b = host.inst, br2.host.inst; a["notes"].edit.setPlainText("wspólne"); wait(760); a["todo"].inp.setText("razem"); key(a["todo"].inp, *KEYS["Return"]); wait(30)
    info["wspolne"] = [b["notes"].edit.toPlainText(), tree(b["todo"]) == tree(a["todo"]), len(els(b["todo"], "QCheckBox"))]; b["notes"].edit.setPlainText("koniec"); b["notes"].shutdown(); info["wspolne2"] = [store.settings["notes"], a["notes"].edit.toPlainText()]
info["style"] = ""
json.dump(info, open(os.path.join(out, "info.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1, sort_keys=True); print("python:", len(os.listdir(out)), "plików"); sys.stdout.flush(); os._exit(0)
