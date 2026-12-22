# Rysuje oryginałem (luna.py) to samo, co examples/obrazy.rs – do porównania piksel po pikselu (tests/porownaj.py).
#   python obrazy.py KATALOG_WYNIKÓW      (USERPROFILE i HOME muszą wskazywać na katalog tymczasowy)
import json, os, sys
out = sys.argv[1]; os.makedirs(out, exist_ok=True); sys.argv = ["luna.py"]
assert "scratchpad" in os.path.expanduser("~").replace("\\", "/") or "Temp" in os.path.expanduser("~"), "tylko tymczasowy katalog domowy"
sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
import luna
from luna import *
from PyQt6.QtGui import QMouseEvent
from PyQt6.QtCore import QEventLoop, QPointF, QEvent, QPoint, QRect
app = QApplication(["luna"])
luna.load_local_fonts(); app.setStyleSheet(luna.full_style())
info = {}
def save(name, pm):
    if isinstance(pm, QWidget): pm = pm.grab()
    pm.save(os.path.join(out, name + ".png"), "PNG")
def pump(n=6):
    for _ in range(n): app.processEvents()
def shot(name, w, size=None):
    if size: w.resize(*size)
    w.show(); pump(); save(name, w)

# --- ikony
import re, inspect
GLYPHS = json.load(open(os.path.join(os.path.dirname(__file__), "glyphs.json")))
src = set(); body = inspect.getsource(luna.glyph)
for m in re.finditer(r'kind (?:==|in) (\([^)]*\)|"\w+")', body): src |= set(re.findall(r'"(\w+)"', m[1]))
info["glyphs"] = sorted(src)
COLORS = ["#c9c9c9", "#ffffff", "#7aa2ff", "#80ff8800"]
for k in GLYPHS:
    for i, c in enumerate(COLORS): save(f"glyph_{k}_{i}", glyph(k, c).pixmap(44, 44))
    save(f"glyph18_{k}", glyph(k).pixmap(18, 18))
BR = ["WhatsApp", "Messenger", "Telegram", "Instagram", "Discord", "Signal", "Claude", "Gemini", "DeepSeek", "ChatGPT", "Slack", "Teams"]
for n in BR:
    for i, (c, s) in enumerate(((None, 32), ("#ffffff", 48), ("#80ff0000", 17))):
        ic = brand_icon(n, c, s); info[f"brand_{n}_{i}"] = ic is not None
        if ic: save(f"brand_{n}_{i}", ic.pixmap(s, s))
    save(f"mini_{n}", mini_icon(n).pixmap(64, 64))
save("mini_fav", mini_icon("Google", "https://www.google.com/x").pixmap(64, 64)); save("mini_pusta", mini_icon("").pixmap(64, 64)); save("mini_zolw", mini_icon("żółw").pixmap(64, 64))
for i, n in enumerate(["Google", "", "  żółw", "ßeta", "東京", "9gag", "Wikipedia"]):
    for c in (0, 5, 42, 150): save(f"icon_{i}_{c}", make_icon(n, "", c).pixmap(128, 128))
for s in (18, 20, 64): save(f"logo_{s}", logo_pixmap(s))
for s in (16, 24, 32, 48, 64, 128, 256): save(f"app_{s}", app_icon().pixmap(s, s))
save("add_tile", add_tile_icon().pixmap(128, 128))
save("chevron", QPixmap(chevron_path()))
for k, f in ui_images().items(): save("ui_" + k, QPixmap(f))
info["dark"] = [bool(icon_is_dark(glyph("back", c).pixmap(44, 44))) for c in ("#101010", "#ffffff", "#525252")]

# --- teksty
info["style"] = full_style(); info["svg"] = luna_bg_svg()
info["money"] = [money(v, c) for v in (None, 0, 0.12345, 0.99999, 1, 12.345, 999.995, 1000, 1234567.5, 2500.5, -5.5, 1e12) for c in ("$", "zł,")]
info["size"] = [human_size(v) for v in (0, -1, 1, 1023, 1024, 1536, 1048575, 1048576, 5.25e6, 3.3e9, 9e12)]
info["tip"] = [plain_tip(t) for t in ("", "zwykły", "<b>x</b>\n\"y\" & 'z'", "a < b", "<img src=x>")]
info["greet"] = None

# --- tło
class S:
    settings = {}
    def feature(self, n): return True
fakes = S(); BG.store = fakes
for mode in ("stars", "night", "image", "solid", "gradient", "dziwny"):
    fakes.settings["bg"] = mode
    for w, h in ((800, 600), (1333, 777), (90, 13)):
        f = BgFrame(); f.resize(w, h); k = BG.prepare(f.size(), f); c, b = BG.cache[k]
        save(f"bg_{mode}_{w}", c); save(f"blur_{mode}_{w}", b); info[f"key_{mode}_{w}"] = [k[0], k[1], k[2], k[3]]

class GlassW(QWidget):
    def __init__(self, parent, r): super().__init__(parent); self.r = r
    def paintEvent(self, ev): paint_glass(self, self.r)
def scene(mode, alpha=168, color=None, right=None):
    fakes.settings["bg"] = mode; GLASS_ALPHA[0] = alpha
    f = BgFrame(); f.resize(700, 420); a = GlassW(f, 18); a.setGeometry(20, 20, 260, 180); b = GlassW(f, 9); b.setGeometry(410, 60, 270, 40)
    f.show(); f.set_page_color(color and QColor(color), right and QColor(right)); pump(); return f
for i, (m, al, c, r) in enumerate((("stars", 168, None, None), ("night", 168, None, None), ("image", 168, None, None), ("image", 80, None, None), ("solid", 168, None, None), ("gradient", 235, None, None),
        ("image", 168, "#ffffff", None), ("image", 168, "#202020", None), ("image", 168, "#ffffff", "#103050"), ("stars", 168, "#fafafa", "#112233"), ("gradient", 100, "#223344", "#eeeeee"))):
    save(f"scene_{i}", scene(m, al, c, r))
GLASS_ALPHA[0] = 168; fakes.settings["bg"] = "stars"
f = scene("stars"); p = BgPatch(f, QRect(100, 50, 300, 200)); pump(); save("bgpatch", p)
for i, (v, up) in enumerate((([1, 2, 3, 2.5, 4], True), ([5, None, 4, 4.5, 1], False), ([2, 2, 2], True), ([1], True))):
    s = Sparkline(*((64, 26) if i % 2 == 0 else (120, 40))); s.set_data(v, up); shot(f"spark_{i}", s)
for i, ph in enumerate((0.0, 0.3, 0.95)):
    s = Skeleton(3); s.resize(260, 90); s.phase = ph; save(f"skel_{i}", s)

# --- listy
def fill(l):
    b = QFont(); b.setBold(True)
    l.addItem(head_item("dziś – środa")); l.addItem(row_item("Zwykły wiersz")); l.addItem(row_item("Z opisem i ikoną", "https://przykład.pl/bardzo/długi/adres", "12:30", glyph("folder")))
    l.addItem(row_item("Bardzo długi tytuł strony, który na pewno nie zmieści się w jednym wierszu listy", "I równie długi opis, który także zostanie skrócony na końcu wiersza", "14,5 MB", glyph("star", "#ffd166"), "dane", "podpowiedź", 22))
    it = row_item("Postęp", "3,4 MB z 10 MB", "34%", glyph("download")); it.setData(ROW_PROG, 0.34); l.addItem(it)
    it = row_item("Pogrubiony"); it.setFont(b); l.addItem(it); it = row_item("Kolor"); it.setForeground(QBrush(QColor("#ff8a8a"))); l.addItem(it)
    it = row_item("Zero", "", "", glyph("lock")); it.setData(ROW_PROG, 0); l.addItem(it)
for sel in (-1, 1, 3, 4):
    l = row_list(sel == 3); fill(l); l.setCurrentRow(sel) if sel >= 0 else None; shot(f"lista_{sel}", l, (420, 420))
l = row_list(); fill(l); l.resize(420, 420); l.show(); pump()
QApplication.sendEvent(l.viewport(), QMouseEvent(QEvent.Type.MouseMove, QPointF(60, 60), QPointF(60, 60), QPointF(60, 60), Qt.MouseButton.NoButton, Qt.MouseButton.NoButton, Qt.KeyboardModifier.NoModifier)); pump(); save("lista_hover", l)
for i, a in enumerate((("history", "Brak historii", "Odwiedzone strony pojawią się tutaj."), ("download", "Pusto", ""))):
    e = EmptyState(*a); e.setStyleSheet("background:#141414"); shot(f"pusty_{i}", e, (380, 260))

# --- okna
def luna_dialog():
    d = LunaDialog(None, "Historia", "history", (640, 520), "Opis okna, który zawija się do kolejnego wiersza, gdy jest wystarczająco długi, żeby nie zmieścić się w jednym.")
    q = QLineEdit(); q.setObjectName("glassin"); q.setPlaceholderText("Szukaj"); d.head_widget(q, True); t = QToolButton(); t.setIcon(glyph("trash")); d.head_widget(t)
    d.section("Ostatnie"); l = row_list(); fill(l); d.panel(l, "history", "Brak historii", "Podpowiedź"); d.footer(left=[("Wyczyść", lambda: None)], right=[("Zamknij", d.reject), ("OK", d.accept, True)]); d.setFocus()
    return d
d = luna_dialog(); shot("dlg", d); d.show_empty(True, "Nic nie znaleziono", "Spróbuj innego słowa"); pump(); save("dlg_pusty", d); d.show_empty(False); d.resize(500, 400); pump(); save("dlg_maly", d)
d = LunaDialog(None, "Bez ikony", None, (300, 200)); d.footer(left=[("Lewy", lambda: None)]); shot("dlg_bez", d)
d = LunaDialog(None, "Obraz", logo_pixmap(20), (900, 700), modal=False); shot("dlg_obraz", d); info["dlg_size"] = [d.width(), d.height(), d.minimumWidth(), d.minimumHeight()]
for w in app.topLevelWidgets(): w.hide()
# luna_confirm / luna_prompt pokazują okno w exec() – zrzut z wnętrza pętli
def inside(name, fn, end):
    def go():
        w = QApplication.activeModalWidget(); pump(); save(name, w); end(w)
    QTimer.singleShot(120, go); return fn()
info["confirm"] = [inside("confirm", lambda: luna_confirm(None, "Usunąć zakładkę?", "Tej operacji nie można cofnąć. Zakładka „Przykład” zniknie na wszystkich urządzeniach.", "Usuń", "trash"), lambda w: w.accept()),
                   inside("confirm2", lambda: luna_confirm(None, "Pytanie", "Krótko?"), lambda w: w.reject())]
info["prompt"] = [inside("prompt", lambda: luna_prompt(None, "Zmień nazwę", "Nowa nazwa karty", "Karta żółta", "edit"), lambda w: w.accept()),
                  inside("prompt2", lambda: luna_prompt(None, "Nazwa", "Podaj nazwę"), lambda w: w.accept())]
class Br(QWidget):
    def open_url_new_tab(self, u): pass
d = AboutDialog(Br()); d.setParent(None, d.windowFlags()); shot("about", d)

# --- pasek, podpis, ustawienia
n = NoticeBar(); n.ask("Zapisać hasło dla przyklad.pl?", [("Zapisz", None, True), ("Nie teraz", None, False)]); shot("notice_ask", n, (700, 46)); n.info("Skopiowano adres", 6000, "copy"); pump(); save("notice_info", n)
c = Caption(); c.timer.stop()
for i, t in enumerate([CAPTIONS[0], CAPTIONS[4], "Dzień dobry. Od czego <u>zaczniemy</u>?"]): c.setText(t); shot(f"caption_{i}", c, (640, 60))
c.eff.setOpacity(0.4); pump(); save("caption_pol", c)
for i, on in enumerate((False, True)): shot(f"switch_{i}", switch_row("Sprawdzanie pisowni", "Podkreśla błędy w polach tekstowych (polski i angielski); podpowiedzi pod prawym przyciskiem myszy.", on, lambda v: None), (460, 90))
w, l = page_box("Zarządzanie funkcjami", "Wyłączone moduły nie ładują zasobów ani nie wysyłają zapytań w tle.")
for i in range(8): l.addWidget(switch_row(f"Funkcja {i}", "Opis funkcji", i % 3 == 0, lambda v: None))
s = scroll_page(w); shot("strona", s, (520, 400)); s.verticalScrollBar().setValue(120); pump(); save("strona_dol", s)
e = ElideButton("Bardzo długi nagłówek wiadomości, który się nie zmieści\ndruga linia"); shot("elide_btn", e, (200, 50)); info["elide_btn"] = [e.sizeHint().width(), e.sizeHint().height(), e.minimumSizeHint().width(), e.minimumSizeHint().height(), QPushButton.text(e)]
e = ElideCheck("Bardzo długie zadanie do zrobienia jeszcze dziś"); shot("elide_chk", e, (180, 30)); info["elide_chk"] = [e.sizeHint().width(), e.sizeHint().height(), e.minimumSizeHint().width(), QCheckBox.text(e)]
e = lbl("Bardzo długi tekst etykiety, który się nie mieści", "h3"); shot("elide_lbl", e, (150, 30)); info["elide_lbl"] = [e.minimumSizeHint().width(), e.minimumSizeHint().height(), e.sizeHint().width()]
c = shrinkable(QComboBox()); c.addItems(["Pierwsza bardzo długa pozycja", "Druga"]); shot("combo", c, (120, 34)); info["combo"] = [c.sizeHint().width(), c.minimumSizeHint().width()]

# --- ramki widgetów i panele
store = luna.Store(); info["wcfg"] = store.wcfg("notes")
class Demo(WidgetFrame):
    def build(self):
        self.log = []; self.lay.addWidget(lbl("Pierwszy wiersz " + self.wid, "h3")); self.lay.addWidget(lbl("Opis pod spodem, który zawija się, bo jest naprawdę długi i nie zmieści się w jednym wierszu", "muted", wrap=True))
        b = ElideButton("Przycisk z długim tekstem w panelu bocznym Luny"); self.lay.addWidget(b); self.menu.addAction("Własna pozycja", lambda: None)
        s = Skeleton(2); s._t.stop(); s.showEvent = lambda e: None; self.lay.addWidget(s)
    def start(self): self.log.append("start")
    def stop(self): self.log.append("stop")
    def teardown(self): self.log.append("teardown")
luna.make_widget = lambda wid, st, h: Demo(wid, st, h)
class Browser2:
    n = 0
    def toggle_sidebar(self, s): info.setdefault("toggle", []).append(s)
    def update_sidebars(self): Browser2.n += 1
store.settings["widgets"] = {w: {"on": i < 5, "side": "left" if i % 2 else "right", "order": 20 - i, "collapsed": i == 1} for i, w in enumerate(WIDGETS)}
def wait(ms):
    l = QEventLoop(); QTimer.singleShot(ms, l.quit); l.exec()
host = WidgetHost(store, Browser2()); host.sync()
for mode in ("stars", "image"):
    store.settings["bg"] = mode
    f = BgFrame(); h = QHBoxLayout(f); h.setContentsMargins(0, 0, 0, 0); h.addWidget(host.left); h.addStretch(1); h.addWidget(host.right); f.resize(760, 520); f.show(); wait(150); save(f"panele_{mode}", f)
    old = f if mode == "stars" else None
    if mode == "image":
        names = lambda sb: [x.wid for x in sb.frames]; info["order"] = [names(host.left), names(host.right)]
        a = host.right.frames[0]; b = host.left.frames[0]; info["log1"] = [a.log[:], b.log[:]]
        a.set_badge(12); a.toggle(); wait(400); save("ramka_zwin", a); save("panele_zwin", f); info["fold"] = [a.collapsed, a.body.isVisible(), a.body.maximumHeight(), a.log[:]]
        a.toggle(); wait(400); save("ramka_rozwin", a); info["unfold"] = [a.collapsed, a.body.height(), a.body.maximumHeight(), a.log[:]]
        info["menu"] = [x.text() for x in a.menu.actions()]; info["drop"] = [host.right._drop_index(QPoint(40, y)) for y in (0, 60, 200, 400, 519)]
        host.move(a.wid, 1); wait(80); info["move"] = [names(host.left), names(host.right)]; host.flip(a.wid); wait(80); info["flip"] = [names(host.left), names(host.right)]
        host.drop(a.wid, "right", 1); wait(80); info["drop2"] = [names(host.left), names(host.right)]; host.drop("nieznany", "left", 0); host.drop(a.wid, "right", 1); wait(80); info["drop3"] = [names(host.left), names(host.right), json.loads(json.dumps(store.settings["widgets"]))]
        host.left.set_state(True); wait(500); save("panele_szyna", f); info["rail"] = [host.left.scroll.isVisible(), host.left.width(), host.left.rail.toolTip()]
        host.left.set_state(False); wait(1100); save("panele_wysun", f); info["rail2"] = [host.left.scroll.width(), host.left.width(), host.left.rail.toolTip()]
        host.left.rail.click(); host.set_active(False); info["log2"] = a.log[:]; host.set_active(True); store.set_wcfg(a.wid, on=False); wait(80); info["off"] = [a.log[:], names(host.right), sorted(host.inst)]
        info["layouts"] = Browser2.n
info["user"] = None; host.left.set_user_collapsed(True); info["user"] = store.settings["sidebar"]
# animacja: krzywa sprawdzana przez stany pośrednie w obrazach końcowych; tu same plany podziału
json.dump(info, open(os.path.join(out, "info.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1, sort_keys=True)
print("python:", len(os.listdir(out)), "plików", QT_VERSION_STR if "QT_VERSION_STR" in globals() else ""); sys.stdout.flush(); os._exit(0)
