# Te same kroki co examples/karty.rs, na oryginale (luna.py).   python karty.py KROKI.json KATALOG_WYNIKÓW PORT
import json, os, sys, time
plik, out, PORT = sys.argv[1:4]; os.makedirs(out, exist_ok=True); sys.argv = ["luna.py"]
assert "Temp" in os.path.expanduser("~"), "tylko tymczasowy katalog domowy"
sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
import luna
from luna import *
from PyQt6.QtGui import QDragEnterEvent, QDragMoveEvent, QDropEvent, QDragLeaveEvent, QEnterEvent, QMouseEvent, QKeyEvent
from PyQt6.QtCore import QMimeData, QCoreApplication
from PyQt6.QtWebEngineCore import QWebEngineHttpRequest
D = json.load(open(plik, encoding="utf-8")); K = D["kroki"]
app = QApplication(["luna"]); app.setCursorFlashTime(0); luna.load_local_fonts(); app.setStyleSheet(luna.full_style())
LOG = []; LATER = [None]
def url(s): return s.replace("{P}", PORT)
def bez(s): return s.replace(PORT, "{P}") if isinstance(s, str) else s
luna.PROVIDERS.clear(); luna.PROVIDERS.update({k: url(v) for k, v in D["ai"].items()})
class Br(QWidget):
    private = False; primary = True; MIME = luna.TAB_MIME
    for _n in ("_close_btn", "set_tab_text", "pin_tab", "all_tabs", "activate", "close_tab", "_remember_closed", "split_drop", "tab_from_mime", "drop_tab_on_view", "_tab_hover", "_snap", "on_tab_moved", "decorate", "in_view",
               "container_color", "container_name", "split_candidates", "refresh_close_icons", "container_ids", "new_tab", "restore_closed", "add_tab_as_side", "split_with_tab"): locals()[_n] = getattr(Browser, _n)
    CLOSED_MAX = 10; audio_changed = pyqtSignal()
    def __init__(self, store):
        super().__init__(); self.store = store; self._suggest = None; self._closed = []; self._ws_last = {}; self.ws = "Główna"; self._prev_tab = None; self._preview = None; self._dragging = None; self._split_ov = None
        self.audio_changed.connect(lambda: LOG.append(["dźwięk"]))
        self.setObjectName("okno"); v0 = QVBoxLayout(self); v0.setContentsMargins(0, 0, 0, 0); self.central = Frame(); v0.addWidget(self.central); v = QVBoxLayout(self.central); v.setContentsMargins(5, 5, 5, 5); v.setSpacing(0)
        self.strip = strip = TitleStrip(); strip.middle_new.connect(lambda: LOG.append(["środek paska"])); sl = QHBoxLayout(strip); sl.setContentsMargins(10, 5, 6, 4); sl.setSpacing(6)
        self.bar = b = TabBar(); b.setExpanding(False); b.setMovable(True); b.setFixedHeight(34); b.setDrawBase(False); b.setElideMode(Qt.TextElideMode.ElideRight)
        b.currentChanged.connect(self.on_tab_changed); b.tabMoved.connect(self.on_tab_moved)
        b.middle_close.connect(lambda i: (LOG.append(["środek", i]), None if self.stack.widget(i).pinned else self.close_tab(self.stack.widget(i)))); b.middle_new.connect(lambda: LOG.append(["środek nowa"]))
        b.pinned_fn = lambda i: 0 <= i < self.stack.count() and self.stack.widget(i).pinned
        b.hover_tab.connect(lambda i: LOG.append(["najazd", i])); b.drag_out.connect(lambda i: LOG.append(["wyciągnięta", i])); b.hover_tab.connect(self._tab_hover)
        self.logo = QToolButton(); self.logo.setObjectName("logo"); self.logo.setFixedSize(28, 28); self.logo.setAcceptDrops(True); self._f = luna._DropFilter(TAB_MIME, lambda d: LOG.append(["upuszczono na przycisk", self.nr(self.tab_from_mime(d))]), self.logo)
        sl.addWidget(self.logo); sl.addWidget(b); sl.addStretch(); v.addWidget(strip); self.address = QLineEdit(); self.address.setObjectName("address"); v.addWidget(self.address)
        self.bg = BgFrame(); v.addWidget(self.bg, 1); h = QHBoxLayout(self.bg); h.setContentsMargins(0, 0, 0, 0); h.setSpacing(0)
        self.stack = QStackedWidget(); self.panel = TabPanel(self); h.addWidget(self.panel); h.addWidget(self.stack, 1)
        self.assistant = Assistant(store, self); self.webapps = WebAppsPanel(store, self); h.addWidget(self.assistant); h.addWidget(self.webapps)
        for x in (self.panel, self.assistant, self.webapps): x.hide()
    def nr(self, t): return self.stack.indexOf(t) if t is not None else None
    def cur(self): return self.stack.currentWidget()
    def ai_login_link(self, t): return False
    def workspaces(self): return ["Główna", "Praca"]
    def containers(self): return D["kontenery"]
    def switch_ws(self, w):
        self.ws = w; LOG.append(["przestrzeń", w])
        for i in range(self.bar.count()): self.bar.setTabVisible(i, self.in_view(self.stack.widget(i)))
    def close(self): LOG.append(["zamknij okno"])
    def on_tab_changed(self, i):
        prev = self._prev_tab
        if prev is not None and prev in self.all_tabs(): prev.last_active = time.time(); self._snap(prev)
        if 0 <= i < self.stack.count():
            self.stack.setCurrentIndex(i); t = self.stack.widget(i); self._prev_tab = t
            if t.asleep or t.pending: t.wake(); self.decorate(t)
        self.refresh_close_icons()
    def on_title(self, t, s): t.title_text = s; self.set_tab_text(t, s); self.decorate(t)
    def on_icon(self, t, i): t.icon = i; self.decorate(t)
    def on_url(self, t, u): self.address.setText(u.toString()) if t is self.cur() else None
    def on_view_url(self, v, u): LOG.append(["adres", bez(u.toString())])
    def on_loaded(self, t, ok, v): LOG.append(["wczytana", self.nr(t), ok, bez(v.url().toString())])
    def on_load_started(self, t, v): pass
    def on_sponsor_skipped(self, v, d): LOG.append(["sponsor", d])
    def on_pw(self, d): LOG.append(["hasło", d])
    def on_form(self, v, d): LOG.append(["formularz", d.get("k"), d.get("t")])
    def on_reader(self, v, d): LOG.append(["czytanie", d])
    def peek(self, u, c): LOG.append(["podgląd", bez(u), c])
    def open_url_new_tab(self, u, c=""): LOG.append(["nowa karta", bez(u), c])
    def adopt_popup(self, v, o):
        t = self.new_tab(container=o.container, group=o.group); t._wire(v); t.adopt_view(v); LOG.append(["okno strony", bez(v.url().toString())])
    def sync_address(self): LOG.append(["pasek"])
    def update_sidebars_soon(self): pass
    def update_page_bg(self): LOG.append(["tło"])
    def split_focus_changed(self, t): LOG.append(["aktywna strona", self.nr(t), t._act])
    def tabs_changed(self): pass
    def update_ai(self): pass
    def group_dialog(self, t): LOG.append(["nowa grupa", self.nr(t)])
    def container_menu(self, p): LOG.append(["menu kontenerów", p.x(), p.y()])
    def group_menu(self, g, p): LOG.append(["menu grupy", g, p.x(), p.y()])
    def tab_menu(self, t, p): LOG.append(["menu karty", self.nr(t), p.x(), p.y()])
    def switch_side_panel(self, to, f): LOG.append(["panel", to, f])
    def ai_ask(self, m): LOG.append(["ai", m])
    def open_read_later(self, it, offline=False): LOG.append(["czytaj", it["id"], offline])
for u in [*luna.ENGINES.values(), "https://pl.wikipedia.org", url("http://127.0.0.1:{P}/")]: f = luna.icon_path(u); f.parent.mkdir(exist_ok=True); f.write_bytes(b"")   # bez pytania sieci o ikony
store = luna.Store(); luna.FEAT_STORE.append(store); store.settings.clear(); store.settings.update(D["ustawienia"]); store.items, store.recent, store.history = [], [], []; store.http = lambda *a, **k: None
w = Br(store); W0, H0 = D["okno"]; w.setGeometry(40, 30, W0, H0); w.show(); w.activateWindow(); store.save_settings()
def pump(n=6):
    for _ in range(n): app.processEvents()
def wait(ms):
    e = time.monotonic() + ms / 1000
    while time.monotonic() < e: app.processEvents(); time.sleep(.001)
def flush(): QCoreApplication.sendPostedEvents(None, QEvent.Type.DeferredDelete)
def js(v, s):
    r = []; v.page().runJavaScript(s, lambda x: r.append(x)); e = time.monotonic() + 4
    while not r and time.monotonic() < e: app.processEvents(); time.sleep(.001)
    return r[0] if r else "brak odpowiedzi"
def laduje(): return any(v.page().isLoading() for t in w.all_tabs() for v in t.views() if not t.asleep)
def poczekaj():   # strona zmieniła adres, ale nie zgłosiła jeszcze końca wczytywania
    e = time.monotonic() + 1.5
    while time.monotonic() < e and any(x[0] == "adres" and not any(y[0] == "wczytana" and y[3] == x[1] for y in LOG) for x in LOG): app.processEvents(); time.sleep(.001)
def gotowe():   # wszystkie strony wczytane i ustawione tytuły
    e = time.monotonic() + 12; pump()
    while time.monotonic() < e and laduje(): app.processEvents(); time.sleep(.002)
    wait(150)
def save(n, x): (x.grab() if isinstance(x, QWidget) else x).save(os.path.join(out, n + ".png"), "PNG")
def T(i): return w.stack.widget(i if i >= 0 else i + w.stack.count())
B, KM = Qt.MouseButton, Qt.KeyboardModifier.NoModifier
def mysz(x, typ, px, py, b=1, km=KM):
    p = QPointF(px, py); g = QPointF(x.mapToGlobal(QPoint(0, 0))) + p; b = B(b)
    e = QMouseEvent({2: QEvent.Type.MouseButtonPress, 3: QEvent.Type.MouseButtonRelease, 4: QEvent.Type.MouseButtonDblClick, 5: QEvent.Type.MouseMove}[typ], p, g, B.NoButton if typ == 5 else b, B.NoButton if typ == 3 else b, km); QCoreApplication.sendEvent(x, e)
def klik(x, px, py, b=1): mysz(x, 2, px, py, b); mysz(x, 3, px, py, b)
def ciag(x, typ, px, py, t):
    md = QMimeData(); md.setData(TAB_MIME, str(id(t)).encode()); a = (Qt.DropAction.MoveAction, md, B.LeftButton, KM)
    e = QDragEnterEvent(QPoint(px, py), *a) if typ == 60 else QDragMoveEvent(QPoint(px, py), *a) if typ == 61 else QDropEvent(QPointF(px, py), *a); e.setAccepted(False); QCoreApplication.sendEvent(x, e); return e.isAccepted()
def strona(s):
    v = s.view; bs = [s.b_add, s.b_swap, s.b_sync, s.b_turn, s.b_out]
    return [bez(v.url().toString()) if v else None, s.title.text(), bool(s.property("active")), [[b.isEnabled(), not b.isHidden(), b.toolTip()] for b in bs], [s.list_texts() if hasattr(s, "list_texts") else ([l.item(i).text() for l in s.picker.findChildren(QListWidget) for i in range(l.count())] if s.picker else None)]]
def karta(t):
    u, ps = t.saved(); r = lambda p: {k: [bez(z) for z in x] if isinstance(x, list) else bez(x) for k, x in p.items()} if p else None
    return [t.title_text, t.ws, t.group, t.container, t.pinned, t.asleep, bez(t.pending), r(t.pending_split), t.on_home(), bez(u), r(ps), t._act, t.scroll_sync, t.side_empty(), bez(t.web.url().toString()) if t.web else None, bez(t.main.url().toString()) if t.main else None,
            t.icon is not None and not t.icon.isNull(), t.contentsMargins().left(), [strona(s) for s in t.sides or []], t.split.sizes() if t.split else None, [int(v.page().lifecycleState().value) for v in t.views()], [v.history().count() for v in t.views()], [[v.page().profile().isOffTheRecord(), v.container] for v in t.views()]]
def stan():
    b = w.bar; r = [b.currentIndex(), w.stack.currentIndex(), [[b.tabText(i), b.tabToolTip(i), b.isTabVisible(i), *b.tabRect(i).getRect()] for i in range(b.count())], [karta(t) for t in w.all_tabs()], [[bez(c["url"]), c["title"], c["index"], c["pinned"], c["view"] is not None] for c in w._closed], LOG[:]]
    LOG.clear(); return r
def uporzadkuj(l):   # kolejność wiadomości z różnych stron zależy od sieci – porównujemy je jako zbiór
    s = [x for x in l if x[0] in ("adres", "wczytana", "dźwięk")]; return [x for x in l if x not in s] + sorted({json.dumps(x, ensure_ascii=False) for x in s if x[0] != "dźwięk"})
def cel(n):
    if n == "podgląd": return w._preview
    if n == "nakładka": return w._split_ov
    return {"okno": w, "pasek": w.strip, "bar": w.bar, "panel": w.panel, "stos": w.stack, "asystent": w.assistant, "komunikatory": w.webapps, "karta": w.cur()}[n]
def menu():
    m = QMenu(w); m.setObjectName("t")
    luna.menu_row_action(m, luna.MenuSearch(lambda: LOG.append(["szukaj"])))
    q = MenuTiles(m); q.tile("plus", "Nowa karta", lambda: LOG.append(["kafelek", 1]), "Nowa karta (Ctrl+T)"); q.tile("gear", "Ustawienia", lambda: 0); q.tile("print", "Drukuj", lambda: 0, "Drukuj", False); q.tile("moon", "Ciemny tryb", lambda: LOG.append(["kafelek", 4]), "x", True, True)
    s = QMenu(m); s.addAction("Pozycja", lambda: LOG.append(["podmenu"])); q.tile("history", "Historia", None, "Historia", menu=s, icon=mini_icon("Wikipedia", "https://pl.wikipedia.org")); luna.menu_row_action(m, q)
    luna.menu_section(m, "Ta strona"); r = MenuRow("zoom", "Powiększ"); r.button(kind="min", tip="Pomniejsz", fn=lambda: LOG.append(["wiersz", 1])); z = r.button("100%", tip="Przywróć"); z.setMinimumWidth(52); r.button(kind="plus", tip="Powiększ"); r.button("Lewa", checked=True); r.button("Prawa", checked=False); luna.menu_row_action(m, r)
    m.addAction(glyph("star"), "Zwykła pozycja"); luna.menu_section(m, "Żółta łódź"); return m, q, r, s
def krok(s):
    k, *a = s
    if k == "nowa": o = a[0]; w.new_tab(container=o.get("kontener", ""), ws=o.get("ws"), group=o.get("grupa", ""), title=o.get("tytul", ""), lazy_url=url(o.get("czeka", "")), activate=o.get("aktywna", True)); t = w.all_tabs()[-1]; (setattr(t, "pending_split", {k: [url(z) for z in x] if isinstance(x, list) else url(x) if isinstance(x, str) else x for k, x in o["podzial"].items()}) if "podzial" in o else 0)
    elif k == "ikona": t = T(a[0]); pm = QPixmap(64, 64); pm.fill(QColor(a[1])); t.icon = QIcon(pm); t.title_text = a[2]; w.set_tab_text(t, a[2] or "x"); w.decorate(t)
    elif k == "idz": T(a[0]).go(url(a[1]))
    elif k == "post": r = QWebEngineHttpRequest(QUrl(url(a[1])), QWebEngineHttpRequest.Method.Post); r.setPostData(a[2].encode()); T(a[0]).load_request(r)
    elif k == "gotowe": gotowe()
    elif k == "czekaj": wait(a[0])
    elif k == "zamknij": w.close_tab(T(a[0]), a[1])
    elif k == "przywroc": w.restore_closed(a[0])
    elif k == "przypnij": w.pin_tab(T(a[0]), a[1])
    elif k == "aktywuj": w.activate(T(a[0]))
    elif k == "przestrzen": w.switch_ws(a[0])
    elif k == "uspij": T(a[0]).sleep(); w.decorate(T(a[0])); wait(120)
    elif k == "ekran": getattr(T(a[0]), "show_home" if a[1] else "show_web")()
    elif k == "podziel": T(a[0]).split_with(url(a[1]), a[2])
    elif k == "strona": T(a[0]).add_side(url(a[1]))
    elif k == "przycisk": s = T(a[0]).sides[a[1]]; klik(s.findChildren(QToolButton)[a[2]], 8, 8)
    elif k == "naglowek": klik(T(a[0]).sides[a[1]], 60, 12)
    elif k == "wybierz": s = T(a[0]).sides[a[1]]; l = s.picker.findChild(QListWidget); p = l.visualItemRect(l.item(a[2])).center(); klik(l.viewport(), p.x(), p.y())
    elif k == "adres": s = T(a[0]).sides[a[1]]; s.addr.setText(url(a[2])); QCoreApplication.sendEvent(s.addr, QKeyEvent(QEvent.Type.KeyPress, Qt.Key.Key_Return, KM, "\r"))
    elif k == "zamien": T(a[0]).swap_split(T(a[0]).sides[a[1]] if a[1] is not None else None)
    elif k == "uchwyt": h = T(a[0]).split.handle(1); (mysz(h, 2, 5, 100), mysz(h, 5, 5 + a[1], 100 + a[1]), mysz(h, 3, 5 + a[1], 100 + a[1])) if a[1] else mysz(h, 4, 5, 100)
    elif k == "koniec": T(a[0]).unsplit()
    elif k == "razem": T(a[0]).set_scroll_sync(a[1])
    elif k == "przewin": js(T(a[0]).views()[a[1]], f"window.scrollTo(0,{a[2]});1"); wait(350)
    elif k == "gdzie": LOG.append(["przewinięcie", [js(v, "Math.round(scrollY)") for v in T(a[0]).views()]])
    elif k == "wstecz": T(a[0]).web.back()
    elif k == "tab": klik(w.bar, w.bar.tabRect(a[0]).center().x(), 15, a[1])
    elif k == "krzyzyk": klik(w.bar.tabButton(a[0], QTabBar.ButtonPosition.RightSide).findChild(QToolButton), 9, 9)
    elif k == "pusto": klik(w.bar, w.bar.width() - 1, 1, a[0]) if a[0] != 4 else klik(w.strip, w.strip.width() - 5, 10, 4)
    elif k == "ruch": mysz(w.bar, a[0], a[1], a[2], a[3])
    elif k == "najedz": mysz(w.bar, 5, w.bar.tabRect(a[0]).center().x(), 15, 0); wait(560)
    elif k == "zjedz": QCoreApplication.sendEvent(w.bar, QEvent(QEvent.Type.Leave)); pump()
    elif k == "miniatura": t = T(a[0]); t.thumb = QPixmap(260, 120); t.thumb.fill(QColor(a[1]))
    elif k == "nakladka":
        if w._split_ov is None: w._split_ov = SplitDropOverlay(w)
        w._split_ov.start(T(a[0]) if a[0] is not None else None, T(a[1])); LOG.append(["nakładka", w._split_ov.msg, [[round(r.x(), 3), round(r.y(), 3), round(r.width(), 3), round(r.height(), 3), {"half": 0, "side": 1, "add": 2}[z[0]], z[1]] for r, z in w._split_ov.zones()]])
    elif k == "nad": o = w._split_ov; r = ciag(o, a[0], int(o.width() * a[1]), int(o.height() * a[2]), o.t); LOG.append(["nad", r, o.zone]); pump()
    elif k == "obok": QCoreApplication.sendEvent(w._split_ov, QDragLeaveEvent()); LOG.append(["obok", w._split_ov.zone])
    elif k == "schowaj": w._split_ov.stop()
    elif k == "nastrone": s = T(a[0]).sides[a[1]]; LOG.append(["na stronę", ciag(s, 60, 50, 10, T(a[2])), ciag(s, 63, 50, 10, T(a[2]))]); pump()
    elif k == "nawidok": v = T(a[0]).main; fp = v.focusProxy(); t = T(a[1]); LOG.append(["na widok", ciag(fp, 60, 50, 50, t), ciag(fp, 63, 50, 50, t)]); pump()
    elif k == "nalogo": LOG.append(["na logo", ciag(w.logo, 60, 5, 5, T(a[0])), ciag(w.logo, 63, 5, 5, T(a[0]))]); pump()
    elif k == "duch":
        t = T(a[0]); th = None
        if a[1]: th = QPixmap(260, 160); th.fill(QColor(a[1]))
        pm, h = luna.tab_ghost(SplitDropOverlay._title(t), tab_icon(t.icon), th, a[2]); pm.setDevicePixelRatio(1); save(a[3], pm); LOG.append(["chwyt", h.x(), h.y()])
    elif k == "panel": w.panel.setVisible(a[0]); w.panel.rebuild(); pump()
    elif k == "wpanelu":
        t = w.panel.tree; its = [t.topLevelItem(i) for i in range(t.topLevelItemCount())]; its = [y for x in its for y in [x] + [x.child(j) for j in range(x.childCount())]]; p = t.visualItemRect(its[a[0]]).center()
        if a[1] == 1: klik(t.viewport(), p.x(), p.y())
        elif a[1] == 2: t.customContextMenuRequested.emit(p)
        else: its[a[0]].setExpanded(a[1] == 4); LOG.append(["zwinięte", dict(store.settings.get("tab_groups", {}))])
        LOG.append(["panel", [[x.text(0), x.toolTip(0), x.isExpanded(), x is t.currentItem()] for x in its], w.panel.title.text()])
    elif k == "wpaneluprzycisk": klik(w.panel.findChildren(QToolButton)[a[0]], 8, 8) if a[1] == 1 else w.panel.findChildren(QToolButton)[a[0]].customContextMenuRequested.emit(QPoint(2, 2))
    elif k == "tlo": store.settings["bg"] = a[0]; w.bg._recompute(); [t._frame_margins() for t in w.all_tabs()]; [v._corners.place() for t in w.all_tabs() for v in t.views()]; pump()
    elif k == "cecha": store.settings.setdefault("features", {})[a[0]] = a[1]
    elif k == "rozmiar": w.resize(a[0], a[1]); pump(); wait(60)
    elif k == "obraz": [(t.home.clock.setText("12:00"), t.home.date.setText("poniedziałek")) for t in w.all_tabs()]; x = cel(a[1]); wait(60); w.bg._recompute(); pump(); (save(a[0], x) if x.isVisible() else LOG.append(["niewidoczne", a[0]]))
    elif k == "menu":
        m, q, r, sm = menu(); m.ensurePolished(); m.popup(QPoint(100, 100)); pump(); save(a[0], m); LOG.append(["menu", m.width(), m.height()]); klik(r.findChildren(QToolButton)[0], 5, 5); klik(q.findChildren(QToolButton)[3], 9, 9); wait(20); LOG.append(["menu widoczne", m.isVisible()]); MenuTiles.COMPACT = True; m2 = menu()[0]; MenuTiles.COMPACT = False; m2.popup(QPoint(100, 100)); pump(); save(a[0] + "_nizsze", m2); klik(m2.findChildren(QFrame, "menusearchrow")[0], 9, 9); m2.close(); m.deleteLater(); m2.deleteLater()
    elif k == "ai": p = w.assistant if a[0] == "asystent" else w.webapps; (w.webapps if p is w.assistant else w.assistant).hide(); p.setVisible(a[1]); pump()
    elif k == "aiwybor": p = cel(a[0]); klik(p.picks[a[1]], 8, 8); wait(700)
    elif k == "ailista": w.webapps.show_overview(); wait(900); LOG.append(["komunikatory", [[r.name, r.sub, r.count] for r in w.webapps.rows]])
    elif k == "ainajazd": r = w.webapps.rows[a[0]]; QCoreApplication.sendEvent(r, QEnterEvent(QPointF(5, 5), QPointF(5, 5), QPointF(5, 5)) if a[1] else QEvent(QEvent.Type.Leave)); pump()
    elif k == "ailicznik": w.webapps.rows[a[0]].count = a[1]; w.webapps.rows[a[0]].update(); w.webapps.update_ctx()
    elif k == "aiwiersz": klik(w.webapps.rows[a[0]], 9, 9); wait(600)
    elif k == "aistan":
        p = cel(a[0]); c = p.current(); LOG.append(["panel ai", p.provider(), list(p.views), bez(c.url().toString()) if c else None, p.hint.text(), p.hint.toolTip(), [[n, b.isChecked()] for n, b in p.picks.items()], not p.picks_box.isHidden(), not p.switch.isHidden(), p.provider_for(url(a[1])), store.settings.get("webapps"), store.settings.get("webapps_known")])
    elif k == "aimenu": p = cel(a[0]); m = QMenu(); p.more_menu(m); LOG.append(["menu ai", [x.text() for x in m.actions()]]); m.actions()[a[1]].trigger(); pump()
    elif k == "aiotworz": cel(a[0]).open_in_panel(url(a[1])); wait(700)
    elif k == "aizamknij": cel(a[0]).close_app(a[1])
    elif k == "aiusun": cel(a[0]).remove_app(a[1]); wait(400)
    elif k == "aidodaj":
        odp = [url(x) if isinstance(x, str) else x for x in a[0]]
        def daj():
            d = QApplication.activeModalWidget()
            if isinstance(d, QInputDialog): LOG.append(["pytanie", d.windowTitle(), d.labelText(), bez(d.textValue())]); x = odp.pop(0); QTimer.singleShot(60, daj) if odp else 0; (d.setTextValue(x), d.accept()) if x is not None else d.reject()
        QTimer.singleShot(60, daj); w.webapps.add_app(); wait(400)
    elif k == "aikopiuj": w.assistant.copy_page(); wait(300); LOG.append(["schowek", bez(QGuiApplication.clipboard().text())])
    elif k == "przelacznik": klik(cel(a[0]).switch, a[1], 10); cel(a[0]).switch.slide_in(a[2]); wait(400)
    elif k == "zwolnij": cel(a[0]).release()
    elif k == "rogi": w._rogi = [[r.isVisible() and not r.isHidden(), *r.geometry().getRect()] for r in [*T(a[0]).main._corners.corners.values(), *T(a[0]).main._corners.edges.values()]]; LOG.append(["rogi", w._rogi])
    elif k == "czytaj":
        rl = ReadLater.get(); rl.items = json.loads(json.dumps(a[0])); luna.OFFLINE_DIR.mkdir(exist_ok=True)
        for x in rl.items:
            if x["id"].startswith("o"): rl.offline_path(x).write_text("x")
        d = ReadLaterDialog(w); w._d = d; d.show(); pump(); save(a[1], d)
        for i, b in a[2]:
            if i is not None: d.list.setCurrentRow(i)
            klik([d.b_open, d.b_off, d.b_read, d.b_rm][b], 9, 9); pump(); LOG.append(["lista", [d.list.item(j).text() for j in range(d.list.count())], [b.isEnabled() for b in (d.b_open, d.b_off, d.b_read, d.b_rm)], d.b_read.text(), [[x["id"], x["read"]] for x in rl.items]])
        save(a[1] + "_po", d); d.close(); d.deleteLater(); LOG.append(["plik", luna.READLATER.read_text(encoding="utf-8") if luna.READLATER.exists() else "", sorted(os.listdir(luna.OFFLINE_DIR))])
    elif k == "dodajdoczytania":
        it = ReadLater.get().add(T(a[0]).main); wait(900); LOG.append(["dodano", bez(it["url"]), it["title"], it["read"], len(it["id"]), len(ReadLater.get().unread()), ReadLater.get().offline_path(it).exists()]); ReadLater.get().remove(it); LOG.append(["usunięto", len(ReadLater.get().items), ReadLater.get().offline_path(it).exists()])
    elif k == "zakreslenia":
        luna.Highlights._data = json.loads(json.dumps(a[0])); d = HighlightsDialog(w); w._d = d; d.show(); pump(); save(a[1], d); t = d.tree
        for i, b in a[2]:
            if i is not None: t.setCurrentRow(i)
            klik(next(x for x in d.findChildren(QPushButton) if x.text() == ("Otwórz stronę" if b == 0 else "Usuń zaznaczone")), 9, 9); pump(); LOG.append(["zakreślenia", [t.item(j).text() for j in range(t.count())], json.dumps(luna.Highlights.data(), ensure_ascii=False)])
        d.close(); d.deleteLater()
    elif k == "kursor": f = w.central; r = []; [(mysz(f, 5, x, y, 0), r.append(f.cursor().shape().value)) for x, y in [(2, 2), (2, 300), (300, 2), (W0 - 2, 2), (2, H0 - 2), (W0 - 2, H0 - 2), (300, 300), (W0 - 2, 300), (300, H0 - 2)]]; LOG.append(["kursor", r])
    elif k == "ikony": ic = QIcon(mini_icon("Wikipedia", "https://pl.wikipedia.org")); [save(f"stan_{i}", luna.status_icon(ic, d).pixmap(44, 44)) for i, d in enumerate([None, "#27c46b", "#f0a020"])]; LOG.append(["kolory", [luna.css_color(c).name() for c in a[0]]])
    elif k == "dzwiek": e = time.monotonic() + 6; [app.processEvents() for _ in iter(lambda: time.monotonic() < e and T(a[0]).audible() != a[1], False)]; LOG.append(["słychać", T(a[0]).audible()])
    elif k == "plik": flush(); store.save_settings(); wait(700); LOG.append(["ustawienia", json.dumps(json.load(open(luna.SETTINGS, encoding="utf-8")), ensure_ascii=False, sort_keys=True).replace(PORT, "{P}")])
    elif k == "prywatne": w.private = a[0]
    elif k == "klikstrona": f = T(a[0]).main.focusProxy(); m = Qt.KeyboardModifier.ShiftModifier if a[2] else KM; mysz(f, 5, 60, 60, 0, m); wait(100); mysz(f, 2, 60, 60, a[1], m); mysz(f, 3, 60, 60, a[1], m); wait(700)
    elif k in ("stan", "rogi_brak", "swobodnie"): pass
    elif k == "los":
        op, x, y, z, fx, fy = a; n = w.stack.count(); i = x % n; j = y % n; t = T(i); sd = t.sides or []; m = len(sd); si = z % m if m else 0
        A = f"http://127.0.0.1:{PORT}/s?t=L{x}{y}&h={x * 100}"
        if op == "nowa": krok(["nowa", {"aktywna": bool(y % 2), "grupa": ["", "G"][z % 2], "kontener": ["", "praca-1"][x % 7 == 0], "ws": [None, "Praca"][y % 5 == 0]}])
        elif op == "czeka": krok(["nowa", {"aktywna": False, "tytul": f"Czeka {x}", "czeka": A}])
        elif op == "idz": t.go(A)
        elif op == "zamknij" and n > 1: w.close_tab(t, bool(y % 2))
        elif op == "przypnij": w.pin_tab(t, not t.pinned)
        elif op == "przywroc": w.restore_closed(None)
        elif op == "aktywuj": w.activate(t)
        elif op == "uspij": gotowe(); (None if t is w.cur() else krok(["uspij", i]))
        elif op == "ekran": krok(["ekran", i, bool(y % 2)])
        elif op == "przestrzen": w.switch_ws(["Główna", "Praca"][x % 2])
        elif op == "podziel": t.split_with([A, ""][y % 2], [None, True, False][z % 3])
        elif op == "strona": t.add_side([A, ""][y % 2])
        elif op == "przycisk" and m: gotowe(); t = T(i); sd[si].findChildren(QToolButton)[y % 6].click()
        elif op == "naglowek" and m: krok(["naglowek", i, si])
        elif op == "wybierz" and m and sd[si].picker is not None:
            gotowe(); l = sd[si].picker.findChild(QListWidget)
            if l.count(): l.itemClicked.emit(l.item(y % l.count()))
        elif op == "adres" and m and sd[si].picker is not None: krok(["adres", i, si, A])
        elif op == "zamien": gotowe(); t.swap_split(sd[si] if m and y % 2 else None)
        elif op == "koniec": t.unsplit()
        elif op == "razem": t.set_scroll_sync(bool(y % 2))
        elif op == "tab": w.bar.setCurrentIndex(i)
        elif op == "krzyzyk" and n > 1 and not t.pinned: w.bar.tabButton(i, QTabBar.ButtonPosition.RightSide).findChild(QToolButton).click()
        elif op == "przeciagnij": w.bar.moveTab(i, j)
        elif op == "nastrone" and m: gotowe(); krok(["nastrone", i, si, j])
        elif op == "nawidok" and t.main is not None: gotowe(); w.drop_tab_on_view(t.main, T(j))
        elif op == "upusc": gotowe(); krok(["nakladka", w.stack.currentIndex(), j]); krok(["nad", 60, fx, fy]); krok(["nad", 63, fx, fy]); w._split_ov.stop()
        else: LOG.append(["pominięto"])
        pump(); gotowe()
    else: raise SystemExit("nieznany krok " + k)
f = open(os.path.join(out, "stan.txt"), "w", encoding="utf-8")
SW = False
for i, s in enumerate(K):
    try: krok(s)
    except Exception as e: print("krok", i, s, repr(e)); LOG.append(["WYJĄTEK", repr(e)])
    pump()
    if s[0] == "swobodnie": SW = s[1]
    elif not SW and (wait(20), poczekaj(), laduje())[2]: gotowe()
    flush(); st = stan(); st[5] = uporzadkuj(st[5]); f.write(json.dumps([i, s], ensure_ascii=False) + "\n" + json.dumps(st, ensure_ascii=False) + "\n"); f.flush()
json.dump({"style": ""}, open(os.path.join(out, "info.json"), "w")); f.close(); print("kroków", len(K)); sys.stdout.flush(); os._exit(0)
