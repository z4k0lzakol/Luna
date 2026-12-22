# Rysuje oryginałem okienka stron – to samo co examples/obrazy.rs.   python obrazy.py KATALOG (USERPROFILE i HOME → katalog tymczasowy)
import json, os, sys
out = sys.argv[1]; os.makedirs(out, exist_ok=True); sys.argv = ["luna.py"]
assert "scratchpad" in os.path.expanduser("~").replace("\\", "/"), "tylko tymczasowy katalog domowy"
sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..")))
import luna
from luna import *
from PyQt6.QtCore import QEventLoop, QStringListModel
app = QApplication(["luna"]); app.setQuitOnLastWindowClosed(False); luna.load_local_fonts(); app.setStyleSheet(luna.full_style()); info = {}
def wait(ms): l = QEventLoop(); QTimer.singleShot(ms, l.quit); l.exec()
def save(n, w): (w if isinstance(w, QPixmap) else w.grab()).save(os.path.join(out, n + ".png")); info[n] = [w.width(), w.height()]
HTML = "data:text/html,<title>Strona testowa</title><body style='margin:0;background:%23345'><p style='font:20px Inter;color:white'>Tekst strony</p>"
def view(w, h):
    p = QWidget(); p.resize(w, h); v = WebView(p, ""); v.setGeometry(0, 0, w, h); p.show(); v.setUrl(QUrl(HTML)); wait(700); return p, v
def inside(name, f):   # zrzut okna pokazanego w exec() i zamknięcie go
    def go(): w = QApplication.activeModalWidget(); save(name, w); info["t_" + name] = w.windowTitle(); w.reject()
    QTimer.singleShot(250, go); f()
for i, (w, h) in enumerate([(900, 600), (420, 380), (1300, 760)]):
    p, v = view(w, h); c = CrashCover(v, v.page()); c.setGeometry(v.rect()); c.show(); wait(80); save(f"zaslona_{i}", c); save(f"zaslona_okno_{i}", p)
for i, (w, h) in enumerate([(1000, 700), (613, 487)]):
    m = QMainWindow(); m.setCentralWidget(QWidget()); m.resize(w, h); m.show(); o = PeekOverlay(m); o.open(HTML); save(f"podglad_start_{i}", m); wait(900); save(f"podglad_{i}", m); m.resize(w + 90, h + 41); wait(300); save(f"podglad_rozmiar_{i}", m)
b = QMainWindow(); b.store = type("S", (), {"settings": {"translate_target": "de"}, "save_soon": lambda s: None})()
luna.translate_texts = lambda st, t, g, cb: None
for i, (t, s) in enumerate([("Guten Morgen", "Wykryty język: angielski"), ("Długi tekst, który się zawija. " * 30, "Wykryty język: nieznany")]):
    q = TranslatePopup(b, "x", QPoint(40, 50)); save(f"tlumacz_start_{i}", q); wait(400); q.out.setPlainText(t); q.src.setText(s); wait(80); save(f"tlumacz_{i}", q); info[f"tl_{i}"] = [q.x(), q.y(), q.combo.count(), q.combo.currentText()]; q.close()
Kind = QWebEnginePermission.PermissionType
luna.QWebEnginePermission = type("Q", (), {"PermissionType": Kind, "__new__": lambda c, x: x})   # kopiowanie atrapy = ta sama atrapa
class Perm:
    def __init__(s, k): s.k = k
    def permissionType(s): return s.k
    def origin(s): return QUrl("https://spotkania.przyklad.pl")
    def grant(s): pass
    def deny(s): pass
p, v = view(800, 500)
for k in range(1, 11):
    q = Perm(Kind(k))
    if k in (1, 4, 7): inside(f"zgoda_{k}", lambda: ask_permission(v.page(), q))
    p.notice = NoticeBar(); p.notice.setParent(p); p.notice.setGeometry(0, 0, 800, 60); ask_permission(v.page(), q); wait(80); save(f"pasek_{k}", p.notice); p.notice.deleteLater(); del p.notice
class Req:
    def __init__(s, a, b): s.a, s.b = QStringListModel(a), QStringListModel(b)
    def screensModel(s): return s.a
    def windowsModel(s): return s.b
    def cancel(s): info["anulowano"] = info.get("anulowano", 0) + 1
v.setHtml("<title>s</title>", QUrl("https://spotkania.przyklad.pl/x")); wait(500)
for i, (a, w) in enumerate([(["Ekran 1", "Ekran 2"], ["Notatnik", "Bardzo długa nazwa okna, która na pewno nie zmieści się w wierszu listy wyboru"] + [f"Okno {k}" for k in range(12)]), ([], [])]):
    inside(f"ekran_{i}", lambda: choose_screen(v.page(), Req(a, w)))
f = luna.FullScreenWindow(v.page(), v); wait(400); save("pelny", f); info["pelny_tytul"] = f.windowTitle(); f.restore(); wait(200)
for i, u in enumerate(["https://przyklad.pl/artykul?id=7", "https://przyklad.pl/" + "bardzo-dlugi-adres/" * 12, "x" * 5000]):
    try: qr_pixmap(u, px=5).save(os.path.join(out, f"qr_{i}.png"))
    except ValueError: pass
    inside(f"okno_qr_{i}", lambda: show_qr(p, u))
class NoB:
    def pip_closed(s, *a): pass
for i, (t, u) in enumerate([("Tytuł filmu, który jest bardzo długi i nie zmieści się w pasku okienka", HTML), ("", HTML)]):
    w = PipWindow(NoB(), v, {"title": t, "url": u, "t": 0}); w.show(); wait(900); save(f"pip_{i}", w); info[f"pip_g{i}"] = [w.x(), w.y()]; w.close()
for i, (fr, d) in enumerate([(None, False), (0.0, False), (0.01, False), (0.34, False), (0.5, False), (1.0, False), (1.7, False), (None, True)]):
    save(f"pobieranie_{i}", luna.download_icon(fr, d).pixmap(44, 44)); save(f"pobieranie22_{i}", luna.download_icon(fr, d).pixmap(22, 22))
for i, (c, cert) in enumerate([(-105, False), (-102, False), (-106, False), (-202, True), (-7, False)]):
    p, v = view(900, 600); v.setUrl(QUrl("http://nie-ma.przyklad.pl/")); wait(1100); v.page().runJavaScript(luna.error_page_js("K", "https://przyklad.pl/x", c, "net::ERR_X", cert), 1); wait(900); save(f"blad_{i}", v)
info["style"] = ""; json.dump(info, open(os.path.join(out, "info.json"), "w", encoding="utf-8"), ensure_ascii=False); sys.stdout.flush(); os._exit(0)
