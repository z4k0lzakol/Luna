# Wykonuje scenariusz.txt oryginałem (luna.py).   python scenariusz.py P S Z DZIENNIK     (USERPROFILE i HOME → katalog tymczasowy)
import json, os, sys
P, S, Z, OUT = sys.argv[1:5]; HERE = os.path.dirname(os.path.abspath(__file__)); W = "py"; sys.argv = ["luna.py"]
assert "scratchpad" in os.path.expanduser("~").replace("\\", "/"), "tylko tymczasowy katalog domowy"
sys.path.insert(0, os.path.abspath(os.path.join(HERE, "..", "..", "..")))
import luna, time, shutil
from luna import *
from PyQt6.QtCore import QEventLoop, QPoint, QPointF, QEvent, QMimeData
from PyQt6.QtGui import QMouseEvent, QDropEvent
app = QApplication(["luna"]); app.setQuitOnLastWindowClosed(False)
LOG = []
def norm(s): return s.replace(PW_KEY, "KEY:").replace(P, "P").replace(S, "S").replace(Z, "Z").replace("?" + W, "?W").replace(str(HOME), "DOM")
def show(v): return json.dumps(v, ensure_ascii=False, separators=(",", ":"))
def ev(*a): LOG.append(norm("  " + " ".join(x if isinstance(x, str) else show(x) for x in a)))
def wait(ms): lp = QEventLoop(); QTimer.singleShot(int(ms), lp.quit); lp.exec()
def until(f, ms=8000):
    t = time.time() + ms / 1000
    while time.time() < t:
        if f(): return True
        wait(20)
    return False
class Psl:
    data = 1
class Shield:
    psl = None
    def prepare(self, page, url, main): ev("prepare", url.toString()[:60], main)
    def install(self, p): ev("install", p.isOffTheRecord())
    def popup_blocked(self, u, o): ev("popup?", u.toString(), o.toString()); return "reklama" in u.toString()
class Store_(QObject):
    http = Store.http
    def __init__(self): super().__init__(); self.nam = QNetworkAccessManager(self); self.settings = {}
    def save_soon(self): ev("save_soon")
store = Store_(); BASE = f"http://127.0.0.1:{P}"
_h = Store.http
def http(url, cb, **k): return _h(store, url.replace("https://sponsor.ajay.app/api/skipSegments", BASE + "/sb"), cb, **k)
store.http = http; luna.TR_URL = BASE + "/tr?tl=%s"
SHIELD.append(Shield()); VAULT.append(Vault()); dl = DownloadManager(); DOWNLOADS.append(dl); DL = str(HOME / "Pobrane testowe"); os.makedirs(DL); dl.folder = lambda: DL.replace("\\", "/")
dl.started.connect(lambda n: ev("pobieranie", n)); dl.finished.connect(lambda r: ev("pobrano", os.path.basename(dl.path(r))))
FN = {}   # kolejność końca równoległych pobierań bywa różna – w dzienniku sortujemy
class Browser_:
    store = store
    def go_home(self): ev("go_home")
    def open_url_new_tab(self, u, c=""): ev("nowa karta", u, c)
    def raise_(self): pass
    def activateWindow(self): ev("okno na wierzch")
    def adopt_popup(self, v, own):
        ev("adopt", v.url().toString(), own.n); v.setParent(None); v.owner = own; ADOPT.append(v); v.resize(800, 600); v.show()
    def page_context_menu(self, v, d, hid, pos): ev("menu", {"link": d["link"], "link_text": d["link_text"], "media": d["media"].value, "media_url": d["media_url"], "sel": d["sel"], "edit": d["edit"], "miss": d["miss"], "sugg": d["sugg"], "image": d["image"], "video": d["video"], "pt": list(d["pt"])}, hid)
    def tab_from_mime(self, md): return bytes(md.data(TAB_MIME)).decode()
    def drop_tab_on_view(self, v, tab): ev("upuszczono", tab)
    def pip_closed(self, v, t, show_tab=False): ev("pip_closed", t >= 0, show_tab)
    def open_in_split(self, u): ev("podział", u)
B = Browser_(); ADOPT = []; V = {}; OK = {}
class Own:
    def __init__(self, n, main, cur): self.n, self.browser, self.is_m, self.c = n, B, main, cur; B.cur = lambda: self if self.c else None
    def show_home(self): ev("show_home")
    def sync_scroll_from(self, v, r): ev("przewinięto", f"{r:.2f}")
class Note:
    def info(self, t, *a, **k): ev("info", t)
class Self: notice = Note()
def wire(n, v):
    p = v.page(); OK[n] = 0; v.lp = p
    p.pw_captured.connect(lambda d: ev(n, "hasło", d)); p.peek_requested.connect(lambda u: ev(n, "peek", u)); p.sb_skipped.connect(lambda d: ev(n, "sb", d)); v.link_requested.connect(lambda u: ev(n, "link", u))
    def fin(ok): OK[n] += 1; ev(n, "wczytano", ok)
    v.loadFinished.connect(fin); v.urlChanged.connect(lambda u: ev(n, "adres", u.toString()[:90])); v.titleChanged.connect(lambda t: ev(n, "tytuł", t[:90]))
def view(n, cont, owned, main=True, notice=True):
    w = QWidget(); w.resize(900, 700)
    if notice: w.notice = NoticeBar(); w.notice.setParent(w)
    v = WebView(w, cont); v.setGeometry(0, 0, 900, 700); v.win = w
    if owned: v.owner = Own(n, main, main); v.owner.main = v if main else None; v.owner.main = v
    if owned: v.owner.browser = B
    wire(n, v); V[n] = v; w.show(); w.activateWindow(); wait(50)
def js(n, code, world=0, v=None):
    r = []; (v.page() if v else getattr(V[n], 'lp', None) or V[n].page()).runJavaScript(code, world, r.append); until(lambda: r, 5000); ev("js", r[0] if r else "BRAK")
def go(n, u): k = OK[n]; V[n].setUrl(QUrl(u)); until(lambda: OK[n] > k, 15000); wait(150)
def cbwait(f):
    r = []; f(lambda x: r.append(x)); until(lambda: r, 5000); return r[0] if r else "BRAK"
def mouse(v, x, y, btn=Qt.MouseButton.LeftButton, mod=""):
    t = v.focusProxy() or v; g = QPointF(t.mapToGlobal(QPoint(x, y))); m = Qt.KeyboardModifier.ShiftModifier if mod == "shift" else Qt.KeyboardModifier.NoModifier; p = QPointF(x, y); N = Qt.MouseButton.NoButton
    for e in (QMouseEvent(QEvent.Type.MouseMove, p, g, N, N, m), QMouseEvent(QEvent.Type.MouseButtonPress, p, g, btn, btn, m), QMouseEvent(QEvent.Type.MouseButtonRelease, p, g, btn, N, m)): app.sendEvent(t, e)
def auto(label, left=250):
    w = app.activeModalWidget()
    if w is None: left and QTimer.singleShot(20, lambda: auto(label, left - 1)); return
    bs = w.findChildren(QPushButton); t = w.text() if isinstance(w, QMessageBox) else " ".join(x.text() for x in w.findChildren(QLabel)); ev("okno", w.windowTitle(), t, [b.text() for b in bs]); [b for b in bs if b.text() == label][0].click()
def attrs(n):
    s = V[n].lp.settings(); A = QWebEngineSettings.WebAttribute; ev("ustawienia", {a.name: s.testAttribute(a) for a in A if a.value in (11, 13, 14, 15, 17, 26, 29, 30, 33, 37)})
def bright(n):
    im = V[n].grab().toImage(); c = im.pixelColor(im.width() // 2, im.height() - 40); ev("jasna" if c.lightness() > 128 else "ciemna")
def hid(n): return Highlights.for_url(V[n].url().toString())[0]["id"]
def full(n): f = luna.PAGE_FULLSCREEN.get(V[n].lp); ev("pełny ekran", None if f is None else [f.windowTitle(), f.isFullScreen(), f.hint.isVisible(), f.view.page() is V[n].lp])
class C:
    view = staticmethod(view); go = staticmethod(go); wait = staticmethod(wait); auto = staticmethod(auto); attrs = staticmethod(attrs); bright = staticmethod(bright); full = staticmethod(full)
    def js(n, c): js(n, c)
    def jsapp(n, c): js(n, c, 1)
    def html(n, h, u): k = OK[n]; V[n].setHtml(h, QUrl(u)); until(lambda: OK[n] > k, 8000); wait(150)
    def fill(n, u, p): luna.Browser.fill(Self, V[n], u, p)
    def fillat(n, o, u, p):
        if origin_of(V[n].url().toString()) == o: luna.Browser.fill(Self, V[n], u, p); ev("wpisano")
        else: ev("inna strona")
    def gen(n, p): V[n].page().runJavaScript(GEN_FILL_JS.replace("%P%", json.dumps(p)), 1)
    def email(n, a): V[n].page().runJavaScript(EMAIL_FILL_JS.replace("%V%", json.dumps(a)), 1)
    def click(n, x, y, mod=""): mouse(V[n], x, y, mod=mod)
    def rclick(n, x, y):
        from PyQt6.QtGui import QContextMenuEvent
        t = V[n].focusProxy(); mouse(V[n], x, y, Qt.MouseButton.RightButton)
    def drop(n):
        V[n].hide(); V[n].show(); wait(50)   # jak przy zmianie karty: filtr zdarzeń zakłada showEvent
        t = V[n].focusProxy(); md = QMimeData(); md.setData(TAB_MIME, b"karta-7")
        for x in (QEvent.Type.DragEnter, QEvent.Type.DragMove, QEvent.Type.Drop):
            e = QDropEvent(QPointF(9, 9), Qt.DropAction.MoveAction, md, Qt.MouseButton.LeftButton, Qt.KeyboardModifier.NoModifier, x); e.ignore(); app.sendEvent(t, e); ev("przeciąganie", e.isAccepted())
    def adopted(n):
        if ADOPT: V[n] = ADOPT.pop(0); OK[n] = 0
        else: ev("BRAK przejętej karty")
    def popups(): ev("okienka", [[p.windowTitle(), p.url().toString(), p.width(), p.height()] for p in luna.POPUPS])
    def popjs(c): js(None, c, 0, luna.POPUPS[0])
    def popclick(x, y): mouse(luna.POPUPS[0], x, y)
    def DEL(n): v = V.pop(n); w = getattr(v, "win", None); v.deleteLater(); w and w.close(); wait(100)
    def err(n): e = V[n].page()._err; ev("błąd", None if e is None else [e[0].toString(), e[1], e[2], e[3]])
    def download(n, u): V[n].page().triggerAction; V[n].page().download(QUrl(u)); wait(250)
    def files(): ev("pliki", sorted(os.listdir(DL)))
    def notice(n, label):
        nb = V[n].win.notice; bs = [nb.btns.itemAt(i).widget() for i in range(nb.btns.count())]; ev("pasek", nb.text.full if hasattr(nb.text, "full") else nb.text.text(), [b.text() for b in bs], nb.isVisible())
        for b in bs:
            if b.text() == label: b.click()
    def fullclose(n): luna.PAGE_FULLSCREEN[V[n].lp].close()
    def dark(on, ex): DARK["on"] = on; DARK["except"] = set(ex); [p.apply_dark() for p in list(luna.LUNA_PAGES)]
    def hl(n, color, note):
        v = V[n]; h = json.loads(cbwait(lambda cb: luna._safe_js(v, HL_CAPTURE % (json.dumps(color), json.dumps(note.strip())), cb))); h.update(color=color, note=note.strip()); Highlights.add(v.url().toString(), h, v.title()); ev("zakreślono", True)
    def hldata():
        t = (HOME / ".luna_zakreslenia.json").read_text(encoding="utf-8"); ev("plik", re.sub(r'"t": \d+', '"t": T', re.sub(r'"id": "h[0-9a-z]+"', '"id": ID', t)))
    def hlapply(n): apply_highlights(V[n])
    def hlnote(n, note): h = hid(n); Highlights.set_note(V[n].url().toString(), h, note); luna._safe_js(V[n], "document.querySelectorAll('mark[data-lhl=%s]').forEach(function(m){m.title=%s;m.style.cursor=%s})" % (json.dumps(h), json.dumps(note), json.dumps("help")))
    def hlrem(n): h = hid(n); luna.Browser.highlight_remove(Self, V[n], h)
    def tr(n, t):
        x = translator_for(store, V[n])
        if not hasattr(x, "_log"): x._log = 1; x.status.connect(lambda s: ev("tłumacz", s, x.done_items))
        x.start(t)
    def trrestore(n): V[n]._translator.restore()
    def trstat(n): x = V[n]._translator; ev("tłumacz", [x.active, x.busy, x.failed, x.done_items, x.target])
    def sb(n, u, re_=False):
        q = QUrl(u); st = store; st.feature = lambda f: True; luna.Browser.on_view_url(type("X", (), {"store": st}), V[n], q, re_); ev("fragmenty", cbwait(lambda cb: SponsorBlock.segments(st, youtube_id(q), cb)))
    def ddg(): ev("ddg", VAULT[0].data.get("ddg"))
    def speed(n, r): luna._safe_js(V[n], SPEED_JS % r)
    def pip(n):
        v = V[n]; r = cbwait(lambda cb: v.page().runJavaScript(PIP_FIND_JS, 1, cb)); i = json.loads(r) if r else None; ev("film", None if i is None else [i["url"], i["title"]])
        if i: C.P = PipWindow(B, v, i); C.P.destroyed.connect(lambda *_: setattr(C, "P", None)); C.P.show()
    def compact(on):
        w = QWidget(); w.resize(400, 200); s, t, a = QWidget(w), QWidget(w), QLineEdit(w); s.setGeometry(0, 0, 400, 40); t.setGeometry(0, 40, 400, 40); a.setGeometry(0, 90, 200, 30); w.show(); t.hide()
        w.store = type("S", (), {"settings": {"compact": on}})(); w._tool, w._strip, w.address = t, s, a; h = luna.CompactHover(w); s.installEventFilter(h); t.installEventFilter(h); o = []; look = lambda: o.append(t.isVisible())
        ent = lambda x, k: QApplication.sendEvent(x, QEvent(k)); E = QEvent.Type
        look(); ent(s, E.Enter); look(); ent(s, E.Leave); ent(t, E.Enter); wait(900); look(); ent(t, E.Leave); look(); wait(300); look(); wait(700); look()
        ent(s, E.Enter); w.activateWindow(); a.setFocus(); wait(50); o.append(a.hasFocus()); ent(s, E.Leave); wait(900); look(); w.setFocus(); wait(900); look(); w.close(); ev("pasek narzędzi", o)
    def resume(n, t): luna.Browser.pip_closed(None, V[n], t, False)
    P = None
    def pipstate():
        p = C.P; ev("pip", None if p is None else [p.width(), p.height(), p.yt, p.web.url().toString()])
        if p: js(None, "!!window.__lunaV&&document.querySelector('video').style.position", 1, p.web)
    def pipclose(tab): C.P.finish(tab)
    def otpn(n): ev("pola", cbwait(lambda cb: luna._safe_js(V[n], OTP_FILL_JS % ('""', "false"), cb)))
    def otp(n, s, o): luna.Browser.fill_totp(Self, V[n], {"totp": s}, o); wait(200)
    def probe(n): ev("formularz", json.loads(cbwait(lambda cb: luna._safe_js(V[n], ADDR_JS % ("{}", "false"), cb))))
    def addr(n, a): ev("adres", json.loads(cbwait(lambda cb: fill_address(V[n], a, cb))))
    def pick(n, x, y, up):
        z = V[n].zoomFactor() or 1.0; a = "null,null" if x is None else f"{x / z:.1f},{y / z:.1f}"; ev("element", json.loads(cbwait(lambda cb: luna._safe_js(V[n], PICK_JS % (a, up), cb))))
    def pickhide(n, s): luna._safe_js(V[n], PICK_HIDE_JS % json.dumps(s))
    def scroll(n, on): luna._safe_js(V[n], SCROLL_SYNC_JS.replace("%K%", json.dumps(PW_KEY)) if on else SCROLL_SYNC_OFF_JS)
    def scrollset(n, r): luna._safe_js(V[n], f"window.__lunaSS && window.__lunaSS.set({r:.5f});")
    O = None
    def peek(u, c):
        if C.O is None: C.W = QMainWindow(); C.W.setCentralWidget(QWidget()); C.W.resize(1000, 700); C.W.show(); B.centralWidget = C.W.centralWidget; X = type("PeekOverlay", (PeekOverlay,), {"__init__": lambda s, b: PeekOverlay.__init__(s, b)}); C.O = PeekOverlay(B)
        C.O.open(u, c)
    def peekstate(): o = C.O; g = o.card.geometry(); ev("podgląd", [o.isVisible(), o.title.full if hasattr(o.title, "full") else o.title.text(), o.current_url(), o.view.container, [g.x(), g.y(), g.width(), g.height()]])
    def peekcmd(c): {"tab": C.O.to_tab, "split": C.O.to_split, "close": C.O.close_peek}[c]()
    def privdrop(): luna._CONTAINER_PROFILES.pop(PRIVATE, None)
    def disk(): ev("profile na dysku", sorted(x for x in os.listdir(HOME / ".luna_profile" / "kontenery")), sorted(os.listdir(HOME / ".luna_profile")))
    def crash(n): V[n].page().triggerAction(QWebEnginePage.WebAction.Stop); V[n].setUrl(QUrl("chrome://crash"))
    def cover(n): c = getattr(V[n], "_crash_cover", None); ev("zasłona", c is not None and c.isVisible())
    def coverbtn(n, w): [b for b in V[n]._crash_cover.findChildren(QPushButton) if b.text() == {"retry": "Spróbuj ponownie", "back": "Wróć"}[w]][0].click()
    def errlog(): t = luna.ERROR_LOG.read_text(encoding="utf-8") if luna.ERROR_LOG.exists() else ""; ev("dziennik", sorted(re.sub(r"kod -?\d+", "kod N", x) for x in t.split("\n") if x and not x.startswith("---")))
    def counts(): ev("stron", len([p for p in luna.LUNA_PAGES]) > 0, "okienek", len(luna.POPUPS))
C.del_ = C.DEL
luna.copy_secret = lambda t: ev("schowek", len(t))
only = os.environ.get("TYLKO"); on = True
def main():
    global on
    for line in open(os.path.join(HERE, "scenariusz.txt"), encoding="utf-8"):
        line = line.rstrip("\n")
        if not line or line.startswith("#"): continue
        if line.startswith("=="):
            on = not only or any(x in line for x in only.split(",") + ["profil"]); LOG.append(line); print(line, flush=True); continue
        if not on: continue
        c = json.loads(line.replace("{P}", P).replace("{S}", S).replace("{Z}", Z).replace("{W}", W)); LOG.append(norm(show(c)))
        try: getattr(C, "del_" if c[0] == "del" else c[0])(*c[1:])
        except Exception as e: ev("WYJĄTEK", type(e).__name__, str(e))
    open(OUT, "w", encoding="utf-8", newline="\n").write("\n".join(LOG) + "\n"); sys.stdout.flush(); os._exit(0)
QTimer.singleShot(0, main); app.exec()
