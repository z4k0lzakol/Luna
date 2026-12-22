"""Prawdziwa Luna (tymczasowy profil, bez sieci): zapis kart, adresów i formularzy, wypełnianie i pęk kluczy.

python -I tests/test_keychain.py [folder na zrzuty okien]
"""
import http.server
import importlib.util
import json
import os
import socketserver
import sys
import tempfile
import threading
import time

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
os.environ["USERPROFILE"] = os.environ["HOME"] = tempfile.mkdtemp(prefix="luna_pek_")
os.environ.update(LUNA_NO_WELCOME="1", LUNA_NO_SOUND="1", QTWEBENGINE_CHROMIUM_FLAGS="--disable-gpu")
SHOTS = sys.argv[1] if len(sys.argv) > 1 else ""
RES = {"checks": 0, "fail": []}


def check(name, cond, detail=""):
    RES["checks"] += 1
    print(("ok   " if cond else "FAIL ") + name, "" if cond else detail, flush=True)
    if not cond:
        RES["fail"].append(name)


def finish():
    print("%d checks, %d failures" % (RES["checks"], len(RES["fail"])), RES["fail"] or "", flush=True)
    os._exit(1 if RES["fail"] else 0)


threading.Timer(150, lambda: (check("WATCHDOG", False), finish())).start()

HEAD = "<!doctype html><html lang=pl><head><meta charset=utf-8><title>t</title></head><body>"
STAY = "onsubmit='event.preventDefault()'"
PAGES = {
    "/card": HEAD + f"""<form {STAY}><input id=num autocomplete=cc-number><input id=exp autocomplete=cc-exp placeholder="MM/RR">
<input id=cvc autocomplete=cc-csc><input id=nm autocomplete=cc-name><button id=b>Zapłać</button></form></body></html>""",
    "/split": HEAD + f"""<form {STAY}><label for=num>Numer karty</label><input id=num><select id=m name=expMonth><option>--</option>
<option value=1>01</option><option value=4>04</option></select><select id=y name=expYear><option>--</option><option value=29>2029</option>
<option value=31>2031</option></select><input id=cvc name=cvv><button id=b>OK</button></form></body></html>""",
    "/addr": HEAD + f"""<form {STAY}><input id=a1 autocomplete=name><input id=a2 autocomplete="shipping street-address">
<input id=a3 autocomplete=postal-code><input id=a4 name=miasto><input id=a5 type=email name=email><button id=b>Dalej</button></form></body></html>""",
    "/form": HEAD + f"""<form {STAY}><label for=f1>Nazwa klubu</label><input id=f1 name=klub><label for=f2>Numer legitymacji</label>
<input id=f2 name=legit><input id=f3 name=pin placeholder=PIN><input id=f4 name=sms autocomplete=one-time-code><button id=b>Wyślij</button></form></body></html>""",
    "/prefilled": HEAD + f"""<form {STAY}><input name=a value=jeden><input name=c value=dwa><button id=b>OK</button></form></body></html>""",
    "/reg": HEAD + f"""<form {STAY}><input id=u name=email type=email><input id=a2 autocomplete=street-address><input id=a4 name=city>
<input id=p type=password><button id=b>Załóż konto</button></form></body></html>""",
}


class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        p = self.path.split("?")[0]
        if p == "/frame":
            b = HEAD + f"<p>Płatność</p><iframe id=fr width=600 height=120 src='http://bank.localhost:{PORT}/card'></iframe>" \
                       f"<iframe style='width:1px;height:1px' src='http://zly.localhost:{PORT}/card'></iframe></body></html>"
        else:
            b = PAGES.get(p, HEAD)
        b = b.encode(); self.send_response(200); self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)


srv = socketserver.ThreadingTCPServer(("127.0.0.1", 0), H); srv.daemon_threads = True
threading.Thread(target=srv.serve_forever, daemon=True).start(); PORT = srv.server_address[1]
sys.path.insert(0, REPO)
spec = importlib.util.spec_from_file_location("luna", os.path.join(REPO, "luna.py"))
luna = importlib.util.module_from_spec(spec); sys.modules["luna"] = luna; spec.loader.exec_module(luna)
from PyQt6.QtCore import QEventLoop, QPoint, Qt, QTimer  # noqa: E402
from PyQt6.QtGui import QGuiApplication  # noqa: E402
from PyQt6.QtTest import QTest  # noqa: E402
from PyQt6.QtWidgets import QApplication, QLineEdit, QPushButton  # noqa: E402

app = QApplication([sys.argv[0]]); app.setQuitOnLastWindowClosed(False); app.setStyleSheet(luna.full_style())


def wait(ms):
    lp = QEventLoop(); QTimer.singleShot(int(ms), lp.quit); lp.exec()


def until(fn, ms=5000):
    end = time.time() + ms / 1000
    while time.time() < end and not fn():
        wait(40)
    return bool(fn())


w = luna.Browser(); w.resize(1100, 800); w.show(); wait(300)
V = luna.VAULT[0]


def js(view, code):
    out = {}
    view.page().runJavaScript(code, 0, lambda v: out.__setitem__("v", v)); until(lambda: "v" in out)
    return out.get("v")


def tab(host, path, win=None):
    b = win or w; b.notice.hide(); b.notice.queue.clear(); b.open_url_new_tab(f"http://{host}.localhost:{PORT}{path}"); t = b.cur(); ok = []
    until(lambda: t.web is not None); t.web.loadFinished.connect(ok.append); until(lambda: ok, 15000); wait(350)
    return t.web


def tap(view, el, dx=0, dy=0):
    x, y = json.loads(js(view, f"(function(){{var r=document.getElementById('{el}').getBoundingClientRect();return JSON.stringify([r.x+12,r.y+9])}})()"))
    QTest.mouseClick(view.focusProxy() or view, Qt.MouseButton.LeftButton, Qt.KeyboardModifier.NoModifier, QPoint(int(x) + dx, int(y) + dy))
    wait(200)


def put(view, el, text):   # tylko ASCII: QTest.keyClicks wywraca się na polskich literach
    tap(view, el); QTest.keyClicks(view.focusProxy() or view, text); wait(120)


def btn(text, win=None):
    n = (win or w).notice.btns   # tylko przyciski bieżącego pytania (stare czekają na usunięcie)
    return next((b for b in (n.itemAt(i).widget() for i in range(n.count())) if b.text().startswith(text)), None)


def asked(text, win=None):
    n = (win or w).notice
    return until(lambda: n.isVisible() and text in n.text.text(), 2500)


def press(text):
    b = btn(text); check("przycisk " + text, b is not None, w.notice.text.text()); b and b.click(); wait(350)


def vals(view, *ids):
    return [js(view, f"document.getElementById('{i}').value") for i in ids]


CARD = "4111111111111111"


def main():
    # funkcje pomocnicze
    check("Luhn", luna.card_ok(CARD) and not luna.card_ok("4111111111111112") and not luna.card_ok("") and not luna.card_ok("4111 1111"))
    check("data karty", luna.card_date("4", "29") == ("04", "2029") and luna.card_date("13", "29") == ("", "") and luna.card_date("12", "2031") == ("12", "2031"))

    # karta: zapis
    v = tab("sklep", "/card")
    put(v, "num", "4111 1111 1111 1111"); put(v, "exp", "04/29"); put(v, "cvc", "987"); put(v, "nm", "Jan Testowy"); tap(v, "b")
    check("pyta o zapis karty", asked("Zapisać kartę Visa •••• 1111?"), w.notice.text.text())
    press("Zapisz"); c = (V.data.get("cards") or [{}])[0]
    check("karta zapisana", (c.get("number"), c.get("month"), c.get("year"), c.get("name")) == (CARD, "04", "2029", "Jan Testowy"), c)
    check("CVC nigdzie nie zapisany", "987" not in json.dumps({**V.data, "x": [{k: x for k, x in c.items() if k != "ts"}], "cards": []}), V.data)
    raw = V.PATH.read_bytes() if V.PATH.exists() else b""
    check("plik sejfu zaszyfrowany", raw and CARD.encode() not in raw)
    tap(v, "b"); wait(500); check("ta sama karta – bez pytania", not (w.notice.isVisible() and w.notice.btns.count()), w.notice.text.text())

    # karta: wypełnianie, zwykłe pole i listy
    v = tab("inny", "/card"); tap(v, "num")
    check("proponuje kartę", asked("Wypełnić dane karty na inny.localhost"), w.notice.text.text())
    check("nic nie wpisane przed zgodą", vals(v, "num") == [""])
    press("Visa"); r = vals(v, "num", "exp", "cvc", "nm")
    check("karta wypełniona bez CVC", r == [CARD, "04/29", "", "Jan Testowy"], r)
    v = tab("inny2", "/split"); tap(v, "num"); asked("Wypełnić dane karty"); press("Visa"); r = vals(v, "num", "m", "y", "cvc")
    check("miesiąc i rok z list", r == [CARD, "4", "29", ""], r)

    # karta w ramce operatora płatności
    v = tab("sklep2", "/frame"); x = json.loads(js(v, "(function(){var r=document.getElementById('fr').getBoundingClientRect();return JSON.stringify([r.x,r.y])})()"))
    QTest.mouseClick(v.focusProxy() or v, Qt.MouseButton.LeftButton, Qt.KeyboardModifier.NoModifier, QPoint(int(x[0]) + 40, int(x[1]) + 22)); wait(300)
    check("proponuje kartę w ramce", asked("Wypełnić dane karty"), w.notice.text.text())
    press("Visa"); got = {}
    for f in v.page().mainFrame().children():
        f.runJavaScript("document.getElementById('num').value", 0, lambda r, u=f.url().host(): got.__setitem__(u, r))
    until(lambda: len(got) == 2); check("tylko ramka, w którą wszedł użytkownik", got == {"bank.localhost": CARD, "zly.localhost": ""}, got)

    # adres
    v = tab("dostawa", "/addr")
    for i, s in (("a1", "Anna Maria Nowak"), ("a2", "Polna 1/2"), ("a3", "00-001"), ("a4", "Warszawa"), ("a5", "a@example.org")):
        put(v, i, s)
    tap(v, "b"); check("pyta o zapis adresu", asked("Zapisać adres Polna 1/2, Warszawa?"), w.notice.text.text()); press("Zapisz")
    a = (luna.addresses() or [{}])[0]
    check("adres zapisany", (a.get("first"), a.get("last"), a.get("street"), a.get("postal"), a.get("city"), a.get("email")) ==
          ("Anna Maria", "Nowak", "Polna 1/2", "00-001", "Warszawa", "a@example.org"), a)
    v = tab("dostawa2", "/addr"); check("proponuje adres", asked("formularz adresu"), w.notice.text.text()); press("Wypełnij")
    check("adres wypełniony", vals(v, "a1", "a2", "a4") == ["Anna Maria Nowak", "Polna 1/2", "Warszawa"], vals(v, "a1", "a2", "a4"))

    # formularz
    v = tab("klub", "/form"); put(v, "f1", "Orzel"); put(v, "f2", "A-77"); put(v, "f3", "4321"); put(v, "f4", "998877"); tap(v, "b")
    check("pyta o zapis formularza", asked("dane formularza ze strony klub.localhost"), w.notice.text.text()); press("Zapisz")
    f = (V.data.get("forms") or [{}])[0]
    check("bez PIN-u i kodu SMS", [(x["n"], x["l"], x["v"]) for x in f.get("fields", [])] == [("klub", "Nazwa klubu", "Orzel"), ("legit", "Numer legitymacji", "A-77")], f)
    v = tab("klub", "/form"); tap(v, "f1"); check("proponuje formularz", asked("Wypełnić ten formularz"), w.notice.text.text()); press("Wypełnij")
    check("formularz wypełniony", vals(v, "f1", "f2", "f3") == ["Orzel", "A-77", ""], vals(v, "f1", "f2", "f3"))
    v = tab("obcy", "/form"); tap(v, "f1"); wait(500); check("inna strona nie dostaje propozycji", not (w.notice.isVisible() and w.notice.btns.count()))
    v = tab("wzor", "/prefilled"); tap(v, "b"); wait(500); check("danych wpisanych przez stronę nie proponuje", not (w.notice.isVisible() and w.notice.btns.count()))

    # „Nigdy”, hasło i adres naraz
    v = tab("nigdy", "/form"); put(v, "f1", "x1"); put(v, "f2", "x2"); tap(v, "b"); asked("Zapisać dane"); press("Nigdy")
    tap(v, "b"); wait(500); check("„Nigdy” działa", not (w.notice.isVisible() and w.notice.btns.count()) and len(V.data["forms"]) == 1)
    v = tab("konto", "/reg"); put(v, "u", "b@example.org"); put(v, "a2", "Lesna 5"); put(v, "a4", "Kielce"); put(v, "p", "Haslo-testowe-1"); tap(v, "b")
    check("najpierw hasło", asked("Zapisać hasło"), w.notice.text.text()); press("Zapisz")
    check("potem adres", asked("Zapisać adres Lesna 5"), w.notice.text.text()); press("Zapisz")
    check("oba zapisane", len(V.logins()) == 1 and len(luna.addresses()) == 2)

    # tryb prywatny i wyłącznik
    p = luna.Browser(private=True); p.resize(1000, 700); p.show(); wait(300)
    v = tab("priv", "/form", p); put(v, "f1", "tajne1"); put(v, "f2", "tajne2"); tap(v, "b"); wait(600)
    check("okno prywatne nie zapisuje", not (p.notice.isVisible() and p.notice.btns.count()) and "tajne1" not in json.dumps(V.data)); p.close()
    w.store.set_feature("autofill", False); v = tab("off", "/card"); tap(v, "num"); wait(500)
    check("wyłączone – bez propozycji", not (w.notice.isVisible() and w.notice.btns.count())); w.store.set_feature("autofill", True)

    # pęk kluczy
    d = luna.KeychainDialog(w); d.show(); wait(200)
    text = [d.list.item(i).text() for i in range(d.list.count())]
    check("wszystkie rodzaje na liście", [x for x in text if "(" in x] == ["Hasła (1)", "Karty (1)", "Adresy (2)", "Formularze (1)"], text)
    check("numer karty zakryty na liście", not any("4111" in x for x in text))
    SHOTS and d.grab().save(os.path.join(SHOTS, "pek.png"))

    def in_record():
        m = app.activeModalWidget(); e = [x for x in m.findChildren(QLineEdit)]
        check("numer karty zakryty w szczegółach", e[1].echoMode() == QLineEdit.EchoMode.Password)
        next(b for b in m.findChildren(QPushButton) if b.text() == "Pokaż").click()
        check("Pokaż odsłania", e[1].echoMode() == QLineEdit.EchoMode.Normal and e[1].text() == CARD)
        SHOTS and m.grab().save(os.path.join(SHOTS, "karta.png"))
        [b for b in m.findChildren(QPushButton) if b.text() == "Kopiuj"][1].click()
        check("kopiowanie numeru jak hasła", luna.SECRET_CLIP[0] == CARD == QGuiApplication.clipboard().text())
        e[2].setText("99/99"); next(b for b in m.findChildren(QPushButton) if b.text() == "Zapisz").click()
        check("zła data odrzucona", m.isVisible()); e[2].setText("05/30"); e[0].setText("Moja")
        next(b for b in m.findChildren(QPushButton) if b.text() == "Zapisz").click()
    QTimer.singleShot(300, in_record); i = text.index("Karty (1)") + 1; d.open(d.list.item(i))
    check("zmiana karty zapisana", V.data["cards"][0]["month"] == "05" and V.data["cards"][0]["label"] == "Moja", V.data["cards"])
    luna.clear_secret(); d.search.setText("polna"); wait(50); check("szukanie", d.list.count() == 2, d.list.count()); d.search.clear()
    luna.luna_confirm = lambda *a, **k: True
    for i in range(d.list.count()):
        d.list.item(i).setSelected(True)
    d.remove(); check("usuwanie wszystkiego", not any(V.data[k] for k in ("logins", "cards", "addresses", "forms")) and V.data.get("deleted"), V.data)
    check("pusty stan", d._pstack.currentIndex() == 1); d.close()
    again = luna.Vault(); check("po ponownym wczytaniu też pusto", not again.data.get("cards") and not again.data["logins"])

    # lista podmieniona, zanim padła odpowiedź; ustawienia po zmianach w pęku
    v = tab("klub2", "/form"); put(v, "f1", "Sokol"); put(v, "f2", "B-1"); tap(v, "b"); asked("dane formularza")
    V.data["forms"] = []; press("Zapisz"); check("zapis trafia do bieżącej listy", len(V.data["forms"]) == 1, V.data["forms"])
    luna.addresses().append({"label": "Biuro", "street": "Prosta 9"}); s = luna.SettingsDialog(w.store, None, w); page = luna.page_passwords(s)
    lists = page.findChildren(luna.QListWidget); before = [x.count() for x in lists]; old = luna.KeychainDialog
    luna.KeychainDialog = type("K", (), {"__init__": lambda s, b: None, "exec": lambda s: V.data.__setitem__("addresses", [])})
    next(b for b in page.findChildren(QPushButton) if b.text().startswith("Pęk kluczy")).click(); luna.KeychainDialog = old
    check("ustawienia odświeżają adresy", 1 in before and all(x.count() == 0 for x in lists), (before, [x.count() for x in lists])); s.close()

    # skopiowane hasło nie idzie na telefon
    sent = []
    L = next((c for c in vars(luna).values() if isinstance(c, type) and "_clip_changed" in vars(c)), None)
    class Fake:
        link = type("X", (), {"clip_to": lambda s, p, t: sent.append(t)})(); _clip_ignore = ""
        on = lambda s: True; feat = lambda s, k: True; peers = lambda s: ["tel"]; reachable = lambda s, p: True; _bg = lambda s, f, *a: f()
    k = Fake(); luna.copy_secret("tajne-haslo"); L._clip_changed(k); QGuiApplication.clipboard().setText("zwykły tekst"); L._clip_changed(k)
    check("na telefon idzie tekst, a nie hasło", sent == ["zwykły tekst"], sent)
    finish()


def run():
    try:
        main()
    except Exception:
        import traceback
        traceback.print_exc(); check("wyjątek", False); finish()


QTimer.singleShot(0, run); app.exec()
