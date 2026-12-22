# Wykonuje kroki z dane.json na oryginale (luna.py) – to samo co examples/okna.rs.   python okna.py DANE.json KATALOG_WYNIKÓW [tylko te ciągi]
import json, os, re, sys, time
dane, out, *tylko = sys.argv[1:]; os.makedirs(out, exist_ok=True); sys.argv = ["luna.py"]; HOME_ = os.path.normpath(os.path.expanduser("~"))
assert "scratchpad" in HOME_.replace("\\", "/") or "Temp" in HOME_, "tylko tymczasowy katalog domowy"
for k in ("LOCALAPPDATA", "APPDATA"): assert os.environ[k].replace("\\", "/").startswith(HOME_.replace("\\", "/")), k
sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
import luna
from luna import *
from datetime import datetime as DT, date as DD
from PyQt6 import sip
from PyQt6.QtCore import *
from PyQt6.QtWidgets import *
import faulthandler; faulthandler.dump_traceback_later(500, exit=True)   # zawieszony test sam się kończy
from PyQt6.QtTest import QTest
from PyQt6.QtNetwork import QNetworkProxy
D = json.load(open(dane, encoding="utf-8")); NOW = 1767441845.25; LOG = []; G = lambda s: s.replace("{D}", HOME_.replace("\\", "/"))
app = QApplication(["luna"]); app.setCursorFlashTime(0); QNetworkProxy.setApplicationProxy(QNetworkProxy(QNetworkProxy.ProxyType.HttpProxy, "127.0.0.1", 1))
luna.load_local_fonts(); app.setStyleSheet(luna.full_style())
class FDT(DT):
    @classmethod
    def now(cls, tz=None): return cls.fromtimestamp(NOW)
class FDD(DD):
    @classmethod
    def today(cls): return cls.fromtimestamp(NOW)
luna.datetime, luna.date = FDT, FDD
store = luna.Store(); luna.FEAT_STORE.append(store); SH, VA, DM = luna.SHIELD[0], luna.VAULT[0], luna.DOWNLOADS[0]
assert str(VA.PATH).startswith(HOME_)
S_ = QWebEnginePermission.State; C = {}; PER = []; HTTP = ["czysto"]
class FP:   # uprawnienie strony
    def __init__(s, h, k, g): s.h, s.k, s.g = h, k, g
    def state(s): return S_.Ask if s.g is None else S_.Granted if s.g else S_.Denied
    def origin(s): return QUrl("https://" + s.h)
    def permissionType(s): return getattr(QWebEnginePermission.PermissionType, s.k)
    def reset(s): PER.remove(s); LOG.append(["reset", s.h])
class Prof:
    def __init__(s, n): s.n = n
    def listAllPermissions(s): return list(PER) if not s.n else []
    def cookieStore(s): return s
    def deleteAllCookies(s): LOG.append(["ciasteczka", s.n])
    def clearHttpCache(s): LOG.append(["cache", s.n])
    def clearAllVisitedLinks(s): LOG.append(["odwiedzone", s.n])
GL = Prof(""); luna.get_profile = lambda c="": GL
class Req:
    def __init__(s, n, st, t, g): s.a = (n, st, t, g)
    def state(s): return QWebEngineDownloadRequest.DownloadState(s.a[1])
    def totalBytes(s): return s.a[2]
    def receivedBytes(s): return s.a[3]
    def downloadFileName(s): return s.a[0]
    def downloadDirectory(s): return HOME_ + "\\Downloads"
    def cancel(s): LOG.append(["anuluj", s.a[0]])
DM.folder = lambda: HOME_ + "\\Downloads"
class Svc:
    @staticmethod
    def openUrl(u): LOG.append(["otwórz", u.toLocalFile() or u.toString()])
luna.QDesktopServices = Svc; luna.show_in_folder = lambda p: LOG.append(["folder", p.replace("\\", "/")]); luna.show_qr = lambda p, u: LOG.append(["qr", u]); luna.make_default_browser = lambda: LOG.append(["domyślna"])
luna.gen_password = lambda n=20: ("Ab3$" * 20)[:n]; luna.has_battery = lambda: C["battery"]; luna.is_default_browser = lambda: C["default"]; luna.restart_luna = lambda b: LOG.append(["restart"])
luna.proc_memory = lambda p: None if p == 102 else 300 * 2 ** 20 if p == os.getpid() else p * 2 ** 20 + 5; luna.child_pids = lambda p: [101, 201, 202]
class Sync:
    def enabled(s): return C["sync"]
    def touch(s, n): LOG.append(["sync", n]) if n == 0 else None
    def __getattr__(s, n): raise AttributeError(n)
luna.SYNC[:] = [Sync()]; luna.sync_touch = lambda *a: None
def http(url, cb, headers=None, timeout=12000, raw=False):
    LOG.append(["http", url])
    if HTTP[0] == "blad": return cb(None, "blad", 0)
    x = hashlib.sha1(b"password").hexdigest().upper(); cb((("0" * 35 + ":5\r\n") + (f"{x[5:]}:12345678\r\n" if HTTP[0] == "wyciek" and url.endswith(x[:5]) else "")).encode(), None, 200)
store.http = http; store.fetch_icon = lambda *a, **k: None
class Strona:
    def __init__(s, u): s.u = u
    def url(s): return QUrl(s.u)
class Wid:
    def __init__(s, p): s.p = p
    def page(s): return s
    def renderProcessPid(s): return s.p
class Karta(QWidget):
    def __init__(s, b, d):
        super().__init__(b); s.d = d; s.title_text, s.asleep, s.pending, s.sides, s.ws, s.container = d["title"], d["asleep"], d["pending"], d["split"], d["ws"], d["container"]; s.icon = None; s.main = Strona(d["url"]) if d["url"] else None
        if d["icon"]: pm = QPixmap(64, 64); pm.fill(QColor(d["icon"])); s.icon = QIcon(pm)
    def views(s): return [Wid(p) for p in s.d["pids"]]
    def audible(s): return s.d["audible"]
    def _frame_margins(s): LOG.append(["ramki"]) if LOG[-1:] != [["ramki"]] else None
    def go(s, u): LOG.append(["go", u])
L = lambda n: lambda *a: LOG.append([n, *a])
class Okno(QWidget):
    week_blocked = Browser.week_blocked; _mb = staticmethod(Browser._mb)
    def __init__(s, n):
        super().__init__(); s.n = n; s.store = store; s.primary = n == 0; s.karty = []; s.nr = 0; s.ws = "Główna"; s.notice = NoticeBar(); QVBoxLayout(s).addWidget(s.notice); s.host = s; s.bgframe = s; s.webapps = s
        for k in ("open_url_new_tab", "open_settings", "show_welcome", "set_compact", "set_dark_except", "shield_allow", "tabs_changed"): setattr(s, k, L(k))
    def repaint_all(s): LOG.append(["panele", s.n])
    def _recompute(s): LOG.append(["tło", s.n]); luna.BG.key = None
    def build_picks(s): LOG.append(["build_picks"])
    def session_data(s): return {"tabs": [1, "ż"]}
    def all_tabs(s): return list(s.karty)
    def cur(s): return s.karty[s.nr] if s.nr < len(s.karty) else None
    def nk(s, t): return s.karty.index(t)
    def activate(s, t): s.nr = s.nk(t); LOG.append(["activate", s.n, s.nr])
    def sleep_now(s, t): t.asleep = True; LOG.append(["sleep", s.n, s.nk(t)])
    def close_tab(s, t): LOG.append(["close", s.n, s.nk(t)]); s.karty.remove(t); t.setParent(None); t.deleteLater()
    def reopen_in(s, t, c): t.container = c; LOG.append(["reopen", s.n, s.nk(t), c])
    def workspaces(s): return list(store.settings.get("workspaces", ["Główna"]))
    def switch_ws(s, w): s.ws = w; LOG.append(["ws", w])
    def new_ws(s): store.settings.setdefault("workspaces", ["Główna"]).append("Nowa"); LOG.append(["new_ws"])
    def rename_ws(s): LOG.append(["rename_ws"])
    def delete_ws(s): LOG.append(["delete_ws"])
    def containers(s): return store.settings.setdefault("containers", [])
    def new_container(s): s.containers().append({"id": "n", "name": "Nowy", "color": "#88ff88"}); LOG.append(["new_container"])
luna.Browser = Okno; B0, B1 = Okno(0), Okno(1); luna.browser_windows = lambda: [B0, B1] if C["tabs2"] else [B0]
B0.setGeometry(100, 50, 1100, 700); B0.show()
def pump(n=4):
    for _ in range(n): app.processEvents()
def wait(ms):
    e = time.monotonic() + ms / 1000
    while time.monotonic() < e: app.processEvents(); time.sleep(.001)
def elements(w):
    v = []
    for c in w.findChildren(QWidget):
        if not c.isVisible() or c.objectName().startswith("qt_") or c.metaObject().className() == "QLineEditIconButton": continue
        p = c.mapTo(w, QPoint(0, 0))
        for k, T, f in (("L", QLabel, lambda: c.text()), ("B", QAbstractButton, lambda: c.text()), ("E", QLineEdit, lambda: c.text()), ("C", QComboBox, lambda: c.currentText()), ("S", QSlider, lambda: str(c.value())), ("R", QScrollBar, lambda: f"{c.value()}/{c.maximum()}"), ("W", QListWidget, str), ("T", QTreeWidget, str), ("P", QPlainTextEdit, lambda: c.toPlainText())):
            if isinstance(c, T): v.append((p.y(), p.x(), k, f(), c)); break
    return sorted(v, key=lambda e: (e[0], e[1], e[2], e[3].encode("utf-16-be")))
def dump(w):
    o = []
    for y, x, k, t, c in elements(w):
        r = [k, c.objectName(), t, c.toolTip(), c.isEnabled(), x, y, c.width(), c.height()]
        if k == "B": r.append(c.isChecked())
        if k == "E": r += [c.placeholderText(), c.echoMode().value]
        if k == "W": r += [c.currentRow()] + [[c.item(i).text(), c.item(i).toolTip(), c.item(i).isSelected()] for i in range(c.count())]
        if k == "T": r += [c.indexOfTopLevelItem(c.currentItem())] + [[c.topLevelItem(i).text(j) for j in range(3)] for i in range(c.topLevelItemCount())]
        o.append(r)
    return [w.windowTitle(), w.width(), w.height(), o]
def pick(w, k, t, n):
    v = [e[4] for e in elements(w) if e[2] == k and (not t or t in (e[3], e[4].toolTip()) or (k == "E" and e[4].placeholderText() == t))]
    return v[n] if n < len(v) else None
def reveal(c):
    p = c.parentWidget()
    while p is not None:
        if isinstance(p, QScrollArea): p.ensureWidgetVisible(c); pump(1); return
        p = p.parentWidget()
MOD = {"": Qt.KeyboardModifier.NoModifier, "ctrl": Qt.KeyboardModifier.ControlModifier}
def mysz(w, p, typ=1, m=""): QTest.mouseMove(w.window().windowHandle(), w.mapTo(w.window(), p)); pump(1); (QTest.mouseClick if typ == 1 else QTest.mouseDClick)(w.window().windowHandle(), Qt.MouseButton.LeftButton, MOD[m], w.mapTo(w.window(), p))
def opis(d):
    if isinstance(d, QInputDialog): return f"input|{d.windowTitle()}|{d.labelText()}|{d.textValue()}|{d.textEchoMode().value}"
    if isinstance(d, QMessageBox): return f"message|{d.windowTitle()}|{d.text()}|{d.icon().value}"
    if isinstance(d, QFileDialog): return f"file|{d.windowTitle()}|{d.directory().dirName()}|{(d.selectedFiles() or [''])[0].split('/')[-1]}|{';'.join(d.nameFilters())}|{d.acceptMode().value}"
    if isinstance(d, QMenu): return "menu|" + "|".join("-" if a.isSeparator() else a.text() for a in d.actions())
    return "okno|" + d.windowTitle()
def odpowiedz(d, ok, s):
    if isinstance(d, QInputDialog): (d.setTextValue(s), d.accept()) if ok else d.reject()
    elif isinstance(d, QMessageBox): (d.button(QMessageBox.StandardButton.Yes if ok else QMessageBox.StandardButton.No) or d.button(QMessageBox.StandardButton.Ok)).click()
    elif isinstance(d, QFileDialog):
        if ok: d.findChild(QLineEdit, "fileNameEdit").setText(QDir.toNativeSeparators(s)); d.accept()
        else: d.reject()
    elif isinstance(d, QMenu):
        for a in d.actions():
            if ok and a.text() == s: d.setActiveAction(a); QTest.keyPress(d.windowHandle(), Qt.Key.Key_Return); return
        d.close()
    else: d.reject()
CEL = [None]; ODP = []; GEN = [0]
def czekaj_na_okno(g):
    def f():
        if g != GEN[0]: return
        d = QApplication.activePopupWidget() or QApplication.activeModalWidget()
        if d is None or d in CEL: return czekaj_na_okno(g)
        LOG.append(["okienko", opis(d)]); a = ODP.pop(0) if ODP else None; czekaj_na_okno(g)
        if a is None: LOG.append(["bez odpowiedzi"]); odpowiedz(d, False, "")
        elif a and isinstance(a[0], list):
            CEL.append(d); LOG.append(["ui", dump(d)])
            for s in a: krok(s, True)
            CEL.pop()
            if d.isVisible(): LOG.append(["nadal otwarte"]); d.reject()
        else: odpowiedz(d, a[0] != "nie", G(a[1]) if len(a) > 1 else "")
    QTimer.singleShot(15, f)
def dl(l): DM.items[:] = [Req(*x) for x in l]
def reset(c):
    global C; zamknij(); C = json.loads(json.dumps(D["cfg"][c])); luna.FROZEN[0] = False; store._save_timer.stop()
    store.settings.clear(); store.settings.update(C["settings"]); store.items[:] = C["items"]; store.recent = C["recent"]; store.history = C["history"]; luna.CURRENT[0] = C["settings"].get("engine", "Brave"); luna.GLASS_ALPHA[0] = C["settings"].get("glass", 168)
    Bookmarks._items = C["bookmarks"]; VA.data = C["vault"]; Highlights._data = C.get("highlights", {}); ReadLater.get().items = C.get("readlater", []); PER[:] = [FP(*x) for x in C["perms"]]; dl(C["dl"])
    luna.SHIELD[:] = [SH] if C["shield"] else []; SH.total = C["settings"].get("shield_total", 0); SH.by_domain = C["dom"]; SH.reload(True); luna._CONTAINER_PROFILES.clear(); luna._CONTAINER_PROFILES["k2"] = Prof("k2")
    for b, k in ((B0, "tabs"), (B1, "tabs2")):
        for t in b.karty: t.setParent(None); t.deleteLater()
        b.karty = [Karta(b, x) for x in C[k]]; b.nr = C["cur"] if b is B0 else 0; b.ws = "Główna"; b.notice.hide()
    store.save_settings(); store.save(); Bookmarks.save(); VA.save(); luna.SECRET_CLIP[0] = ""; QGuiApplication.clipboard().setText("poprzednio"); pump(); LOG.clear()
def zamknij():
    d = CEL[0]; CEL[0] = None
    if d is not None and not sip.isdeleted(d):
        d.done(0) if d.isVisible() else None
        d.deleteLater(); pump()
def otworz(n):
    zamknij(); w = {"settings": lambda: SettingsDialog(store, B0, B0), "backup": lambda: BackupDialog(B0), "bookmarks": lambda: BookmarksDialog(B0), "import": lambda: ImportDialog(B0), "history": lambda: HistoryDialog(B0), "report": lambda: PrivacyReportDialog(B0), "downloads": lambda: DownloadsDialog(B0), "tasks": lambda: TaskManager(B0), "clear": lambda: ClearDataDialog(B0), "keychain": lambda: luna.KeychainDialog(B0),
        "news": lambda: WhatsNewDialog(B0, luna.parse_changes(D["news"]), "Wersja z 2 stycznia"), "news0": lambda: WhatsNewDialog(B0, []), "wizard": lambda: WelcomeWizard(B0), "tour": lambda: LunaTour(B0)}[n]()
    CEL[0] = w; w.show(); w.activateWindow(); pump()
def zapisz(n, w): (w.grab() if isinstance(w, QWidget) else w).save(os.path.join(out, n + ".png"), "PNG")
def pliki():
    r = {}
    for f in sorted(os.listdir(HOME_)):
        if re.fullmatch(r"\.luna\w*\.json", f): r[f] = open(os.path.join(HOME_, f), encoding="utf-8", newline="").read()
    v = Path(VA.PATH); r["sejf"] = json.loads(luna._dpapi(v.read_bytes(), False)) if v.exists() else None
    return r
def krok(s, w_oknie=False):
    k, *a = s; T = CEL[-1]; ODP_ = None
    def z_oknami(l, f):
        stare = ODP[:]; ODP[:] = l; GEN[0] += 1; czekaj_na_okno(GEN[0]); f(); pump()
        if ODP: LOG.append(["nieużyte odpowiedzi", len(ODP)])
        ODP[:] = stare; GEN[0] += 1
        if w_oknie: czekaj_na_okno(GEN[0])
    if len(CEL) == 1 and k == "shot": QCoreApplication.sendPostedEvents(None, QEvent.Type.DeferredDelete.value)
    if k in ("row", "dbl", "type", "set", "combo", "slider", "ctx"):   # numeracja elementów zawsze od góry strony
        for x in T.findChildren(QScrollArea):
            if x.isVisible(): x.verticalScrollBar().setValue(0); break
    if k == "reset": reset(a[0])
    elif k == "open": otworz(a[0])
    elif k == "close": zamknij()
    elif k == "page": T.show_page(a[0]); pump()
    elif k == "size": T.resize(*a); pump()
    elif k == "shot":   # podświetlenie przycisku pod myszą zależy od historii zdarzeń Qt, więc na obrazach jest zgaszone
        if any(x.metaObject().className() == "QLineEditIconButton" for x in T.findChildren(QAbstractButton)): wait(300)   # krzyżyk w polu pojawia się i znika płynnie
        for x in T.findChildren(QAbstractButton): x.setAttribute(Qt.WidgetAttribute.WA_UnderMouse, False); x.update()
        zapisz(a[0], T)
    elif k == "scroll":
        for x in T.findChildren(QScrollArea):
            if x.isVisible(): b = x.verticalScrollBar(); b.setValue(int(a[0] * b.maximum() + .5)); break
        pump()
    elif k in ("click", "los"):
        if k == "click": c = pick(T, a[0], a[1], a[2])
        else:
            v = [e for e in elements(T) if e[2] == a[0] and e[3] not in a[2] and e[4].toolTip() not in a[2] and not ("CLOSE" in a[2] and not e[3] and not e[4].toolTip() and not e[4].objectName())]; c = v[a[1] % len(v)][4]; LOG.append(["los", c.text(), c.toolTip()])
        if c is None: LOG.append(["brak", a[1]])
        else: assert "domyślną" not in c.text(); reveal(c); p = QPoint(10, c.height() // 2); z_oknami([x for x in a[3]] if k == "click" else [], lambda: mysz(c, p))
    elif k == "type":
        c = pick(T, a[0], "", a[1]); c.setFocus(); (c.insert if a[0] == "E" else c.insertPlainText)(a[2]); pump()
    elif k == "set": c = pick(T, a[0], "", a[1]); c.setFocus(); c.setText(a[2]); pump()
    elif k in ("combo", "slider"):
        c = pick(T, "C" if k == "combo" else "S", "", a[0])
        if c is not None: (c.setCurrentIndex if k == "combo" else c.setValue)(a[1]); pump()
    elif k in ("row", "dbl"):
        l = pick(T, "W", "", a[0]); l.scrollToItem(l.item(a[1])) if l.item(a[1]) else None; reveal(l); pump()
        if l.item(a[1]) is None: LOG.append(["brak wiersza"])
        else: p = l.visualItemRect(l.item(a[1])).center(); z_oknami([], lambda: mysz(l.viewport(), p, 1 if k == "row" else 2, a[2] if len(a) > 2 else ""))
    elif k == "trow": t = pick(T, "T", "", a[0]); t.setCurrentItem(t.topLevelItem(a[1])) if t.topLevelItem(a[1]) else None; pump()
    elif k == "ctx": l = pick(T, "W", "", a[0]); l.scrollToItem(l.item(a[1])); pump(); p = l.visualItemRect(l.item(a[1])).center(); z_oknami(a[2], lambda: l.customContextMenuRequested.emit(p))
    elif k == "key": z_oknami([], lambda: QTest.keyClick(T.windowHandle(), getattr(Qt.Key, "Key_" + a[0]), MOD[a[2] if len(a) > 2 else ""]))
    elif k == "wait": wait(a[0])
    elif k == "prog": T._fade.stop(); T.art._tw.stop(); T.eff.setOpacity(1.0); T.art.k = a[0]; T.art.update(); pump()
    elif k == "anim_on": store.settings["features"]["animations"] = True
    elif k == "anim": LOG.append(["trwa", None if T is None else T._fade.running(), None if T is None else T.art._tw.running()])
    elif k == "http": HTTP[0] = a[0]
    elif k == "dl": dl(a[0]); DM.changed.emit(); pump()
    elif k == "sig": SH.status_changed.emit(); pump()
    elif k == "clip": m = QGuiApplication.clipboard(); LOG.append(["schowek", m.text(), luna.SECRET_CLIP[0]])
    elif k == "exists": LOG.append(["istnieje", os.path.exists(os.path.join(HOME_, a[0]))])
    elif k == "dec": x = luna.backup_decrypt(open(os.path.join(HOME_, a[0]), "rb").read(), a[1]); x["created"] = len(x["created"]); LOG.append(["kopia", x])
    elif k == "read": LOG.append(["plik", open(os.path.join(HOME_, a[0]), encoding="utf-8", newline="").read().replace("\r\n", "\n")])
    elif k == "notice": c = pick(B0, "B", a[0], 0); c.click() if c else LOG.append(["brak"])
    elif k == "files": LOG.append(["pliki", pliki()])
    elif k == "flush": wait(700); LOG.append(["pliki", pliki()])
    elif k == "icons":
        for i, n in enumerate(["", "Praca", "żona", "ß", "日"]): zapisz(f"profil_{i}", luna.profile_icon(n).pixmap(64, 64))
    else: raise ValueError(k)
STARE = {}
def stan():
    if len(CEL) == 1: QCoreApplication.sendPostedEvents(None, QEvent.Type.DeferredDelete.value)   # w programie robi to główna pętla zdarzeń
    T = CEL[0]; T = T if T is not None and not sip.isdeleted(T) and T.isVisible() else None; r = {"log": list(LOG)}; LOG.clear()
    x = {"ui": dump(T) if T is not None else None, "set": store.settings, "items": store.items, "recent": store.recent, "hist": store.history, "bm": Bookmarks.items(), "sejf": VA.data, "nb": [B0.notice.isVisible(), B0.notice.text.text(), [B0.notice.btns.itemAt(i).widget().text() for i in range(B0.notice.btns.count())]]}
    for k, v in x.items():
        j = json.dumps(v, ensure_ascii=False)
        if STARE.get(k) != j: r[k] = json.loads(j)
        STARE[k] = j
    return r
R = {}; n0 = time.monotonic()
import traceback
def wyjatek(*e): traceback.print_exception(*e); LOG.append(["wyjątek", str(e[1])])
sys.excepthook = wyjatek
for n, ss in D["seqs"].items():
    if tylko and not n.startswith(tuple(tylko)): continue
    B0.activateWindow(); STARE.clear(); r = []
    for i, s in enumerate(ss):
        try: krok(s)
        except Exception as e: print(f"python: {n}[{i}] {s}: {e!r}"); LOG.append(["wyjątek", repr(e)])
        r.append([s, stan()])
    R[n] = r; zamknij()
json.dump({"style": full_style()}, open(os.path.join(out, "info.json"), "w", encoding="utf-8")); json.dump(R, open(os.path.join(out, "kroki.json"), "w", encoding="utf-8"), ensure_ascii=False)
print("python: gotowe", len(R), round(time.monotonic() - n0, 1), "s", flush=True); os._exit(0)
