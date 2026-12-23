# Całe okno Luny (luna.py): kroki z pliku, po każdym stan i obraz.   python okno.py KROKI.json KATALOG_WYNIKÓW PORT      (to samo robi examples/okno.rs)
import json, os, re, sys, time
if sys.argv[1] == "agent": AG = json.load(open(sys.argv[2], encoding="utf-8")); plik, out, PORT = "", AG.get("out", "."), AG.get("port", "") or "{P}"   # sterowanie liniami JSON (zlozone.py), jak examples/agent/mod.rs
else: AG = None; plik, out, PORT = sys.argv[1:4]
os.makedirs(out, exist_ok=True); sys.argv = ["luna.py"]
assert "Temp" in os.path.expanduser("~"), "tylko tymczasowy katalog domowy"; assert os.environ.get("USERNAME", "").startswith("test"), "USERNAME=test… – osobny kanał, nie ten z otwartej Luny"
sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
D = json.load(open(plik, encoding="utf-8")) if plik else {}
import luna
if AG is not None:   # połączone urządzenia tylko na 127.0.0.1, bez pytania zapory i bez rozgłaszania
    import luna_link
    PyLink = luna_link.Link
    class Local(luna_link.ThreadingHTTPServer):
        def __init__(self, addr, h): super().__init__(("127.0.0.1", addr[1]), h)
    luna_link.ThreadingHTTPServer = Local
    def nowe(path, h=None, name="", dev_type="desktop", **_): return PyLink(path, h, name=AG.get("name") or "Komputer testowy", dev_type=dev_type, port=0, discovery=False)
    nowe.parse_pair_uri = PyLink.parse_pair_uri; luna_link.Link = nowe
    if AG.get("files"): luna.LinkManager.files_dir = lambda self: AG["files"]
from PyQt6 import sip
from luna import *
from PyQt6.QtGui import QKeyEvent, QMouseEvent, QContextMenuEvent, QShortcut, QKeySequence
from PyQt6.QtCore import QCoreApplication
from PyQt6.QtNetwork import QNetworkProxy
from PyQt6.QtWidgets import QListWidget, QTextEdit
os.environ["QTWEBENGINE_CHROMIUM_FLAGS"] = os.environ.get("LUNA_TEST_FLAGS", "")
app = QApplication(sys.argv); app.setCursorFlashTime(0); QNetworkProxy.setApplicationProxy(QNetworkProxy(QNetworkProxy.ProxyType.HttpProxy, "127.0.0.1", 9)); lock = profile_lock(luna.PROFILE); assert lock.tryLock(1000)
luna.install_error_guard(); luna.install_crash_log(); luna.migrate_old_data(); luna.load_local_fonts(); app.setApplicationName("Luna"); app.setWindowIcon(app_icon()); app.setStyleSheet(luna.full_style())
_ini = luna.WebView.__init__   # Qt 6.11 wywraca program przy icon() uwolnionej strony (w Lunie: Ctrl+Shift+T) – ikona z ostatniego iconChanged, jak w Rust
def _nowy(self, *a, **k): _ini(self, *a, **k); self._ik = QIcon(); self.iconChanged.connect(lambda i, s=self: setattr(s, "_ik", QIcon(i)))
luna.WebView.__init__ = _nowy; luna.WebView.icon = lambda self: self._ik
w = Browser(); w.setAttribute(Qt.WidgetAttribute.WA_DeleteOnClose, True); w.show(); srv = luna.listen_for_instances(app, w); OKNA = [w]
log = open(os.path.join(out, "stan.txt"), "w", encoding="utf-8"); NR = 0; ODP = []; ZAP = []; OST = [None, 0]
def bez(s): return s.replace(PORT, "{P}") if isinstance(s, str) else s
def url(s): return s.replace("{P}", PORT)
def qclass(o):
    m = o.metaObject()
    while m and not (m.className()[0] == "Q" and "A" <= m.className()[1] <= "Z"): m = m.superClass()
    return m.className() if m else ""
def tree(r):
    a = []
    for x in r.findChildren(QWidget):
        if not x.isVisibleTo(r) or x.window() is not r: continue
        p = x.mapTo(r, QPoint(0, 0)); t = ""; c = None
        if isinstance(x, QLabel): t = x.text()
        elif isinstance(x, QAbstractButton): t = x.text(); c = x.isChecked() if x.isCheckable() else None
        elif isinstance(x, QLineEdit): t = x.text() + "|" + x.placeholderText()
        elif isinstance(x, QComboBox): t = x.currentText()
        elif isinstance(x, QTabBar): t = "".join(f"[{x.tabText(i)}{'' if x.isTabVisible(i) else ' (ukryta)'} {x.tabToolTip(i)} {x.tabRect(i).x()},{x.tabRect(i).width()}]" for i in range(x.count()))
        a.append([qclass(x), x.objectName(), p.x(), p.y(), x.width(), x.height(), t, x.toolTip(), x.isEnabled(), c])
    return a
def opis(m):
    a = []
    for x in m.actions():
        if x.isSeparator(): a.append("-"); continue
        o = {"t": x.text(), "e": x.isEnabled()}
        if not x.shortcut().isEmpty(): o["k"] = x.shortcut().toString()
        if x.isCheckable(): o["c"] = x.isChecked()
        if x.menu(): o["m"] = opis(x.menu())
        if isinstance(x, QWidgetAction) and x.defaultWidget():
            d = x.defaultWidget(); b = [l.text() for l in d.findChildren(QLabel)]
            for t in d.findChildren(QToolButton):
                q = {"t": t.text(), "tip": t.toolTip(), "e": t.isEnabled()}
                if t.isCheckable(): q["c"] = t.isChecked()
                if t.menu(): q["m"] = opis(t.menu())
                b.append(q)
            o["w"] = b
        a.append(o)
    return a
def wybierz(top, p):
    c = top
    for i, s in enumerate(p):
        f = next((a for a in c.actions() if s and a.text().startswith(s)), None)
        if f is None:
            b = next((b for a in c.actions() if isinstance(a, QWidgetAction) and a.defaultWidget() for b in a.defaultWidget().findChildren(QToolButton) if b.text().startswith(s) or b.toolTip().startswith(s)), None)
            if b is None: return False
            if b.menu() and i + 1 < len(p): c = b.menu(); c.aboutToShow.emit(); continue
            b.click(); return True
        if f.menu() and i + 1 < len(p): c = f.menu(); c.aboutToShow.emit()
        elif c is top: top.setActiveAction(f); QCoreApplication.sendEvent(top, QKeyEvent(QEvent.Type.KeyPress, Qt.Key.Key_Return, Qt.KeyboardModifier.NoModifier)); return True
        else: top.close(); f.trigger(); return True
    return False
def nacisnij(r, t):
    for b in sorted(r.findChildren(QAbstractButton), key=lambda b: b.text() != t):   # najpierw cały napis
        if b.isVisibleTo(r) and (b.toolTip().startswith(t) or b.text().startswith(t)) and b.isEnabled():
            if isinstance(b, QToolButton) and b.menu() and b.popupMode() == QToolButton.ToolButtonPopupMode.InstantPopup and b.toolTip() != "Menu Luny": b.showMenu()
            else: b.click()
            return True
    return False
def wpisz(r, t):
    for x in r.findChildren(QWidget):
        if x.isVisibleTo(r) and x.isEnabled():
            if isinstance(x, QLineEdit): x.setText(t); return True
            if isinstance(x, (QPlainTextEdit, QTextEdit)): x.setPlainText(t); return True
    return False
def zapisz(x, n): x.grab().save(os.path.join(out, f"{NR:03d}_{n}.png"), "PNG")
def pilnuj():   # menu i okna modalne: opis, obraz, wybór z listy odpowiedzi (domyślnie zamknięcie)
    x = app.activePopupWidget() or app.activeModalWidget()
    if x is None or not x.isVisible(): OST[:] = [None, 0]; return
    if OST[0] is not x: OST[:] = [x, 0]; return
    OST[1] += 1
    if OST[1] < 6: return
    staly(x); OST[1] = 0; o = ODP.pop(0) if ODP else ["zamknij"]; k = len(ZAP); menu = isinstance(x, QMenu)
    if o[0] != "cicho": ZAP.append(["menu", x.width(), x.height(), opis(x)] if menu else ["okno", x.windowTitle(), x.width(), x.height(), tree(x)]); zapisz(x, f"p{k}")
    QTimer.singleShot(0, lambda: odpowiedz(x, o))   # osobno: wybór może otworzyć następne okno, a zegar musi dalej działać
def odpowiedz(x, o):
    n = len(ZAP); ZAP.append([o, None]); r = None
    if o[0] == "wybierz": r = wybierz(x, o[1:])
    elif o[0] == "wpisz": r = wpisz(x, o[1])
    elif o[0] == "guzik": r = nacisnij(x, o[1])
    elif o[0] == "zaznacz": r = next((bool(l.setCurrentRow(i) or 1) for l in x.findChildren(QListWidget) if l.isVisibleTo(x) for i in range(l.count()) if o[1] in l.item(i).text()), False)
    elif o[0] == "sejf": luna.VAULT[0].data[o[1]] = json.loads(json.dumps(o[2]))   # podmiana listy jak przez synchronizację w tle
    elif o[0] == "zamknij": x.reject() if isinstance(x, QDialog) else x.close()
    if n < len(ZAP) and ZAP[n][0] is o: ZAP[n][1] = r
zegar = QTimer(); zegar.timeout.connect(pilnuj); zegar.start(25)
def tyk(): QCoreApplication.sendPostedEvents(None, QEvent.Type.DeferredDelete); app.processEvents(); time.sleep(.001)   # poza exec() Qt samo nie wykonuje deleteLater
def wait(ms):
    e = time.monotonic() + ms / 1000
    while time.monotonic() < e: tyk()
def spokoj():   # obraz dopiero w spoczynku: żadna animacja nie trwa od 150 ms (kolejne kafelki ruszają co 55 ms)
    e = time.monotonic() + 6; ost = time.monotonic()
    while time.monotonic() < e and time.monotonic() - ost < .15:
        if luna.FluidAnimation._hires > 0: ost = time.monotonic()
        tyk()
def listy_gotowe():   # listy filtrów: próba pobrania skończona, więc stan blokady jest ustalony
    p = time.monotonic()
    while time.monotonic() - p < 60 and (time.monotonic() - p < 2.5 or luna.SHIELD and luna.SHIELD[0].state): tyk()
STALE = lambda s: re.sub("dom_[a-z]{2}", "dom_xx", re.sub(r"\d+ MB", "0 MB", s))
def staly(r):   # zużycie pamięci i nazwa domu testowego zależą od przebiegu, więc zastępuje je stały tekst
    for l in r.findChildren(QLabel):
        if STALE(l.text()) != l.text(): l.setText(STALE(l.text()))
    for t in r.findChildren(QTreeWidget):
        for x in map(t.topLevelItem, range(t.topLevelItemCount())):
            for k in range(x.columnCount()):
                if STALE(x.text(k)) != x.text(k): x.setText(k, STALE(x.text(k)))
    QCoreApplication.sendPostedEvents(None, QEvent.Type.LayoutRequest)
def laduje(): return any(v.page().isLoading() for b in luna.browser_windows() if b.isVisible() for t in b.all_tabs() for v in t.views() if not t.asleep)
def gotowe(ms):
    wait(60); e = time.monotonic() + 12
    while time.monotonic() < e and (laduje() or app.activePopupWidget() or app.activeModalWidget() or ODP and time.monotonic() < e - 9): tyk()
    if ODP: ZAP.append(["niewykonane", ODP[:]]); ODP.clear()
    wait(ms)
def karta(t): return [t.title_text, t.ws, t.group, t.container, t.pinned, t.asleep, bez(t.pending), t.on_home(), bez(t.pending or (t.main.url().toString() if t.main is not None and not t.on_home() else "")), len(t.sides or []), t is w.cur(), [bez(v.url().toString()) for v in t.views()], t.icon is not None and not t.icon.isNull()]
BEZ_UST = ("link", "seen_head", "session", "sync")
def okna():
    global w
    OKNA[:] = [b for b in OKNA + [x for x in luna.browser_windows() if x not in OKNA] if not sip.isdeleted(b) and b.isVisible()]; w = OKNA[0] if w not in OKNA and OKNA else w
def stan():
    okna(); s = w.store.settings; r = {"tytuł": w.windowTitle(), "geo": list(w.geometry().getRect()), "okna": [[b.private, b.primary, len(b.all_tabs())] for b in OKNA], "ws": w.ws, "karty": [karta(t) for t in w.all_tabs()], "zamknięte": [[bez(c["url"]), c["title"], c["index"]] for c in w._closed],
         "ust": {k: s[k] for k in s if k not in BEZ_UST}, "sesja": w.session_data() if w.primary else None, "elementy": tree(w), "popupy": ZAP[:], "ostatnie": [[x.get("name"), bez(x.get("url"))] for x in w.store.recent], "kafelki": [[x.get("name"), bez(x.get("url"))] for x in w.store.items]}
    ZAP.clear(); return bez(json.dumps(r, ensure_ascii=False, sort_keys=True))
def T(i): return w.all_tabs()[i]
MT = {"d": QEvent.Type.MouseButtonPress, "u": QEvent.Type.MouseButtonRelease, "m": QEvent.Type.MouseMove, "2": QEvent.Type.MouseButtonDblClick}
def mysz(x, t, px, py, b=1, km=0):
    p = QPointF(px, py); g = QPointF(x.mapToGlobal(QPoint(0, 0))) + p; b = Qt.MouseButton(b); N = Qt.MouseButton.NoButton
    QCoreApplication.sendEvent(x, QMouseEvent(MT[t], p, g, N if t == "m" else b, N if t == "u" else b, Qt.KeyboardModifier(km)))
def cel(n): return {"okno": w, "bar": w.bar, "pasek": w._strip, "adres": w.address, "tło": w.bgframe, "plus": w.plus_btn}[n]
KARTY = {"idz": 1, "karta": 1, "zamknij": 1, "przypnij": 1, "uspij": 1, "upusc": 2, "na_strone": 2, "z_boku": 2, "na_logo": 1, "na_przestrzen": 1, "przesun": 2}   # ile pierwszych argumentów to numery kart
def bez2(): u = w.web().url(); return f"{u.scheme()}://{u.authority()}"
def krok(s):
    k, *a = s
    if any(i >= len(w.all_tabs()) for i in a[:KARTY.get(k, 0)]): ZAP.append("brak karty"); return
    if k == "skrot": ZAP.append(["skrót", next((bool(x.activated.emit() or 1) for x in w.findChildren(QShortcut) if x.isEnabled() and x.key() == QKeySequence(a[0])), False)])
    elif k == "guzik": ZAP.append(["guzik", nacisnij(w, a[0])])
    elif k == "adres": w.address.setText(url(a[0])); w.address.setModified(True); w.address.returnPressed.emit()
    elif k == "idz": T(a[0]).go(url(a[1]))
    elif k == "nowa": w.new_tab(lazy_url=url(a[0]), **{x: url(y) if isinstance(y, str) else y for x, y in (a[1] if len(a) > 1 else {}).items()})
    elif k == "karta": w.activate(T(a[0]))
    elif k == "zamknij": w.close_tab(T(a[0]))
    elif k == "przypnij": w.pin_tab(T(a[0]), a[1])
    elif k == "uspij": w.sleep_now(T(a[0]))
    elif k == "przesun": w.bar.moveTab(a[0], a[1])
    elif k == "przestrzen": w.switch_ws(a[0])
    elif k == "usun_przestrzen": w.delete_ws()
    elif k == "pek": w.show_keychain()
    elif k == "menu_karty": r = w.bar.tabRect(a[0]).center(); w.bar.customContextMenuRequested.emit(r)
    elif k == "menu_plus": w.plus_btn.customContextMenuRequested.emit(QPoint(3, 3))
    elif k == "menu_strony": d = {"link": "", "sel": "", "media_url": "", "image": False, "video": False, "edit": False, "miss": "", "sugg": [], "pt": (50, 60)}; d.update(a[0]); w.web() and luna_menu(d, a[1] if len(a) > 1 else "")
    elif k == "funkcja": w.store.settings.setdefault("features", {})[a[0]] = a[1]; w.store.features_changed.emit()
    elif k == "ustaw": w.store.settings[a[0]] = a[1]
    elif k == "paleta": w.palette_go(a[0])
    elif k == "ustawienia": w.open_settings(a[0])
    elif k == "upusc": w.split_drop(T(a[0]), T(a[1]), a[2], a[3])
    elif k == "na_strone": w.drop_tab_on_view(T(a[0]).main, T(a[1]))
    elif k == "z_boku": w.split_with_tab(T(a[0]), T(a[1]))
    elif k == "wyciagnij": w.bar.drag_out.emit(a[0])
    elif k == "na_logo": w._drop_tab_later(str(id(T(a[0]))).encode())
    elif k == "na_przestrzen": w._drop_tab_on_ws(str(id(T(a[0]))).encode())
    elif k == "mysz": x = cel(a[0]); [mysz(x, t, a[2], a[3], *a[4:]) for t in a[1]]
    elif k == "rozmiar": w.resize(*a)
    elif k == "przelacz_okno": okna_przelacz(a[0])
    elif k == "zamknij_okno": okna(); len(OKNA) > 1 and w.close()   # ostatnie okno kończy program
    elif k == "link": w.open_url_new_tab(url(a[0]), *(a[1:]))
    elif k == "ai": w.ai_ask(*a)
    elif k == "skroty": ZAP.append(sorted(f"{x.key().toString()}{'' if x.isEnabled() else ' (wył.)'} {x.context().value}" for x in w.findChildren(QShortcut)))
    elif k == "formularz": w.on_form(w.web(), {**a[0], "origin": bez2()})
    elif k == "js": w.web().page().runJavaScript(a[0])
    elif k == "czekaj": wait(a[0])
    elif k == "paleta_lista": ZAP.append([[bez(str(z)) for z in e[1:3]] for e in w.palette_commands()])
    else: raise SystemExit(f"nieznany krok {k}")
def luna_menu(d, hl):
    v = w.web(); w.page_context_menu(v, d, hl, w.mapToGlobal(QPoint(300, 200)))
def okna_przelacz(i):
    global w
    okna(); w = OKNA[i % len(OKNA)]
def wyslij(d): sys.stdout.buffer.write((json.dumps(d, ensure_ascii=False) + "\n").encode()); sys.stdout.buffer.flush()
CZEKA = object()
def klawisz(x, c):
    k, t = {"\t": (Qt.Key.Key_Tab, "\t"), "\n": (Qt.Key.Key_Return, "\r"), "\b": (Qt.Key.Key_Backspace, "\b")}.get(c) or (ord(c.upper()[0]), c)
    for e in (QEvent.Type.ShortcutOverride, QEvent.Type.KeyPress, QEvent.Type.KeyRelease): QCoreApplication.sendEvent(x, QKeyEvent(e, int(k), Qt.KeyboardModifier.ShiftModifier if c.isupper() else Qt.KeyboardModifier.NoModifier, t))
def cmd(c):
    k, a, i = c["c"], c.get("a") or [], c["id"]
    if k == "koniec":
        def zamknij(): okna(); [b.close() for b in OKNA if not b.primary]; [b.close() for b in luna.browser_windows() if b.isVisible()]
        QTimer.singleShot(0, zamknij); return
    okna(); st = w.store.settings; lm = luna.link_manager(w.store)
    if k == "krok":
        s = a[0]; o = s[-1] if isinstance(s[-1], dict) and "odp" in s[-1] else {}; s = s[:-1] if o else s; ODP[:] = [list(x) for x in o.get("odp", [])]; krok(s); r = ZAP[:]; ZAP.clear(); return r
    if k == "stan": return json.loads(stan())
    if k == "laduje": return bool(laduje() or app.activePopupWidget() or app.activeModalWidget())
    if k == "animacje": return luna.FluidAnimation._hires
    if k == "procesy": return sorted({v.page().renderProcessPid() for b in OKNA for t in b.all_tabs() if not t.asleep for v in t.views()} - {0})
    if k == "zwroc": w.web().page().runJavaScript(a[0], lambda r: wyslij({"id": i, "r": r})); return CZEKA
    if k == "pisz": v = w.web(); x = v.focusProxy(); v.setFocus(); [klawisz(x, z) for z in a[0]]; return
    if k == "klik": v = w.web(); x = v.focusProxy(); v.setFocus(); [mysz(x, t, *a) for t in "mdu"]; return
    if k == "licz": QCoreApplication.sendPostedEvents(None, QEvent.Type.DeferredDelete); return {"widzety": len(app.allWidgets()), "obiekty": sum(len(b.findChildren(QObject)) for b in OKNA) + len(app.findChildren(QObject)), "okna": len(luna.browser_windows()), "karty": len(w.all_tabs())}
    if k == "plik":
        try: return json.loads((luna.HOME / a[0]).read_text(encoding="utf-8"))
        except (OSError, ValueError): return None
    if k == "kontenery": return [[t.container for t in b.all_tabs()] for b in OKNA]
    if k == "sejf": return luna.VAULT[0].data
    if k == "sejf_plik": return luna.Vault().data
    if k == "zapisz": st[a[0]] = a[1]; w.store.save_settings(); return
    if k == "kafelki": w.store.items = a[0]; w.store.save(); return
    if k == "zakladki": Bookmarks._items = a[0]; Bookmarks.save(); return
    if k == "sejf_ustaw": luna.VAULT[0].data[a[0]] = a[1]; luna.VAULT[0].save(); return
    if k == "dane": return {"kafelki": w.store.items, "zakladki": Bookmarks.items(), "zakreslenia": Highlights.data(), "czytaj": ReadLater.get().items, "ostatnie": w.store.recent, "polaczone": [[x[0], x[2]] for x in lm.other_tabs()]}
    if k == "pasek": n = w.notice; return {"text": n.text.text(), "visible": n.isVisible(), "buttons": [n.btns.itemAt(j).widget().text() for j in range(n.btns.count())]}
    if k == "pobrane": return [[r.downloadFileName(), r.state().value, r.receivedBytes(), r.totalBytes()] for r in luna.DOWNLOADS[0].items]
    if k == "schowek": c = QGuiApplication.clipboard(); a and c.setText(a[0]); return c.text()
    if k == "polacz": ok = lm.start(); l = lm.link; return {"ok": ok, "error": lm.error, "port": l and l.port, "id": l and l.id, "fp": l and l.fp}
    if k == "kod": return PyLink.parse_pair_uri(lm.link.pair_uri())["code"]
    if k == "zgoda": luna.link_cfg(w.store)["feat"][a[0]] = bool(a[1]); w.store.save_soon(); lm._refresh_tabs(); return
    if k == "paruj":
        import threading
        def run():
            try: wyslij({"id": i, "r": lm.link.pair_with(*a)["id"]})
            except Exception as e: wyslij({"id": i, "r": f"BŁĄD {e}"})
        threading.Thread(target=run, daemon=True).start(); return CZEKA
    if k == "widac": lm.link.saw(*a); return
    if k == "sparowane": return list(lm.peers())
    if k == "wyslij_adres": lm.send_url(*a); return
    if k == "synchronizuj": lm.sync_all(); return
    if k == "wyslij_pliki": lm.send_files(a[0], a[1]); return
    return "nieznane polecenie " + k
if AG is not None:
    import threading, traceback
    class Most(QObject):
        linia = pyqtSignal(str)
        def odbierz(self, l):
            c = json.loads(l)
            try: r = cmd(c)
            except Exception as e: traceback.print_exc(); r = f"WYJĄTEK {e!r}"
            if r is not CZEKA: wyslij({"id": c["id"], "r": r})
    m = Most(); m.linia.connect(m.odbierz)
    if AG.get("bez_pilnowania"): zegar.stop()
    def czytaj():
        for l in sys.stdin.buffer: m.linia.emit(l.decode())
        os._exit(7)   # koniec wejścia = program sterujący zniknął
    threading.Thread(target=czytaj, daemon=True).start(); wyslij({"gotowe": True}); app.exec(); os._exit(0)
listy_gotowe(); gotowe(1500); czas = time.monotonic()
for s in [["start"]] + D["kroki"]:
    o = s[-1] if isinstance(s[-1], dict) and "odp" in s[-1] else {}; s = s[:-1] if o else s; ODP[:] = [list(x) for x in o.get("odp", [])]
    try:
        if s[0] != "start": krok(s)
    except Exception as e: ZAP.append(["wyjątek", type(e).__name__, str(e)]); print("krok", NR, s, repr(e), flush=True)
    if not luna.browser_windows(): break
    gotowe(o.get("ms", D.get("ms", 450))); spokoj(); log.write(json.dumps([NR, *s], ensure_ascii=False) + "\n" + stan() + "\n"); log.flush()
    if not o.get("bez_obrazu") and NR % D.get("co_ile", 1) == 0: zapisz(w, "okno")
    NR += 1
print(f"kroków {NR}, czas {time.monotonic() - czas:.0f} s", flush=True); zegar.stop()
if D.get("koniec") == "awaria": w.store.save_settings(); wait(300); os._exit(0)
okna(); [b.close() for b in OKNA if not b.primary]; [b.close() for b in luna.browser_windows() if b.isVisible()]; wait(800); print("koniec", flush=True); os._exit(0)
