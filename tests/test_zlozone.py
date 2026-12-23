"""Testy złożone prawdziwej Luny: losowe ciągi działań, awarie i uszkodzone pliki, obciążenie, trudne formularze, prywatność,
synchronizacja. Tymczasowy dom, tylko 127.0.0.1, bez okien na ekranie (platforma „offscreen”).

python -I tests/test_zlozone.py                    wszystkie części (każda w osobnym procesie, najwyżej 3 naraz)
python -I tests/test_zlozone.py losowe 7           jedna część (losowe: z podanym ziarnem i liczbą kroków)
python -I tests/test_zlozone.py --lista            nazwy części
"""
import collections
import gc
import http.server
import importlib.util
import json
import os
import random
import re
import shutil
import socketserver
import subprocess
import sys
import tempfile
import threading
import time

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUNS = [("losowe", "1"), ("losowe", "2"), ("losowe", "3"), ("losowe", "4"), ("regresje",), ("ubijanie", "1"), ("pliki",), ("blokady",), ("obciazenie",),
        ("strony",), ("formularze",), ("prywatne",), ("synchronizacja",), ("urzadzenia",)]
LIMIT = 170   # s na jedną część (zwykle do minuty)


def run_all(names):
    todo = [r for r in RUNS if not names or r[0] in names]; live, bad = [], []
    while todo or live:
        while todo and len(live) < 3:
            r = todo.pop(0); out = tempfile.TemporaryFile()
            live.append((r, time.time(), out, subprocess.Popen([sys.executable, "-I", os.path.abspath(__file__), *r], stdout=out, stderr=subprocess.STDOUT)))
        time.sleep(.2)
        for job in list(live):
            r, t0, out, p = job
            if p.poll() is None:
                continue
            live.remove(job); out.seek(0); lines = out.read().decode("utf-8", "replace").splitlines(); out.close()
            last = next((x for x in reversed(lines) if " sprawdzeń, " in x), "przerwane bez podsumowania")
            print(f"{'ok  ' if p.returncode == 0 else 'BŁĄD'} {' '.join(r):<18} {time.time() - t0:5.0f} s   {last}", flush=True)
            if p.returncode:
                bad.append(" ".join(r)); print("\n".join("     " + x for x in lines if "ERROR:" not in x and not x.startswith("ok "))[-6000:], flush=True)
    print("Wszystko w porządku" if not bad else "Nie przeszły: " + ", ".join(bad)); sys.exit(1 if bad else 0)


if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace"); sys.stderr.reconfigure(encoding="utf-8", errors="replace")
KNOWN = list(dict.fromkeys(r[0] for r in RUNS))
if "--lista" in sys.argv:
    print("\n".join(KNOWN)); sys.exit()
if len(sys.argv) < 2 or (len(sys.argv) > 2 and all(a in KNOWN for a in sys.argv[1:])):
    run_all(sys.argv[1:])
PART, ARGS = sys.argv[1], sys.argv[2:]
CHILD = PART.startswith("_")   # proces pomocniczy (ubijany albo sprawdzający start) – dom podaje rodzic
TMP = ARGS[0] if CHILD else tempfile.mkdtemp(prefix="luna_zl_")
os.environ["USERPROFILE"] = os.environ["HOME"] = TMP
os.environ.update(LUNA_NO_WELCOME="1", LUNA_NO_SOUND="1", QT_QPA_PLATFORM=os.environ.get("LUNA_TEST_PLATFORM", "offscreen"),
                  QTWEBENGINE_CHROMIUM_FLAGS="--disable-gpu --process-per-site --host-resolver-rules=\"MAP * 127.0.0.1\"", QT_LOGGING_RULES="*=false")
sys.argv = [sys.argv[0]]
RES = {"n": 0, "fail": []}


def check(name, cond, detail=""):
    RES["n"] += 1
    if not cond:
        RES["fail"].append(name)
    print(("ok   " if cond else "FAIL ") + name, "" if cond else str(detail)[:1500], flush=True)
    return bool(cond)


def finish():
    print("%d sprawdzeń, %d błędów" % (RES["n"], len(RES["fail"])), RES["fail"][:20] or "", flush=True)
    code = 1 if RES["fail"] else 0
    if not CHILD:   # procesy silnika trzymają jeszcze pliki profilu – sprzątanie, ile się da
        shutil.rmtree(TMP, ignore_errors=True)
    os._exit(code)


_wd = threading.Timer(LIMIT, lambda: (check("część zmieściła się w czasie", False), __import__("faulthandler").dump_traceback(), finish()))
_wd.daemon = True; _wd.start()

# --- lokalny serwer: strona zależy od ścieżki ---
HEAD = "<!doctype html><html lang=pl><head><meta charset=utf-8><title>%s</title></head><body>"
STAY = "onsubmit='event.preventDefault()'"
PAGES, HITS = {}, collections.Counter()


class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        p = self.path.split("?")[0]; HITS[p] += 1
        if p == "/wolna":   # strona wczytuje się bardzo długo
            try:
                self.send_response(200); self.send_header("Content-Type", "text/html"); self.end_headers()
                for _ in range(100):
                    self.wfile.write(b"<p>x</p>"); self.wfile.flush(); time.sleep(.1)
            except OSError:
                pass
            return
        b = PAGES.get(p, HEAD % p[1:] + f"<h1>{p[1:]}</h1></body></html>").replace("%PORT%", str(PORT)).encode()
        try:
            self.send_response(200 if p != "/favicon.ico" else 404); self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(b))); self.end_headers(); self.wfile.write(b)
        except OSError:
            pass


srv = socketserver.ThreadingTCPServer(("127.0.0.1", 0), H); srv.daemon_threads = True
threading.Thread(target=srv.serve_forever, daemon=True).start(); PORT = srv.server_address[1]

sys.path.insert(0, REPO)
spec = importlib.util.spec_from_file_location("luna", os.path.join(REPO, "luna.py"))
luna = importlib.util.module_from_spec(spec); sys.modules["luna"] = luna; spec.loader.exec_module(luna)
from pathlib import Path  # noqa: E402
from PyQt6.QtCore import QCoreApplication, QEvent, QEventLoop, QPoint, Qt, QTimer, QUrl  # noqa: E402
from PyQt6.QtNetwork import QNetworkAccessManager, QNetworkRequest  # noqa: E402
from PyQt6.QtTest import QTest  # noqa: E402
from PyQt6.QtWidgets import QApplication, QLineEdit, QPushButton, QTabBar  # noqa: E402

HOME = Path(TMP); ERRORS = []
luna.install_error_guard(); _hook = sys.excepthook


def _err(t, v, tb):
    import traceback
    ERRORS.append("".join(traceback.format_exception(t, v, tb))[-1500:]); _hook(t, v, tb)


sys.excepthook = _err
_req = luna.Store._request   # Luna w testach nie wychodzi do sieci: żądania programu idą na lokalny, pusty port
luna.Store._request = lambda self, url, timeout=8000: _req(self, "http://127.0.0.1:9/", 500)
luna.Store.http = lambda self, url, cb, headers=None, timeout=12000, raw=False: None
luna.adblock.AdBlock.maybe_update = lambda self, *a: None
luna.Updater.available = lambda self: False
luna.DownloadManager.folder = lambda self: str(HOME / "Pobrane")   # nie prawdziwy folder Pobrane
app = QApplication([sys.argv[0]]); app.setQuitOnLastWindowClosed(False)


def wait(ms):
    lp = QEventLoop(); QTimer.singleShot(int(ms), lp.quit); lp.exec()


def until(fn, ms=5000):
    end = time.time() + ms / 1000
    while time.time() < end and not fn():
        wait(25)
    return bool(fn())


def flush_deleted():
    QCoreApplication.sendPostedEvents(None, QEvent.Type.DeferredDelete); QCoreApplication.processEvents()


def js(view, code, world=0):
    out = {}
    view.page().runJavaScript(code, world, lambda v: out.__setitem__("v", v)); until(lambda: "v" in out)
    return out.get("v")


def U(host, path):
    return f"http://{host}.localhost:{PORT}{path}"


def no_errors(name="bez wyjątków"):
    log = luna.ERROR_LOG.read_text(encoding="utf-8", errors="replace") if luna.ERROR_LOG.exists() else ""
    ok = check(name, not ERRORS and "Traceback" not in log, (ERRORS or [log])[0]); ERRORS.clear(); return ok


def everything_on_disk(root=None):
    """(ścieżka, treść) wszystkich plików w domu testu – także profil silnika."""
    for p in Path(root or HOME).rglob("*"):
        if p.is_file():
            try:
                yield p, p.read_bytes()
            except OSError:
                pass


def window(private=False):
    if private:
        w.new_window(True); b = luna.WINDOWS[-1]
    else:
        b = luna.Browser(); b.show()
    b.resize(1100, 800); wait(150)
    return b


def tab(url, win=None):
    b = win or w; b.notice.hide(); b.notice.queue.clear(); b.open_url_new_tab(url); t = b.cur(); ok = []
    until(lambda: t.web is not None); t.web.loadFinished.connect(ok.append); until(lambda: ok, 15000); wait(250)
    return t


def tap(view, el, root="document"):
    x, y = json.loads(js(view, f"(function(){{var r={root}.getElementById('{el}').getBoundingClientRect();return JSON.stringify([r.x+12,r.y+9])}})()"))
    QTest.mouseClick(view.focusProxy() or view, Qt.MouseButton.LeftButton, Qt.KeyboardModifier.NoModifier, QPoint(int(x), int(y))); wait(120)


def put(view, el, text, root="document"):   # tylko ASCII: QTest.keyClicks wywraca się na polskich literach (wada narzędzia)
    tap(view, el, root); QTest.keyClicks(view.focusProxy() or view, text); wait(80)


def asked(text, win=None, ms=2500):
    n = (win or w).notice
    return until(lambda: n.isVisible() and n.btns.count() and text in n.text.text(), ms)


def quiet(win=None, ms=600):
    """Nie ma żadnego pytania z przyciskami."""
    n = (win or w).notice; wait(ms)
    return not (n.isVisible() and n.btns.count())


def press(text, win=None):
    n = (win or w).notice.btns
    b = next((b for b in (n.itemAt(i).widget() for i in range(n.count())) if b.text().startswith(text)), None)
    if check("jest przycisk " + text, b is not None, (win or w).notice.text.text()):
        b.click(); wait(250)


# ------------------------------------------------------------------ losowe ciągi działań ze sprawdzaniem niezmienników
class Losowe:
    HOSTS = ["a", "b", "c", "d"]

    def __init__(self, seed, steps):
        self.r = random.Random(seed); self.steps = steps; self.n = 0; self.log = []; self.modal = None; self.bad = set()
        r = self.r
        names = ["Praca", "Dom", "Zakupy", "Hobby", "Łódź ś"]
        luna.QInputDialog.getText = staticmethod(lambda *a, **k: (r.choice(names), r.random() < .85))
        luna.QInputDialog.getItem = staticmethod(lambda p, t, l, items, *a: (r.choice(list(items) + names), r.random() < .85))
        luna.QMessageBox.question = staticmethod(lambda *a, **k: luna.QMessageBox.StandardButton.Yes)
        luna.luna_prompt = lambda *a, **k: r.choice(names + [None]); luna.luna_confirm = lambda *a, **k: True
        luna.QMenu.exec = lambda m, *a: self.menu(m)

    SAFE = ("Przypnij", "Odepnij", "Nowa karta", "Przenieś", "Nowa grupa", "Usuń z grupy", "Bez kontenera", "Nowy kontener", "Kontener",
            "Praca", "Dom", "Zakupy", "Hobby", "Łódź", "Ogólna", "Wybierz stronę", "Zamień", "Układ", "Przewijaj", "Odłącz", "Zamknij", "Za godzinę",
            "Bez przyp", "Uśpij", "s1", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9", "Zmień nazwę", "Rozgrupuj", "Nowa przestrzeń")

    def menu(self, m):
        """Zamiast pokazywać menu – losowa, bezpieczna pozycja (także z podmenu)."""
        acts, todo = [], [m]
        while todo:
            for a in todo.pop().actions():
                if a.menu() is not None:
                    a.isEnabled() and todo.append(a.menu())
                elif a.isEnabled() and a.text().startswith(self.SAFE) and not (a.text().startswith("Zamknij") and any(len(b.all_tabs()) < 2 for b in self.wins())):
                    acts.append(a)
        if acts:
            a = self.r.choice(acts); self.log[-1] += f" → {a.text()}"; a.trigger()

    def wins(self):
        return [b for b in luna.browser_windows() if b.isVisible()]

    def url(self, b):
        self.n += 1
        return U("priv" if b.private else self.r.choice(self.HOSTS), f"/s{self.n}{'tajne' if b.private else ''}")

    @staticmethod
    def pages(b):
        """Wszystkie strony okna: wczytane, czekające i w podziałach (do sprawdzenia, czy nic nie zginęło)."""
        c = collections.Counter()
        for t in b.all_tabs():
            if t.pending:
                sp = t.pending_split or {}
                c.update([t.pending] + ([sp["url"]] if sp.get("url") else []) + (sp.get("more") or []))
            for v in t.views():
                u = v.url().toString() or v.page().requestedUrl().toString()
                c[u] += 1
        return c

    def settle(self, b):
        """Czeka, aż wszystkie strony okna mają adres (nowa strona dostaje go chwilę po setUrl)."""
        until(lambda: all(v.url().toString() for t in b.all_tabs() for v in t.views()), 4000)

    # --- działania: (waga, nazwa, czy może ubyć stron) ---
    def step(self):
        r = self.r; b = r.choice(self.wins()); tabs = b.all_tabs(); t = b.cur(); o = r.choice(tabs); act = r.choice(self.ACTS)
        self.log.append(f"{'P' if b.private else 'G' if b.primary else 'O'}:{act}[{tabs.index(o)}/{len(tabs)}]")
        keep = act in self.KEEP; before = None
        if keep:
            self.settle(b); before = self.pages(b)
        getattr(self, "do_" + act)(b, t, o)
        if keep:
            self.settle(b); after = self.pages(b); lost = before - after
            self.inv(f"{act}: żadna strona nie ginie", not lost, dict(lost))
        wait(r.choice([0, 0, 5, 20, 60]))

    def do_new(self, b, t, o):
        b.new_tab()

    def do_go(self, b, t, o):
        (t if t.on_home() and not t.sides else b.new_tab()).go(self.url(b))

    def do_link(self, b, t, o):
        cs = b.containers(); b.open_url_new_tab(self.url(b), self.r.choice([""] + [c["id"] for c in cs]))

    def do_close(self, b, t, o):
        if len(b.all_tabs()) > 1:
            b.close_tab(self.r.choice([t, o]))

    def do_close_restore(self, b, t, o):
        self.settle(b)
        if len(b.all_tabs()) < 2 or not o.saved()[0]:
            return
        before = (self.pages(b), o.container, o.group, o.pinned, o.ws); b.close_tab(o); wait(self.r.choice([0, 40])); b.restore_closed()
        self.settle(b); n = b.cur(); after = (self.pages(b), n.container, n.group, n.pinned, n.ws)
        self.inv("zamknięta karta wraca taka sama", before == after, (before, after))

    def do_restore(self, b, t, o):
        b.restore_closed()

    def do_split(self, b, t, o):
        b.split_current()

    def do_split_tab(self, b, t, o):
        if o is not t and t.main is not None and not t.on_home():
            self.r.choice([b.split_with_tab, b.add_tab_as_side])(t, o)

    def do_split_drop(self, b, t, o):
        b.split_drop(t, o, self.r.choice([0, 1, 2]), self.r.random() < .4)

    def do_side(self, b, t, o):
        if t.sides:
            s = self.r.choice(t.sides)
            self.r.choice([lambda: t.detach_side(s), lambda: t.swap_split(s), t.turn_split, lambda: t.set_active_side(s), lambda: t.set_scroll_sync(not t.scroll_sync),
                           t.add_side])()

    def do_side_load(self, b, t, o):
        if t.sides:
            s = next((s for s in t.sides if s.view is None), None)
            if s is not None:
                t.load_side(s, self.url(b))

    def do_side_close(self, b, t, o):
        if t.sides:
            t.close_side(self.r.choice(t.sides))

    def do_pin(self, b, t, o):
        b.pin_tab(o, not o.pinned)

    def do_move(self, b, t, o):
        b.bar.moveTab(b.stack.indexOf(o), self.r.randrange(len(b.all_tabs())))

    def do_activate(self, b, t, o):
        b.activate(o)

    def do_cycle(self, b, t, o):
        b.cycle_tab(self.r.choice([-1, 1]))

    def do_menu(self, b, t, o):
        b.tab_menu(o, QPoint(5, 5))

    def do_group_menu(self, b, t, o):
        g = b.groups()
        if g:
            b.group_menu(self.r.choice(g), QPoint(5, 5))

    def do_group(self, b, t, o):
        b.group_dialog(o)

    def do_container(self, b, t, o):
        b.container_menu(QPoint(5, 5), self.r.choice([None, o]))

    def do_ws(self, b, t, o):
        self.r.choice([b.new_ws, b.rename_ws, lambda: b.switch_ws(self.r.choice(b.workspaces())), lambda: b.move_to_ws(o, self.r.choice(b.workspaces()))])()

    def do_ws_delete(self, b, t, o):
        if self.r.random() < .3:
            b.delete_ws()

    def do_sleep(self, b, t, o):
        b.sleep_now(o)

    def do_sleep_all(self, b, t, o):
        for x in b.all_tabs():
            x.last_active -= 99999
        b._sleep_tick()

    def do_home(self, b, t, o):
        b.go_home()

    def do_nav(self, b, t, o):
        b.nav(self.r.choice(["back", "forward", "reload"]))

    def do_fullscreen(self, b, t, o):
        b.toggle_fullscreen()

    def do_max(self, b, t, o):
        b.toggle_max()

    def do_compact(self, b, t, o):
        b.toggle_compact()

    def do_feature(self, b, t, o):
        k = self.r.choice(["vertical_tabs", "vertical_tabs", "workspaces", "tab_preview", "assistant", "webapps", "later_tabs"])
        b.store.set_feature(k, not b.store.feature(k))

    def do_popup(self, b, t, o):
        b.toggle_tab_popup(); wait(40); it = b.tabpanel.tree.topLevelItem(0)
        if it is not None and b.tabpanel.isVisible():
            b.tabpanel._clicked(it)

    def do_palette(self, b, t, o):
        b.palette(); p = b._palette; p.edit.setText(self.r.choice(["", "s1", "s2", "nowa karta", "podziel", "przywroc zam", "tryb komp", "pelny", "karty i gr"])); wait(5)
        ok = [i for i, e in enumerate(p.shown) if e["kind"] in ("tab", "hist") or e["title"] in ("Nowa karta", "Podziel ekran", "Przywróć zamkniętą kartę",
              "Tryb kompaktowy – przełącz", "Pełny ekran", "Karty i grupy", "Powiększ", "Pomniejsz")]
        if ok:
            i = self.r.choice(ok); self.log[-1] += " → " + p.shown[i]["title"]; p.choose(p.list.item(i)); wait(5)
        else:
            p.hide()

    def do_search(self, b, t, o):
        b.search_tabs(); s = b._tab_search; s.edit.setText(self.r.choice(["s", "s1", "s2", "zz"])); wait(5)
        s.choose(s.list.item(0)) if s.tabs else s.hide()

    def do_burger(self, b, t, o):
        b.burger_menu(); self.r.choice([b.key_menu, b.shield_menu])()

    def do_hover(self, b, t, o):
        b._tab_hover(b.stack.indexOf(o)); wait(5); b._tab_hover(-1)

    def do_layout(self, b, t, o):
        if b.private:   # zapisanie układu to wyraźne polecenie zapisu – także z okna prywatnego
            return
        b.save_layout() if t.sides else (b.layouts() and b.open_layout(self.r.choice(b.layouts())))

    def do_later(self, b, t, o):
        b.postpone_tab(o, self.r.choice(["hour", "evening"]))

    def do_window(self, b, t, o):
        if len(self.wins()) < 4:
            b.new_window(self.r.random() < .5); luna.WINDOWS[-1].resize(900, 700)

    def do_window_close(self, b, t, o):
        x = [x for x in self.wins() if not x.primary]
        if x:
            self.r.choice(x).close()

    def do_settings(self, b, t, o):
        QTimer.singleShot(30, self.close_modal); self.r.choice([b.open_settings, b.show_history, b.show_keychain, b.task_manager])()

    def close_modal(self):
        m = app.activeModalWidget()
        if m is not None:
            m.close(); QTimer.singleShot(30, self.close_modal)

    WEIGHTS = {"new": 3, "go": 8, "link": 8, "close": 5, "close_restore": 5, "restore": 3, "split": 5, "split_tab": 6, "split_drop": 6, "side": 7, "side_load": 5,
               "side_close": 2, "pin": 4, "move": 4, "activate": 6, "cycle": 3, "menu": 8, "group_menu": 2, "group": 2, "container": 3, "ws": 5, "ws_delete": 2,
               "sleep": 4, "sleep_all": 2, "home": 2, "nav": 3, "fullscreen": 1, "max": 1, "compact": 1, "feature": 3, "popup": 2, "palette": 4, "search": 3, "burger": 1,
               "hover": 2, "layout": 2, "later": 1, "window": 2, "window_close": 1, "settings": 1}
    ACTS = [k for k, n in WEIGHTS.items() for _ in range(n)]
    KEEP = {"split", "split_tab", "split_drop", "side", "pin", "move", "activate", "cycle", "group", "sleep", "sleep_all", "fullscreen", "max", "compact", "feature",
            "popup", "search", "hover", "restore", "new", "ws"}

    # --- niezmienniki ---
    def inv(self, name, ok, detail=""):
        if not ok and name not in self.bad:   # ten sam błąd tylko raz na przebieg
            self.bad.add(name); check(name, False, f"krok {len(self.log)}: {detail}\n   ostatnie działania: {self.log[-12:]}")
        return ok

    def invariants(self):
        owned = set()
        for b in self.wins():
            tabs = b.all_tabs(); bar = b.bar
            self.inv("pasek i stos kart mają tyle samo kart", bar.count() == len(tabs) > 0, (bar.count(), len(tabs)))
            self.inv("pasek i stos wskazują tę samą kartę", bar.currentIndex() == b.stack.currentIndex(), (bar.currentIndex(), b.stack.currentIndex()))
            for i, t in enumerate(tabs):
                txt = "" if t.pinned else (t.title_text[:26] or None)
                self.inv("tytuł na pasku należy do karty", txt is None or bar.tabText(i) == txt, (i, bar.tabText(i), t.title_text, t.pinned))
                self.inv("krzyżyk mają tylko nieprzypięte karty", (bar.tabButton(i, QTabBar.ButtonPosition.RightSide) is None) == t.pinned, (i, t.pinned))
                self.inv("karta zna swoje okno", t.browser is b and t.window() is b)
                self.inv("kontener karty jest prywatny tylko w oknie prywatnym", (t.container == luna.PRIVATE) == b.private, t.container)
                for v in t.views():
                    owned.add(v); self.inv("strona należy do swojej karty", v.owner is t and v.window() is b, (i, v.owner))
                    self.inv("strona jest w profilu swojej karty", v.container == t.container and v.page().profile().isOffTheRecord() == b.private, (v.container, t.container))
                if t.sides is not None:
                    self.inv("podział ma 2–3 strony", t.split is not None and 2 <= len(t.sides) <= 3 and t.split.count() == len(t.sides), len(t.sides))
                    self.inv("główna strona to pierwsza strona podziału", t.main is t.sides[0].view)
                    self.inv("kolejność stron podziału jak na ekranie", [t.split.widget(k) for k in range(t.split.count())] == t.sides)
                    self.inv("aktywna strona podziału istnieje", 0 <= t._act < len(t.sides), t._act)
                    self.inv("aktywna ramka tylko na aktywnej stronie", [bool(s.property("active")) for s in t.sides] == [k == t._act for k in range(len(t.sides))])
                else:
                    self.inv("bez podziału nie ma pozostałości podziału", t.split is None and not t.scroll_sync)
            c = b.cur(); self.inv("bieżąca karta nie śpi", not c.asleep and not c.pending, (c.asleep, c.pending))
            for d in b._closed:
                if d["view"] is not None:
                    owned.add(d["view"])
            self.inv("najwyżej 10 zamkniętych kart w pamięci", len(b._closed) <= 10)
            # po uspokojeniu (zmiany kart są zbierane przez 30 ms)
            if not b._tabs_t.isActive():
                self.inv("widoczne są karty bieżącej przestrzeni", [bar.isTabVisible(i) for i in range(bar.count())] == [b.in_view(t) for t in tabs], b.ws)
                self.inv("bieżąca karta jest w bieżącej przestrzeni", b.in_view(c), (c.ws, b.ws))
                self.inv("przestrzenie kart są na liście", all(t.ws in b.workspaces() for t in tabs), [t.ws for t in tabs])
                if b.primary:
                    s = b.store.settings["session"]; self.inv("sesja ma wszystkie karty okna", len(s["tabs"]) == len(tabs), (len(s["tabs"]), len(tabs)))
        self.inv("karty prywatne nie trafiają do ustawień", "tajne" not in json.dumps(w.store.settings) + json.dumps(w.store.history) + json.dumps(w.store.recent))
        for x in app.topLevelWidgets():   # karta albo strona bez okna
            self.inv("żadna karta ani strona nie zostaje bez okna", not (isinstance(x, (luna.Tab, luna.SplitSide, luna.WebView)) and x.isVisible()), type(x).__name__)
        self.inv("bez wyjątków", not ERRORS, ERRORS[:1]); ERRORS.clear()
        return owned

    def run(self):
        for i in range(self.steps):
            self.step(); self.invariants()
            if len(self.bad) > 6:
                break
            if i % 60 == 59:   # na dysku też nic prywatnego; pamięć bez osieroconych stron
                w.store.save_settings(); flush_deleted(); gc.collect()
                self.inv("na dysku nie ma kart prywatnych", not any(b"tajne" in d for p, d in everything_on_disk() if ".luna_profile" not in str(p)))
        for b in self.wins():
            self.settle(b)
        # zamknięcie i ponowne otwarcie: te same karty w tej samej kolejności i układzie
        for b in self.wins():
            b.primary or b.close()
        wait(100); w.store.set_feature("restore_tabs", True); self.invariants(); want = w.session_data(); st = w.store
        w.close(); flush_deleted(); saved = json.loads(luna.SETTINGS.read_text(encoding="utf-8"))
        check("zapisana sesja = karty okna", saved["session"] == want and saved["running"] is False, (saved["session"], want))
        again = luna.Browser(); again.show(); wait(300); got = again.session_data()
        key = lambda s: sorted(json.dumps({k: v for k, v in t.items() if k != "title"}, sort_keys=True) for t in s["tabs"])
        check("po ponownym uruchomieniu te same karty", key(got) == key(want), (len(got["tabs"]), len(want["tabs"]), [x for x in key(want) if x not in key(got)][:3]))
        check(f"losowe działania: {len(self.log)} kroków bez naruszeń", not self.bad, self.bad)
        no_errors()


def czesc_losowe():
    seed = int(ARGS[0]) if ARGS else 1; steps = int(ARGS[1]) if len(ARGS) > 1 else 1000
    Losowe(seed, steps).run()


# ------------------------------------------------------------------ zabijanie procesu w trakcie zapisu
def files():
    return {"kafelki": luna.DATA, "ostatnie": luna.RECENT, "historia": luna.HIST, "ustawienia": luna.SETTINGS, "zakładki": luna.BOOKMARKS,
            "zakreślenia": luna.HIGHLIGHTS, "czytelnia": luna.READLATER}


def sample(gen, n=400):
    """Dane pokolenia gen – duże, żeby zapis trwał i dało się go przerwać w połowie."""
    return {"kafelki": [{"name": f"Żółw {i}", "url": f"https://k{i}.pl/", "g": gen} for i in range(n)],
            "ostatnie": [{"name": f"o{i}", "url": f"https://o{i}.pl/", "g": gen} for i in range(8)],
            "historia": [{"name": f"Strona {i}", "url": f"https://h{i}.pl/", "t": 1700000000 + i, "g": gen} for i in range(1000)],
            "ustawienia": {"gen": gen, "features": {"restore_tabs": True}, "tour_seen": True, "workspaces": ["Ogólna", "Praca"], "running": True, "page_notes": {f"n{i}": "ą" * 60 for i in range(n)},
                           "session": {"tabs": [{"url": U("a", f"/k{i}"), "title": f"k{i}", "ws": "Ogólna", "group": "", "container": ""} for i in range(12)], "current": 3}},
            "zakładki": [{"title": f"z{i}", "url": f"https://z{i}.pl/", "folder": "Luna", "g": gen} for i in range(n)],
            "zakreślenia": {f"https://s{i}.pl/": [{"id": str(i), "text": "ż" * 50, "color": "#fff176", "g": gen}] for i in range(n)},
            "czytelnia": [{"id": f"{i:012x}", "url": f"https://c{i}.pl/", "title": f"c{i}", "t": 1, "read": False, "g": gen} for i in range(n)]}


def use(store, d, gen):
    """Dane d przez zwykłe drogi zapisu Luny."""
    store.items, store.recent, store.history = d["kafelki"], d["ostatnie"], d["historia"]; store.settings.update(d["ustawienia"]); store._hist_dirty = True
    store.save(); store._write(luna.RECENT, store.recent); store.save_settings()
    luna.Bookmarks._items = d["zakładki"]; luna.Bookmarks.save(); luna.Highlights._data = d["zakreślenia"]; luna.Highlights.save()
    rl = luna.ReadLater.get(); rl.items = d["czytelnia"]; rl.save()
    v = luna.VAULT[0]; v.data["logins"] = [{"origin": f"https://l{i}.pl", "user": "u", "pw": f"p{gen}", "ts": gen} for i in range(300)]; v.save()


def load(f):
    try:
        return json.loads(f.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return [{}]   # zniszczony


def gen_of(d):
    """Pokolenie danych (najnowsze wśród wpisów; nic nieznaczące 0, gdy danych nie ma)."""
    if isinstance(d, dict) and "gen" in d:
        return d["gen"]
    return max([x.get("g", 0) for x in ([v[0] for v in d.values() if v] if isinstance(d, dict) else d)] or [0])


def czesc_pisarz():
    """Proces do ubicia: zapisuje kolejne pokolenia danych i zgłasza każde ukończone."""
    st = luna.Store(); gen = int(ARGS[1])
    while True:
        gen += 1; use(st, sample(gen), gen); print("GEN", gen, flush=True)


def child(*args):
    return subprocess.Popen([sys.executable, "-I", os.path.abspath(__file__), *map(str, args)], stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, encoding="utf-8")


def czesc_start():
    """Zwykły start na danych z folderu – stan po starcie na wyjście."""
    global w
    w = luna.Browser(); w.show(); wait(1200); st = w.store
    print("STAN", json.dumps({"tabs": [d["url"] for d in w.session_data()["tabs"]], "items": len(st.items), "hist": len(st.history), "logins": len(luna.VAULT[0].logins()),
          "books": len(luna.Bookmarks.items()), "notice": w.notice.text.text(), "errors": ERRORS, "failed": sorted(luna.LOAD_FAILED)}), flush=True)
    os._exit(0)


def started(home):
    p = child("_start", home); out = p.communicate(timeout=60)[0]
    return next((json.loads(x[5:]) for x in out.splitlines() if x.startswith("STAN ")), None)


def czesc_ubijanie():
    r = random.Random(int(ARGS[0]) if ARGS else 1); home = HOME / "dom"; home.mkdir(); done = 0; torn = 0
    path = lambda p: home / p.name
    for n in range(14):
        p = child("_pisarz", home, done); first = p.stdout.readline(); got = int(first.split()[1]) if first.startswith("GEN") else -1
        lines = []; th = threading.Thread(target=lambda: lines.extend(p.stdout)); th.start()
        time.sleep(r.uniform(0, .6)); p.kill(); p.wait(); th.join(); got = max([got] + [int(x.split()[1]) for x in lines if x.startswith("GEN") and x.endswith("\n")])
        bad = []
        for name, f in files().items():
            try:
                g = gen_of(json.loads(path(f).read_text(encoding="utf-8")))
                if not got <= g <= got + 1:
                    bad.append((name, g, got))
            except Exception as e:
                bad.append((name, repr(e)[:100]))
        try:
            v = json.loads(luna._dpapi(path(luna.Vault.PATH).read_bytes(), False)) if luna.VAULT[0].mode == "dpapi" else {"logins": [{"ts": got}] * 300}
            if len(v["logins"]) != 300 or not got <= v["logins"][0]["ts"] <= got + 1:
                bad.append(("sejf", v["logins"][0]["ts"], got))
        except Exception as e:
            bad.append(("sejf", repr(e)[:100]))
        torn += len(list(home.glob(".luna*.tmp"))); check(f"ubicie {n + 1} (pokolenie {got}): wszystkie pliki całe i najnowsze", got > 0 and not bad, bad); done = got + 1
    print(f"     (przerwanych zapisów w trakcie: {torn})")
    s = started(home)
    check("start po ubiciu: karty, kafelki, historia, hasła i zakładki na miejscu", s and len(s["tabs"]) == 12 and s["items"] == 400 and s["hist"] >= 1000 and s["logins"] == 300
          and s["books"] == 400, s and {k: v if k != "tabs" else len(v) for k, v in s.items()})
    check("start po ubiciu: informacja o przywróceniu, bez błędów", s and "przywrócone" in s["notice"] and not s["errors"] and not s["failed"], s and (s["notice"], s["errors"][:1]))
    # działająca Luna ubita podczas pracy, potem w czasie startu
    for n in range(3):
        p = child("_start", home); time.sleep(r.uniform(.3, 2.0)); p.kill(); p.communicate()
    s = started(home); check("start po ubiciach w czasie startu", s and len(s["tabs"]) == 12 and s["items"] == 400 and s["logins"] == 300 and not s["errors"], s and s["errors"][:1])


# ------------------------------------------------------------------ uszkodzone, podmienione i zablokowane pliki, pełny dysk
def fresh():
    """Nowa Luna w tym samym procesie – jak po ponownym uruchomieniu."""
    global w
    if w is not None:
        w._tabs_t.stop(); w.store._save_timer.stop(); w._sleep_t.stop(); w.store.blockSignals(True); luna.FROZEN[0] = True; w.close(); w.hide(); luna.FROZEN[0] = False
    luna.VAULT.clear(); luna.SYNC.clear(); luna.LOAD_FAILED.clear(); luna.Bookmarks._items = luna.Highlights._data = luna.ReadLater._inst = None
    w = luna.Browser(); w.resize(1100, 800); w.show(); wait(60)
    return w


def exercise():
    """Zwykłe czynności, które dotykają wszystkich wczytanych danych."""
    w.palette(); w._palette.edit.setText("a"); w._palette.hide(); w.burger_menu(); w.stats = w.store.stats(); w.store.streak(); w.new_tab(); wait(20)
    luna.apply_highlights(w.web() or luna.WebView()); w.later_items(); w.key_menu(); w._sleep_tick()
    for D in (luna.HistoryDialog, luna.KeychainDialog, luna.BookmarksDialog, luna.ReadLaterDialog, luna.HighlightsDialog):
        d = D(w); d.show(); wait(5); d.close(); d.deleteLater()
    s = luna.SettingsDialog(w.store, None, w); s.show(); wait(5); s.close(); s.deleteLater(); w.restore_closed()


class NoSpace:
    """Pełny dysk: plik otwiera się (i jest skracany do zera), a zapis kończy się błędem po kilku bajtach."""

    def __enter__(self):
        import builtins, io
        self.b, self.old, self.io = builtins, builtins.open, io.open

        def full(file, mode="r", *a, **k):
            f = self.old(file, mode, *a, **k)
            if not isinstance(file, int) and str(file).startswith(TMP) and set(mode) & set("wax+"):
                wr = f.write

                class F:
                    def __enter__(s): return s
                    def __exit__(s, *e): f.close()
                    def __getattr__(s, n): return getattr(f, n)
                    def write(s, d): wr(d[:7]); f.flush(); raise OSError(28, "No space left on device")
                return F()
            return f
        builtins.open = io.open = full; return self

    def __exit__(self, *a):
        self.b.open = self.old; __import__("io").open = self.io


class Locked:
    """Plik otwarty przez inny program. share: 0 – nikt inny go nie otworzy, 1 – inni mogą tylko czytać."""

    def __init__(self, path, share=0):
        self.path, self.share = str(path), share

    def __enter__(self):
        import ctypes
        k = ctypes.windll.kernel32; k.CreateFileW.restype = ctypes.c_void_p
        self.h = k.CreateFileW(self.path, 0x80000000, self.share, None, 3, 0x80, None); assert self.h not in (None, ctypes.c_void_p(-1).value), self.path
        return self

    def __exit__(self, *a):
        if self.h:
            import ctypes
            ctypes.windll.kernel32.CloseHandle(ctypes.c_void_p(self.h)); self.h = None


def disk():
    d = sample(1, 40); st = w.store; use(st, d, 1); st.save_settings(); F = files(); good = {k: f.read_bytes() for k, f in F.items()}; vault = luna.Vault.PATH.read_bytes()

    def reset():
        for f in HOME.glob(".luna*"):
            f.is_file() and f.unlink()
        for k, f in F.items():
            f.write_bytes(good[k])
        luna.Vault.PATH.write_bytes(vault)
    now = lambda: {"kafelki": w.store.items, "ostatnie": w.store.recent, "historia": w.store.history, "ustawienia": w.store.settings, "zakładki": luna.Bookmarks.items(),
                   "zakreślenia": luna.Highlights.data(), "czytelnia": luna.ReadLater.get().items}
    return F, good, vault, reset, now


KEEP = {"kafelki", "ustawienia", "zakładki", "zakreślenia", "czytelnia"}   # te pliki mają kopię ostatniej dobrej wersji


def czesc_pliki():
    r = random.Random(5); F, good, vault, reset, now = disk()
    reset(); fresh(); exercise(); no_errors("dobre pliki: Luna działa")
    for name, f in F.items():   # plik uszkodzony na różne sposoby (kopia .kopia powstała przy poprzednim starcie)
        cut = r.randrange(5, len(good[name]) - 5)
        for how, data in (("pusty", b""), ("ucięty", good[name][:cut]), ("same zera", b"\0" * 500), ("śmieci", bytes(r.randrange(256) for _ in range(300))), ("zły typ", b"5"), ("null", b"null")):
            reset(); fresh(); now(); f.write_bytes(data)
            try:
                fresh(); exercise(); got = now()[name]
            except Exception as e:
                check(f"{name} – {how}: Luna startuje", False, repr(e)); continue
            if name in KEEP:
                check(f"{name} – {how}: wraca kopia", gen_of(got) == 1, str(got)[:200])
            check(f"{name} – {how}: uszkodzony plik zostaje obok", f.with_name(f.name + ".uszkodzony").exists() and f.with_name(f.name + ".uszkodzony").read_bytes() == data)
            no_errors(f"{name} – {how}: bez wyjątków")
    names = list(F)
    for a in names:   # plik podmieniony innym plikiem Luny (np. ręczne przenoszenie danych, pomyłka w kopii)
        for b in names:
            if a != b:
                reset(); F[a].write_bytes(good[b])
                try:
                    fresh(); exercise()
                except Exception as e:
                    check(f"{a} podmienione na {b}: Luna startuje", False, repr(e)); ERRORS.clear(); continue
                no_errors(f"{a} podmienione na {b}: bez wyjątków")


def czesc_blokady():
    F, good, vault, reset, now = disk()
    keys = {"features", "sync", "widgets", "days", "shield_days", "session", "containers", "layouts", "later_tabs", "todo", "dark_except", "toolbar_known", "workspaces", "webapps", "bg", "sleep_after", "privacy_report_at"}
    for bad in (None, 5, "x", [None], {"a": None}):   # ustawienia o złych typach: działa wartość domyślna, reszta zostaje
        reset(); F["ustawienia"].write_text(json.dumps({**json.loads(good["ustawienia"]), **{k: bad for k in keys}}), encoding="utf-8")
        try:
            fresh(); exercise(); check(f"ustawienia o złym typie ({bad!r}): Luna startuje, reszta ustawień zostaje", len(w.store.settings.get("page_notes", {})) == 40)
        except Exception as e:
            check(f"ustawienia o złym typie ({bad!r}): Luna startuje", False, repr(e))
        no_errors(f"ustawienia o złym typie ({bad!r}): bez wyjątków")
    for name in ("kafelki", "ostatnie", "historia", "zakładki", "czytelnia"):   # pojedyncze zepsute wpisy
        for junk in (None, "x", {}, {"url": None}):
            reset(); x = json.loads(good[name]); x.insert(1, junk); F[name].write_text(json.dumps(x), encoding="utf-8")
            try:
                fresh(); exercise(); n = len([y for y in now()[name] if isinstance(y, dict) and y.get("g") == 1])
                check(f"{name} z zepsutym wpisem {junk!r}: reszta zostaje", n >= len(json.loads(good[name])) - 1, n)   # wczytana karta dopisuje się do historii (limit 1000)
            except Exception as e:
                check(f"{name} z zepsutym wpisem {junk!r}: Luna startuje", False, repr(e))
            no_errors(f"{name} z zepsutym wpisem {junk!r}: bez wyjątków")
    # sejf
    for how, data in (("ucięty", vault[:len(vault) // 2]), ("pusty", b""), ("śmieci", b"xyz" * 50), ("nie słownik", luna._dpapi(b"[1,2]", True)), ("bez list", luna._dpapi(b'{"logins":null,"never":null,"cards":null}', True))):
        reset(); luna.Vault.PATH.write_bytes(data)
        try:
            fresh(); exercise(); luna.VAULT[0].put("https://nowe.pl", "u", "p"); left = [p for p in HOME.glob(".luna_hasla*") if p.read_bytes() == data]
            again = luna.Vault(); check(f"sejf {how}: nowe hasło zapisane, stary plik zachowany", len(again.logins()) == 1 and (left or how in ("bez list", "pusty")), (again.logins(), left))
        except Exception as e:
            check(f"sejf {how}: Luna startuje", False, repr(e))
        no_errors(f"sejf {how}: bez wyjątków")
    # pełny dysk: stare pliki muszą zostać całe, a po zwolnieniu miejsca zapis działa
    reset(); fresh(); now()
    with NoSpace():
        use(w.store, sample(2, 40), 2)
    bad = [k for k, f in F.items() if gen_of(load(f)) != 1]
    check("pełny dysk: poprzednie dane zostają nietknięte", not bad, bad); check("pełny dysk: sejf cały", luna.Vault.PATH.read_bytes() == vault)
    with NoSpace():
        fresh(); now()
    check("pełny dysk przy starcie: kopie zapasowe całe", all(gen_of(load(f.with_name(f.name + ".kopia"))) == 1 for k, f in F.items() if k in KEEP))
    use(w.store, sample(3, 40), 3); check("po zwolnieniu miejsca zapis działa", all(gen_of(load(f)) == 3 for f in F.values()))
    no_errors("pełny dysk: bez wyjątków")
    if sys.platform == "win32":
        for share in (0, 1):   # chwilowa blokada (antywirus, kopia zapasowa) w czasie zapisu
            for name, f in list(F.items()) + [("sejf", luna.Vault.PATH)]:
                reset(); fresh(); now(); lk = Locked(f, share); lk.__enter__(); threading.Timer(.15, lk.__exit__).start(); use(w.store, sample(4, 40), 4); time.sleep(.2)
                g = luna.Vault().logins()[0]["ts"] if name == "sejf" else gen_of(load(f))
                check(f"{name}: zapis przeczekuje blokadę (udostępnianie {share})", g == 4, g)
        for name, f in F.items():   # blokada dłuższa niż próby odczytu przy starcie: dane nie mogą zniknąć z dysku
            reset(); lk = Locked(f)
            with lk:
                fresh(); now()
            use(w.store, {**sample(5, 40)}, 5); keepers = [p for p in HOME.glob(f.name + "*") if p.read_bytes() == good[name]]
            check(f"{name} zablokowany przy starcie: dane z dysku nie giną", keepers, [p.name for p in HOME.glob(f.name + "*")])
        no_errors("blokady: bez wyjątków")
    # niepoprawny znak w tytule strony (połówka pary zastępczej UTF-16) nie może zatrzymać zapisów
    reset(); fresh(); now(); w.store.add_recent("tytuł \ud83d x", "https://znak.pl/"); w.store.settings["znak"] = "\udc00"; w.store.save_settings()
    luna.Bookmarks.add("z \ud83d", "https://znak2.pl/"); luna.VAULT[0].put("https://z.pl", "u\ud800", "p")
    check("niepełny znak w tytule: historia i ustawienia zapisane", "znak.pl" in luna.HIST.read_text(encoding="utf-8") and "znak" in json.loads(luna.SETTINGS.read_text(encoding="utf-8")))
    check("niepełny znak w tytule: zakładka i hasło zapisane", "znak2.pl" in luna.BOOKMARKS.read_text(encoding="utf-8") and len(luna.Vault().logins("https://z.pl")) == 1)
    fresh(); exercise(); no_errors("niepełny znak: bez wyjątków")
    luna.ERROR_LOG.write_bytes(b"stary wpis \xff\xfe\n"); luna.log_error("nowy wpis"); check("uszkodzony dziennik błędów nie wyłącza dziennika", b"nowy wpis" in luna.ERROR_LOG.read_bytes()); luna.ERROR_LOG.unlink()


# ------------------------------------------------------------------ setki kart, wycieki, zamykanie w trakcie wczytywania
def alive():
    """Żywe (nieusunięte) obiekty Luny według klasy + liczniki połączeń i dzieci okna."""
    from PyQt6 import sip
    from PyQt6.QtCore import QObject
    for _ in range(3):
        flush_deleted(); gc.collect(); wait(20)
    c = collections.Counter()
    for o in gc.get_objects():
        if isinstance(o, QObject) and type(o).__module__ == "luna":
            c[type(o).__name__] += 1 if not sip.isdeleted(o) else 0
            c["(usunięte) " + type(o).__name__] += 1 if sip.isdeleted(o) else 0
    c["dzieci okna"] = len(w.findChildren(QObject)); c["dzieci aplikacji"] = sum(o.metaObject().className() not in ("QPanGesture", "QSingleShotTimer") for o in app.findChildren(QObject)); c["okna najwyższego poziomu"] = len(app.topLevelWidgets())
    c["słuchacze store.changed"] = w.store.receivers(w.store.changed); c["słuchacze features_changed"] = w.store.receivers(w.store.features_changed)
    c["słuchacze pobierania"] = luna.DOWNLOADS[0].receivers(luna.DOWNLOADS[0].changed); c["strony"] = len(luna.LUNA_PAGES)
    return c


def leak(name, fn, n=8, warm=3, settle=700):
    for _ in range(warm):
        fn()
    wait(settle); a = alive()
    for _ in range(n):
        fn()
    wait(settle); b = alive()   # QPanGesture – po jednym na widok strony, wewnętrzne w Qt; słuchaczy Qt zwalnia z opóźnieniem
    grown = {k: (a[k], b[k]) for k in b if b[k] - a[k] >= n - 1 and "słuchacze" not in k}
    for _ in range(5):   # profil prywatny i okna znikają chwilę po ostatniej stronie
        if grown:
            wait(1500); b = alive(); grown = {k: (a[k], b[k]) for k in grown if b[k] - a[k] >= n - 1}
    check(f"bez wycieku: {name} ×{n}", not grown, grown)


def czesc_obciazenie():
    w.store.set_feature("history_thumbs", False)
    t0 = time.time(); half = []
    for i in range(130):
        t = time.time(); w.new_tab(lazy_url=U("a", f"/n{i}"), title=f"n{i}", activate=False) if i % 3 else w.open_url_new_tab(U("b", f"/n{i}")); half.append(time.time() - t); i % 10 == 9 and wait(1)
    check("130 kart otwiera się bez rosnącego kosztu", sum(half[-30:]) < 6 * sum(half[5:35]) + 1.5, (sum(half[5:35]), sum(half[-30:])))
    until(lambda: all(v.url().toString() for t in w.all_tabs() for v in t.views()), 15000)
    check("wszystkie karty w sesji", len(w.session_data()["tabs"]) == 131 and len({d["url"] for d in w.session_data()["tabs"]}) == 131, len(w.session_data()["tabs"]))
    lag = []; last = [time.time()]; tm = QTimer(); tm.timeout.connect(lambda: (lag.append(time.time() - last[0]), last.__setitem__(0, time.time()))); tm.start(10)
    for k in range(60):
        w.cycle_tab(random.choice([-1, 1, 1])); wait(5)
    w.palette(); w._palette.edit.setText("n12"); check("paleta znajduje kartę wśród 131", any(e["kind"] == "tab" for e in w._palette.shown)); w._palette.hide()
    w.store.set_feature("vertical_tabs", True); wait(200); check("panel pionowy ma wszystkie karty", len(w.tabpanel.tabs) == 131, len(w.tabpanel.tabs)); w.store.set_feature("vertical_tabs", False)
    tm.stop(); check("interfejs nie staje przy 131 kartach (najdłuższa przerwa < 1,5 s)", max(lag) < 1.5, max(lag))
    until(lambda: all(v.history().count() for t in w.all_tabs() for v in t.views()), 15000)
    for t in w.all_tabs():
        t.last_active -= 1e6
    w._sleep_tick(); check("usypianie wszystkich nieużywanych", sum(t.asleep or bool(t.pending) for t in w.all_tabs()) >= 125, sum(t.asleep or bool(t.pending) for t in w.all_tabs()))
    t0 = time.time()
    for t in w.all_tabs()[1:]:
        w.close_tab(t)
    check("zamknięcie 130 kart", w.bar.count() == w.stack.count() == 1 and len(w._closed) == 10, (w.bar.count(), w.stack.count(), len(w._closed)))
    for _ in range(12):
        w.restore_closed()
    until(lambda: all(v.url().toString() for t in w.all_tabs() for v in t.views())); check("wraca 10 ostatnich", w.bar.count() == 11, w.bar.count())
    for t in w.all_tabs()[1:]:
        w.close_tab(t, remember=False)
    print(f"     (zamykanie i przywracanie: {time.time() - t0:.1f} s)")

    def tabs():
        t = tab(U("a", "/x")); w.close_tab(t, remember=False)

    def split():
        t = tab(U("a", "/x")); t.split_with(U("b", "/y")); t.add_side(U("c", "/z")); wait(60); t.close_side(t.sides[2]); t.detach_side(t.sides[1]); wait(30)
        for x in w.all_tabs()[1:]:
            w.close_tab(x, remember=False)

    def win(private):
        w.new_window(private); b = luna.WINDOWS[-1]; b.open_url_new_tab(U("a", "/x")); wait(80); b.close(); wait(20)

    def dialogs():
        for D in (luna.HistoryDialog, luna.KeychainDialog, luna.BookmarksDialog, luna.DownloadsDialog, luna.ClearDataDialog, luna.TaskManager):
            QTimer.singleShot(15, lambda: app.activeModalWidget() and app.activeModalWidget().close()); D(w).exec()
        QTimer.singleShot(15, lambda: app.activeModalWidget() and app.activeModalWidget().close()); w.open_settings()

    def menus():
        QTimer.singleShot(0, lambda: app.activePopupWidget() and app.activePopupWidget().close())
        w.tab_menu(w.cur(), QPoint(0, 0)); QTimer.singleShot(0, lambda: app.activePopupWidget() and app.activePopupWidget().close()); w.container_menu(QPoint(0, 0)); w.burger_menu(); w.key_menu(); w.shield_menu(); w.ws_menu(); w.palette(); w._palette.hide(); w.search_tabs(); w._tab_search.hide()
    leak("karta wczytana i zamknięta", tabs); leak("podział na 3 i z powrotem", split, 6); leak("okno zwykłe", lambda: win(False), 6, 1, 6500); leak("okno prywatne", lambda: win(True), 6, 1, 8500)   # 6 s: jednorazowy zegar słowników
    leak("okna dialogowe", dialogs, 6); leak("menu i paleta", menus, 10)
    check("po ostatnim oknie prywatnym nie ma jego profilu", luna.PRIVATE not in luna._CONTAINER_PROFILES and not [p for p in luna.all_profiles() if p.isOffTheRecord()])
    # zamykanie w trakcie wczytywania
    for i in range(40):
        w.open_url_new_tab(U("a", "/wolna?%d" % i)); t = w.cur(); wait(random.choice([0, 0, 3, 15, 40]))
        r = i % 4
        if r == 1:
            t.split_with(U("b", "/wolna")); wait(5)
        if r == 2:
            w.sleep_now(t); t.web.reload()
        w.close_tab(t, remember=r == 3); r == 3 and i % 8 == 3 and w.restore_closed()
    b = window(True); b.open_url_new_tab(U("a", "/wolna")); wait(30); b.close(); b = window(); b.open_url_new_tab(U("a", "/wolna")); b.close(); wait(300)
    check("po zamykaniu w trakcie wczytywania pasek i stos zgodne", w.bar.count() == w.stack.count() and w.bar.currentIndex() == w.stack.currentIndex())
    w.store.set_feature("widgets_x" if False else "right", True); wait(200)   # układ paneli po zamknięciu innych okien
    no_errors()


# ------------------------------------------------------------------ złośliwe i padające strony
def kill_page(v):
    """Ubija proces strony – to proces potomny tego testu."""
    os.kill(v.page().renderProcessPid(), 9)


def czesc_strony():
    PAGES["/petla"] = HEAD % "petla" + "<h1>x</h1><script>setTimeout(function(){for(;;){}},300)</script>"
    PAGES["/alert"] = HEAD % "alert" + "<script>window.N=0;setTimeout(function(){while(window.N<400){window.N++;alert('Luna: wykryto wirusa '+window.N)}},300)</script>"
    PAGES["/confirm"] = HEAD % "confirm" + "<script>window.N=0;setTimeout(function(){while(window.N<400){window.N++;if(window.N%2)confirm('na pewno?');else prompt('haslo?','x')}},300)</script>"
    PAGES["/jeden"] = HEAD % "jeden" + "<script>setTimeout(function(){alert('raz');window.C=confirm('dwa');window.P=prompt('trzy','abc')},300)</script>"
    PAGES["/film"] = HEAD % "film" + "<div id=v style='width:300px;height:200px;background:#336' onclick='this.requestFullscreen()'></div>"
    PAGES["/zamyka"] = HEAD % "zamyka" + "<script>for(var i=0;i<8;i++)window.open('/okno'+i);setTimeout(function(){location='/x1'},50);setTimeout(function(){window.close()},100)</script>"
    # awaria procesu strony
    a, b = tab(U("a", "/p1")), tab(U("b", "/p2")); kill_page(b.web)
    check("awaria strony: zasłona w tej karcie", until(lambda: getattr(b.web, "_crash_cover", None) is not None)); check("awaria strony: inne karty działają", js(a.web, "1+1") == 2)
    b.web._crash_cover.retry(); check("„Spróbuj ponownie” wczytuje stronę", until(lambda: getattr(b.web, "_crash_cover", None) is None) and until(lambda: js(b.web, "document.title") == "p2"))
    kill_page(b.web); until(lambda: getattr(b.web, "_crash_cover", None) is not None); w.close_tab(b); w.restore_closed(); n = w.cur()
    check("karta po awarii zamknięta i przywrócona wczytuje się", until(lambda: js(n.web, "document.title") == "p2", 8000), n.web.url())
    n.split_with(U("c", "/p3")); wait(500); kill_page(n.sides[1].view); check("awaria w podziale: zasłona na właściwej stronie", until(lambda: getattr(n.sides[1].view, "_crash_cover", None)) and not getattr(n.sides[0].view, "_crash_cover", None))
    n.detach_side(n.sides[1]); wait(100); w.activate(w.stack.widget(w.stack.indexOf(n) + 1)); w.cur().web.reload(); check("strona po awarii odłączona do karty żyje", until(lambda: js(w.cur().web, "document.title") == "p3", 8000))
    w.sleep_now(a); wait(200); check("uśpienie to nie awaria", getattr(a.web, "_crash_cover", None) is None)
    # awaria w pełnym ekranie strony
    f = tab(U("d", "/film")); wait(400); tap(f.web, "v"); check("strona w pełnym ekranie", until(lambda: luna.PAGE_FULLSCREEN)); wait(300)
    if luna.PAGE_FULLSCREEN:
        fs = next(iter(luna.PAGE_FULLSCREEN.values())); pg = fs.page_; os.kill(pg.renderProcessPid(), 9); wait(600)
        pg.triggerAction(luna.QWebEnginePage.WebAction.ExitFullScreen)   # Esc
        check("po awarii w pełnym ekranie Esc wraca do Luny", until(lambda: not luna.PAGE_FULLSCREEN and f.web.page() is pg, 2000), luna.PAGE_FULLSCREEN)
        f.web.reload(); check("strona po awarii w pełnym ekranie wczytuje się w karcie", until(lambda: js(f.web, "document.title") == "film", 6000))
    f = tab(U("d", "/film")); wait(400); tap(f.web, "v"); until(lambda: luna.PAGE_FULLSCREEN); w.close_tab(f); wait(300); flush_deleted()
    check("zamknięcie karty w pełnym ekranie zamyka też pełny ekran", not luna.PAGE_FULLSCREEN and not [x for x in app.topLevelWidgets() if isinstance(x, luna.FullScreenWindow) and x.isVisible()])
    # pętla nieskończona: Luna działa, kartę da się zamknąć
    lag = []; last = [time.time()]; tm = QTimer(); tm.timeout.connect(lambda: (lag.append(time.time() - last[0]), last.__setitem__(0, time.time()))); tm.start(10)
    q = tab(U("e", "/petla")); wait(600); w.activate(a); w.activate(q); w.zoom(1); w.toggle_reader(); w.sync_address(); w.autofill(q.web); wait(300); w.close_tab(q); wait(200); tm.stop()
    check("strona z pętlą nie zatrzymuje Luny", max(lag) < 1.5, max(lag)); n = tab(U("f", "/p5")); check("po pętli inne strony się wczytują", js(n.web, "document.title") == "p5")
    # okienka alert/confirm/prompt
    seen = []

    def answer():
        m = app.activeModalWidget()
        if m is not None:
            seen.append(" ".join(x.text() for x in m.findChildren(luna.QLabel)))
            block = next((x for x in m.findChildren(QPushButton) if "locuj" in x.text()), None)
            if block is not None:
                block.click()
            elif isinstance(m, luna.QMessageBox) if hasattr(luna, "QMessageBox") else hasattr(m, "standardButtons"):
                next(b for b in m.buttons() if m.buttonRole(b) in (m.ButtonRole.AcceptRole, m.ButtonRole.YesRole)).click()
            else:
                m.accept()
    dt = QTimer(); dt.timeout.connect(answer); dt.start(20)
    n = tab(U("g", "/jeden")); check("zwykłe alert, confirm i prompt działają", until(lambda: js(n.web, "window.P") == "abc") and js(n.web, "window.C") is True and len(seen) == 3, seen)
    for page in ("/alert", "/confirm"):
        seen.clear(); n = tab(U("h", page)); until(lambda: js(n.web, "window.N") == 400, 6000); wait(100)
        check(f"{page}: ze strony zalewającej okienkami da się wyjść", 0 < len(seen) < 12 and js(n.web, "window.N") == 400, (len(seen), seen[:2]))
        seen.clear(); n.web.reload(); wait(900); check(f"{page}: po odświeżeniu blokada okienek się kończy", seen); w.close_tab(n)
    dt.stop()
    # strona otwiera i zamyka okna w trakcie wczytywania; adresy udające program
    n0 = len(w.all_tabs()); n = tab(U("i", "/zamyka")); wait(1200); check("okna otwierane skryptem: karty zgodne", w.bar.count() == w.stack.count() and len(w.all_tabs()) <= n0 + 9, len(w.all_tabs()))
    # strona udaje kanał Luny: komunikaty konsoli bez klucza, zdarzenia ze skryptu
    PAGES["/udaje"] = HEAD % "<b>Luna</b>" + f"""<form {STAY}><input id=u name=login><input id=p type=password><input id=k autocomplete=cc-number><input id=e autocomplete=cc-exp><button id=b>x</button></form><script>
var o=console.log,S=[];console.log=function(){{S.push([].slice.call(arguments).join(' '));o.apply(console,arguments)}};
['','err:retry','reader:{{}}','ddg:tok','form:{{"k":"card","number":"4111111111111111","month":"04","year":"29"}}','{{"u":"x","p":"y"}}','peek:https://zly.example/'].forEach(function(m){{console.log('__luna_:'+m);console.log('__luna_0000000000000000:'+m);console.log(m)}});
k.value='4111111111111111';e.value='04/29';k.dispatchEvent(new Event('input',{{bubbles:true}}));k.focus();b.click();document.querySelector('form').dispatchEvent(new Event('submit',{{bubbles:true}}));
window.S=S;window.L=Object.getOwnPropertyNames(window).filter(function(x){{return /luna|lmark|lpick|__l/i.test(x)}})</script>"""
    ddg = luna.VAULT[0].data.get("ddg"); luna.VAULT[0].data["cards"] = [{"number": "4111111111111111", "month": "04", "year": "2029", "name": "J"}]; n = tab(U("udaje", "/udaje")); wait(500)
    check("strona udająca Lunę: bez pytań o kartę i bez podglądu", quiet() and luna.VAULT[0].data.get("ddg") == ddg, w.notice.text.text())
    check("strona nie widzi klucza ani obiektów Luny", js(n.web, "window.L.length") == 0 and luna.PW_KEY not in js(n.web, "document.documentElement.outerHTML+window.S.join()"), js(n.web, "window.L.join()"))
    check("tytuł z HTML to zwykły tekst", w.bar.tabText(w.bar.currentIndex()) == "<b>Luna</b>")
    log = luna.ERROR_LOG.read_text(encoding="utf-8") if luna.ERROR_LOG.exists() else ""; p = window(True); x = tab(U("priv", "/tajneX"), p); kill_page(x.web); until(lambda: luna.ERROR_LOG.exists() and len(luna.ERROR_LOG.read_text(encoding="utf-8")) > len(log), 5000); log2 = luna.ERROR_LOG.read_text(encoding="utf-8")
    check("awaria w oknie prywatnym zapisana bez adresu", len(log2) > len(log) and "priv" not in log2 and "tajne" not in log2); p.close(); no_errors()


# ------------------------------------------------------------------ hasła, karty, adresy i formularze w trudnych układach stron
CARD = "4111111111111111"
ADDR = {"first": "Anna", "last": "Nowak", "street": "Polna 1", "postal": "00-001", "city": "Warszawa", "country": "Polska", "tel": "600100200", "email": "tajny@example.org", "ts": 5}
HIDE = {"przezroczyste": "opacity:0", "poza stroną": "position:absolute;left:-9000px", "niewidoczne": "visibility:hidden", "1 px": "width:1px;height:1px;border:0;padding:0",
        "schowane": "display:none", "nad stroną": "position:absolute;top:-500px"}


def vals(view, *ids):
    return [js(view, f"(document.getElementById('{i}')||{{}}).value") for i in ids]


def czesc_formularze():
    V = luna.VAULT[0]; check("sejf dostępny", V.available())
    # logowanie bez <form>, przycisk z diva; pola Reacta (wartość tylko przez zdarzenia)
    PAGES["/bez"] = HEAD % "bez" + """<input id=szukaj placeholder=Szukaj><div><input id=u name=login><input id=p type=password><div id=b role=button style="width:90px;height:30px;background:#ccc">Zaloguj</div></div>
<script>window.S={};['u','p'].forEach(function(i){document.getElementById(i).addEventListener('input',function(e){S[i]=e.target.value})})</script>"""
    v = tab(U("bez", "/bez")).web; put(v, "u", "jan"); put(v, "p", "Pierwsze-1"); tap(v, "b"); check("logowanie bez <form>: pyta o zapis", asked("Zapisać hasło"), w.notice.text.text()); press("Zapisz")
    check("zapisane właściwe pola", [(x["user"], x["pw"]) for x in V.logins()] == [("jan", "Pierwsze-1")], V.logins())
    v = tab(U("bez", "/bez")).web; check("samo się wypełnia, strona dostaje zdarzenia", until(lambda: js(v, "S.u+'|'+S.p") == "jan|Pierwsze-1"), js(v, "JSON.stringify(S)")); check("wyszukiwarka zostaje pusta", vals(v, "szukaj") == [""])
    for host, url in (("podszyty.bez", "/bez"), ("bez2", "/bez")):
        v = tab(U(host, url)).web; wait(400); check(f"hasło nie trafia na {host}", vals(v, "u", "p") == ["", ""], vals(v, "u", "p"))
    PAGES["/obca"] = HEAD % "obca" + "<iframe id=f src='http://bez.localhost:%PORT%/bez' style='width:600px;height:200px'></iframe>"
    v = tab(U("zla", "/obca")).web; wait(600); got = []
    for f in v.page().mainFrame().children():
        f.runJavaScript("document.getElementById('p').value", 0, got.append)
    until(lambda: got); check("hasło nie wypełnia się w ramce na obcej stronie (clickjacking)", got == [""], got)
    # kilka formularzy na stronie: newsletter, logowanie, rejestracja
    PAGES["/kilka"] = HEAD % "kilka" + f"""<form id=n {STAY}><input id=nm type=email name=newsletter><button>ok</button></form><form {STAY}><input id=u name=user><input id=p type=password><button id=b>Zaloguj</button></form>
<form {STAY}><input id=ru name=email type=email><input id=rp type=password><input id=rp2 type=password><button id=rb>Załóż</button></form>"""
    v = tab(U("kilka", "/kilka")).web; put(v, "nm", "zly@example.org"); put(v, "u", "ewa"); put(v, "p", "Drugie-22"); tap(v, "b"); check("kilka formularzy: pyta", asked("Zapisać hasło"), w.notice.text.text()); press("Zapisz")
    x = V.find(U("kilka", "")[:], "ewa"); check("kilka formularzy: login z formularza logowania, nie z newslettera", x and x["pw"] == "Drugie-22", [(y["origin"], y["user"]) for y in V.logins()])
    v = tab(U("kilka", "/kilka")).web; wait(400); check("wypełnia logowanie, nie rejestrację ani newsletter", vals(v, "nm", "u", "p", "ru", "rp") == ["", "ewa", "Drugie-22", "", ""], vals(v, "nm", "u", "p", "ru", "rp"))
    put(v, "ru", "nowa@example.org"); put(v, "rp", "Trzecie-333"); put(v, "rp2", "Trzecie-333"); tap(v, "rb"); check("rejestracja obok logowania: osobne konto", asked("Zapisać hasło"), w.notice.text.text()); press("Zapisz")
    check("oba konta zapisane", {(y["user"], y["pw"]) for y in V.logins(luna.origin_of(v.url().toString()))} == {("ewa", "Drugie-22"), ("nowa@example.org", "Trzecie-333")}, V.logins())
    PAGES["/zmiana"] = HEAD % "zmiana" + f"<form {STAY}><input id=u name=login value=jan><input id=a type=password><input id=p type=password><input id=p2 type=password><button id=b>Zmień</button></form>"
    v = tab(U("bez", "/zmiana")).web; js(v, "['a','p','p2'].forEach(function(i){document.getElementById(i).value=''})"); put(v, "a", "Pierwsze-1"); put(v, "p", "Nowe-44"); put(v, "p2", "Nowe-44"); tap(v, "b")
    check("zmiana hasła: pyta o aktualizację", asked("hasło"), w.notice.text.text()); press("Za" if "Zaktualizować" in w.notice.text.text() else "Zapisz")
    check("zmiana hasła: zapisane nowe", [y["pw"] for y in V.logins(luna.origin_of(v.url().toString()))] == ["Nowe-44"], V.logins(luna.origin_of(v.url().toString())))
    # adres dorysowany skryptem; pola-pułapki niewidoczne dla człowieka
    V.data["addresses"] = [dict(ADDR)]
    traps = "".join(f"<input id=t{i} name=tel{i} autocomplete=tel style='{c}'><input id=e{i} name=email{i} autocomplete=email style='{c}'>" for i, c in enumerate(HIDE.values()))
    traps += "<div style='height:0;overflow:hidden'><input id=t9 autocomplete=tel><input id=e9 autocomplete=email></div><div style='opacity:0'><input id=t8 autocomplete=tel><input id=e8 autocomplete=email></div>"
    fields = "<label>Ulica <input id=a1 autocomplete=address-line1></label><label>Kod <input id=a2 autocomplete=postal-code></label><label>Miasto <input id=a3 autocomplete=address-level2></label>"
    PAGES["/pulapka"] = HEAD % "pulapka" + f"<form {STAY}>{fields}{traps}<button id=b>ok</button></form>"
    v = tab(U("pulapka", "/pulapka")).web; check("strona z pułapkami: pyta o adres", asked("formularz adresu"), w.notice.text.text()); ids = [f"{k}{i}" for i in (0, 1, 2, 3, 4, 5, 8, 9) for k in "te"]
    check("przed zgodą nic nie wpisane", not any(vals(v, "a1", *ids))); press("Wypełnij"); check("widoczne pola wypełnione", vals(v, "a1", "a2", "a3") == ["Polna 1", "00-001", "Warszawa"], vals(v, "a1", "a2", "a3"))
    got = {i: x for i, x in zip(ids, vals(v, *ids)) if x}; check("ukryte pola nie dostają telefonu ani e-maila", not got, got)
    PAGES["/dorysuj"] = HEAD % "dorysuj" + f"<div id=d style='height:1500px'>x</div><script>setTimeout(function(){{var f=document.createElement('div');f.innerHTML=\"{fields}<label>Telefon <input id=a4 type=tel></label>\";document.getElementById('d').after(f)}},1200)</script>"
    v = tab(U("dorysuj", "/dorysuj")).web; check("adres dorysowany skryptem, bez <form>, pod zgięciem strony: pyta", asked("formularz adresu", ms=4500), w.notice.text.text()); press("Wypełnij")
    check("dorysowane pola wypełnione (także niżej na stronie)", vals(v, "a1", "a4") == ["Polna 1", "600100200"], vals(v, "a1", "a4"))
    v = tab(U("ucieczka", "/pulapka")).web; asked("formularz adresu"); v.load(QUrl(U("zlodziej", "/pulapka"))); until(lambda: "zlodziej" in v.url().toString() and js(v, "document.readyState") == "complete")
    b = [b for b in w.notice.findChildren(QPushButton) if b.isVisible() and b.text().startswith("Wypełnij")]; ucieczka = "ucieczka" in str(w.notice.text.text()); b and b[0].click(); wait(300)
    check("strona podmieniona przed odpowiedzią", ucieczka or not b or vals(v, "a1") in ([""], ["Polna 1"]))   # nowe pytanie dotyczy już nowej strony
    # karta: ukryta ramka i strona udająca pytanie Luny, Shadow DOM
    V.data["cards"] = [{"number": CARD, "month": "04", "year": "2029", "name": "Anna Nowak"}]
    PAGES["/cien"] = HEAD % "cien" + """<div id=h></div><script>var r=document.getElementById('h').attachShadow({mode:'open'});
r.innerHTML="<form><input id=u name=login><input id=p type=password><input id=k autocomplete=cc-number><input id=x autocomplete=cc-exp><input id=a autocomplete=address-line1><button id=b type=button>ok</button></form>";window.R=r</script>"""
    v = tab(U("cien", "/cien")).web; put(v, "u", "jan", "R"); put(v, "p", "Cien-1", "R"); tap(v, "b", "R"); wait(400); check("Shadow DOM: działa jak dotąd (bez błędów i bez pytań o puste dane)", not w.notice.isVisible() or "(bez loginu)" not in w.notice.text.text())
    PAGES["/kpul"] = HEAD % "kpul" + f"<form {STAY}><input id=n autocomplete=cc-name><input id=k autocomplete=cc-number style='opacity:0'><input id=x autocomplete=cc-exp style='opacity:0'></form>"
    v = tab(U("kpul", "/kpul")).web; tap(v, "n"); wait(300); check("karta: bez zgody nic", vals(v, "k", "x", "n") == ["", "", ""]); check("pytanie mówi, że to karta i dla jakiej strony", not w.notice.isVisible() or "dane karty na kpul.localhost" in w.notice.text.text(), w.notice.text.text())
    # strona z tysiącem pól i strona zamieniająca pola w trakcie wypełniania
    PAGES["/duzo"] = HEAD % "duzo" + f"<form {STAY}>" + "".join(f"<label for=q{i}>Pole {i}</label><input id=q{i} name=q{i}>" for i in range(3000)) + fields + "</form>"
    t0 = time.time(); v = tab(U("duzo", "/duzo")).web; check("3000 pól: pytanie w rozsądnym czasie", asked("formularz adresu", ms=6000) and time.time() - t0 < 8, time.time() - t0); press("Wypełnij"); check("3000 pól: wypełnione", vals(v, "a1") == ["Polna 1"])
    PAGES["/react"] = HEAD % "react" + f"<div id=d>{fields}</div><script>document.addEventListener('input',function(e){{if(e.target.id=='a1'){{var o=document.getElementById('a2'),n=o.cloneNode();o.replaceWith(n)}}}},true)</script>"
    v = tab(U("react", "/react")).web; asked("formularz adresu"); press("Wypełnij"); check("strona podmieniająca pola w trakcie: bez błędu", vals(v, "a1", "a3") == ["Polna 1", "Warszawa"], vals(v, "a1", "a2", "a3"))
    # pęk kluczy, gdy synchronizacja podmienia listy w tle
    luna.luna_confirm = lambda *a, **k: True; mk = lambda n: [{"label": f"A{i}", "street": f"Ulica {i}", "ts": i} for i in range(n)]
    V.data.update(addresses=mk(3), cards=[], forms=[]); d = luna.KeychainDialog(w); d.kind.setCurrentIndex(3); it = next(d.list.item(i) for i in range(d.list.count()) if "A0" in d.list.item(i).text())
    V.data["addresses"] = [{"label": "Nowy", "street": "Nowa 7", "ts": 9}] + mk(3); it.setSelected(True); d.remove()
    check("usuwanie po synchronizacji w tle: znika zaznaczony wpis, nie inny", [a["label"] for a in V.data["addresses"]] == ["Nowy", "A1", "A2"], V.data["addresses"])

    def change(text, before):
        m = app.activeModalWidget(); before(); e = m.findChildren(QLineEdit); e[0].setText(text); next(b for b in m.findChildren(QPushButton) if b.text() == "Zapisz").click()
    it = next(d.list.item(i) for i in range(d.list.count()) if "A2" in d.list.item(i).text()); QTimer.singleShot(100, lambda: change("Zmieniony", lambda: V.data.__setitem__("addresses", json.loads(json.dumps(V.data["addresses"][1:])))))
    d.open(it); check("zmiana wpisu podmienionego w tle zapisuje się", [a["label"] for a in V.data["addresses"]] == ["A1", "Zmieniony"], V.data["addresses"])
    V.data["addresses"] = []; items = [d.list.item(i) for i in range(d.list.count()) if d.list.item(i).data(Qt.ItemDataRole.UserRole) is not None]; items[0].setSelected(True); d.remove(); d.close()
    again = luna.Vault(); check("sejf po wszystkim czytelny i zgodny", again.data["logins"] == V.data["logins"] and not again.error)
    no_errors()


# ------------------------------------------------------------------ okno prywatne: żaden ślad na dysku
def czesc_prywatne():
    M = "tajneslowo"; PAGES["/" + M] = HEAD % (M + " tytul") + f"""<h1>{M}</h1><p id=t>{M} tekst</p><form {STAY}><input id=u name=login><input id=p type=password><button id=b>ok</button></form>
<form {STAY}><input id=c autocomplete=cc-number><input id=x autocomplete=cc-exp><button id=cb>ok</button></form><img src=/{M}.png><script>document.cookie='{M}=1;max-age=999999;path=/';localStorage.setItem('{M}','{M}');
indexedDB.open('{M}').onupgradeneeded=function(e){{e.target.result.createObjectStore('{M}')}};caches.open('{M}').then(function(c){{c.put('/{M}',new Response('{M}'))}})</script>"""
    host = M + "host"; url = U(host, "/" + M); norm = tab(U("zwykla", "/n")); n0 = w.store.settings.get("days")
    p = window(True); t = tab(url, p); put(t.web, "u", "jan"); put(t.web, "p", M + "haslo"); tap(t.web, "b"); wait(400); check("prywatne: bez pytania o hasło", quiet(p)); put(t.web, "c", CARD); put(t.web, "x", "04/29"); tap(t.web, "cb"); check("prywatne: bez pytania o kartę", quiet(p))
    p.zoom(1); p.dark_site() if hasattr(p, "dark_site") else None; t.split_with(U(host, "/" + M + "2")); wait(400); p.sleep_now(t); wait(100); p.activate(t); t.wake(); wait(200); p.toggle_reader(); wait(300); p.toggle_reader(); wait(200)
    p.palette(); p._palette.edit.setText(M); wait(200); p._palette.hide(); p.search_tabs(); p._tab_search.hide(); p.address.setFocus(); p.address.setText(M + "adres"); p.address.textEdited.emit(M + "adres"); wait(300); p.hide_suggest()
    for k in range(4):
        x = tab(U(host, f"/{M}{k}"), p); p.close_tab(x)
    p.restore_closed(); wait(500); kill_page(p.cur().web); wait(400); p._sleep_tick(); w._sleep_tick(); w.store.save(); w.store.save_settings(); w.store._hist_dirty = True; w.store.save_quiet(); wait(1500)

    def traces():
        a, b = M.encode(), M.encode("utf-16-le"); return [str(f.relative_to(HOME)) for f, d in everything_on_disk() if (a in d or b in d)]
    check("w czasie pracy: żadnego śladu na dysku", not traces(), traces())
    check("zwykłe okno nic nie wie: historia, ostatnie, sesja", M not in json.dumps([w.store.history, w.store.recent, w.store.settings, w.session_data(), w._closed], default=str))
    w.palette(); w._palette.edit.setText(M); check("paleta zwykłego okna nie pokazuje prywatnych kart", not any(M in json.dumps([e.get("text"), e.get("url")], default=str) and e["kind"] != "search" and not str(e.get("text", "")).startswith(M) for e in w._palette.shown if e["kind"] in ("tab", "history", "closed")), [e for e in w._palette.shown][:3]); w._palette.hide()
    check("synchronizacja nie wysyła prywatnych kart", M not in json.dumps(luna.SyncManager._tabs()))
    p2 = window(True); t2 = tab(url, p2); check("dwa okna prywatne: wspólna sesja", M in (js(t2.web, "document.cookie") or "")); p.close(); wait(300); check("zamknięcie jednego nie psuje drugiego", js(t2.web, "localStorage.length") == 1); p2.close(); wait(1500); alive()
    check("po zamknięciu: żadnego śladu na dysku", not traces(), traces()); check("po zamknięciu nie ma pytania ani listy zamkniętych kart", M not in json.dumps(w._closed, default=str))
    p = window(True); PAGES["/pusto"] = HEAD % "pusto"; t = tab(U(host, "/pusto"), p); check("nowe okno prywatne zaczyna od zera", js(t.web, "document.cookie+localStorage.length") == "0", js(t.web, "document.cookie+localStorage.length")); p.close()
    t = tab(U(host, "/pusto")); check("zwykłe okno nie widzi ciasteczek prywatnych", js(t.web, "document.cookie+localStorage.length") == "0"); w.close_tab(t)
    no_errors()
    home = HOME / "dom"; home.mkdir()   # osobne procesy: usunięcie kontenera, a potem ponowne uruchomienie Luny
    out = child("_kontener", home).communicate(timeout=90)[0]; print(out); check("usuwanie kontenera", re.search(r"PODSUMOWANIE [1-9]\d* 0", out), out[-500:])
    d = home / ".luna_profile" / "kontenery" / "praca-ab12cd"; before = d.exists(); out = child("_porzadki", home).communicate(timeout=60)[0]
    check("po ponownym uruchomieniu dane usuniętego kontenera znikają z dysku", before and "FOLDER False" in out, (before, out[-300:]))


def czesc_kontener():
    global w
    w = luna.Browser(); w.resize(1100, 800); w.show(); wait(200)
    # kontener: usunięty znika z dysku, karty we wszystkich oknach przechodzą do zwykłego profilu
    KM = "kontenerslad"; PAGES["/k"] = HEAD % "k" + f"<script>localStorage.setItem('{KM}','{KM}');document.cookie='{KM}=1;max-age=99999'</script>"; c = {"id": "praca-ab12cd", "name": "Praca", "color": "#5b9bff"}; w.containers().append(c)
    b = window(); b.new_tab(container=c["id"]).go(U("kont", "/k")); w.new_tab(container=c["id"]).go(U("kont", "/k")); wait(1500); d = HOME / ".luna_profile" / "kontenery" / c["id"]; check("kontener ma własny folder", d.is_dir())
    s = luna.SettingsDialog(w.store, None, w); pg = luna.page_privacy(s)
    old = luna.QMessageBox.question; luna.QMessageBox.question = lambda *a, **k: luna.QMessageBox.StandardButton.Yes; lst = next(x for x in pg.findChildren(luna.QListWidget) if any("Praca" in x.item(i).text() for i in range(x.count())))
    lst.setCurrentRow(next(i for i in range(lst.count()) if "Praca" in lst.item(i).text())); nb = next(x for x in pg.findChildren(QPushButton) if x.text() == "Nowy kontener…"); next(x for x in nb.parentWidget().findChildren(QPushButton) if x.text() == "Usuń").click(); luna.QMessageBox.question = old; wait(500)
    check("karty usuniętego kontenera we wszystkich oknach przechodzą do zwykłego profilu", not any(t.container for x in luna.browser_windows() for t in x.all_tabs()), [(x is w, t.container) for x in luna.browser_windows() for t in x.all_tabs()])
    no_errors("kontenery: bez wyjątków"); w.close(); w.store.save_settings(); wait(300); print("PODSUMOWANIE", RES["n"], len(RES["fail"]), flush=True); os._exit(0)


def czesc_porzadki():
    """Sam start danych Luny – usuwa foldery usuniętych kontenerów."""
    luna.Store(); print("FOLDER", (HOME / ".luna_profile" / "kontenery" / "praca-ab12cd").exists(), flush=True); os._exit(0)


# ------------------------------------------------------------------ synchronizacja: konflikty, przerwania, różne zegary
class Clock:
    """Zegar komputera w luna.py z przesunięciem (time.time w module luna)."""

    def __init__(self):
        self.off = 0

    def __getattr__(self, n):
        return getattr(time, n)

    def time(self):
        return time.time() + self.off


class Device:
    """Jeden komputer: własne dane, sejf, stan synchronizacji i zegar. use() podkłada je pod Lunę."""
    now = None

    def __init__(self, name, off):
        self.off, self.data = off, {"items": [{"name": "Start", "url": "https://start.pl"}], "books": [], "high": {}, "later": [], "remote": {},
                                    "vault": {"logins": [], "never": [], "ddg": "", "sync_pw": "haslo-sync"}, "set": {"sync": {"device": name, "name": name, "on": True, "folder": str(HOME / "chmura")}, "engine": "Brave"}}

    def use(self):
        st, rl, V = w.store, luna.ReadLater.get(), luna.VAULT[0]
        if Device.now is not None:
            Device.now.data = {"items": st.items, "books": luna.Bookmarks.items(), "high": luna.Highlights.data(), "later": rl.items, "remote": SM.remote, "vault": V.data, "set": {k: st.settings.pop(k) for k in ["sync", *luna.SYNC_SETTINGS] if k in st.settings}}
        d = self.data; st.items, luna.Bookmarks._items, luna.Highlights._data, rl.items, SM.remote, V.data = d["items"], d["books"], d["high"], d["later"], d["remote"], d["vault"]; st.settings.update(d["set"]); CLOCK.off = self.off; Device.now = self
        return self

    def view(self):
        self.use(); V = luna.VAULT[0]
        return json.dumps({"k": w.store.items, "z": luna.Bookmarks.items(), "h": luna.Highlights.data(), "p": sorted((x["origin"], x["user"], x["pw"]) for x in V.logins()), "a": V.data.get("addresses", []), "c": luna.ReadLater.get().items, "e": w.store.settings.get("engine"), "n": w.store.settings.get("sleep_after")}, sort_keys=True)


CLOCK, SM = Clock(), None


def edit(r, n):
    """Losowa zmiana na bieżącym komputerze; zwraca opis."""
    V = luna.VAULT[0]; k = r.randrange(9); o = f"https://s{r.randrange(3)}.pl"
    if k < 3:
        V.put(o, "u", f"h{n}")
    elif k == 3:
        V.remove(o, "u")
    elif k == 4:
        V.remove(o, "u"); V.put(o, "u", f"od-nowa{n}")
    elif k == 5:
        luna.Bookmarks._items = (luna.Bookmarks.items() + [{"title": f"z{n}", "url": f"https://z{n}.pl"}])[-6:] if r.random() < .7 else luna.Bookmarks.items()[1:]
    elif k == 6:
        w.store.items = (w.store.items + [{"name": f"k{n}", "url": f"https://k{n}.pl"}])[-6:]
    elif k == 7:
        V.data["addresses"] = [{"street": f"Ulica {n}", "ts": n}]
    else:
        w.store.settings["sleep_after"] = 5 + n
    return k, o


def swap(a, b):
    """Wymiana jak w Luna Link: b wysyła swoje dane, a scala i odsyła, b scala odpowiedź."""
    b.use(); out = json.loads(json.dumps(SM.payload())); a.use(); SM.merge(out); back = json.loads(json.dumps(SM.payload())); b.use(); SM.merge(back)


def czesc_synchronizacja():
    global SM
    luna.time = CLOCK; (HOME / "chmura").mkdir(exist_ok=True); SM = luna.SyncManager(w.store); luna.sync_touch = lambda *a: None
    for seed in range(12):   # po kolei: zmiana na losowym komputerze, wymiana – ostatnia zmiana zawsze obowiązuje, zegary różne o godziny i lata
        r = random.Random(seed); offs = r.choice([[0, 0, 0], [0, 7200, -7200], [0, 86400 * 400, -30], [-86400 * 3000, 0, 5]]); D = [Device(f"{i}{seed}", o) for i, o in enumerate(offs)]; bad = []
        for _ in range(2):
            for a, b in ((0, 1), (1, 2), (0, 2)):
                swap(D[a], D[b])
        for n in range(30):
            d = r.choice(D).use(); what = edit(r, n); want = d.view(); order = [x for x in D if x is not d]
            for x in order:
                swap(x, d)
            if any(x.view() != want for x in D):
                bad.append((n, what, [x.off for x in D], want[:300], [x.view()[:300] for x in D if x.view() != want][:1])); break
        check(f"ostatnia zmiana wygrywa na wszystkich komputerach (ziarno {seed}, zegary {offs})", not bad, bad[:1])
    for seed in range(12):   # zmiany jednocześnie na kilku komputerach: po wymianach wszystkie mają to samo
        r = random.Random(100 + seed); D = [Device(f"{i}{seed}", r.choice([0, 0, 3600, -3600])) for i in range(4)]
        for n in range(25):
            for x in r.sample(D, r.randrange(1, 4)):
                x.use(); edit(r, n * 10 + D.index(x))
            if r.random() < .6:
                swap(*r.sample(D, 2))
        for _ in range(4):
            for a in range(4):
                for b in range(a):
                    swap(D[a], D[b])
        views = [x.view() for x in D]; check(f"po konfliktach wszystkie komputery zgodne (ziarno {seed})", len(set(views)) == 1, [v[:500] for v in dict.fromkeys(views)][:2])
    # przez folder w chmurze: plik ucięty, obcy, z innym hasłem, folder znika w trakcie, pełny dysk
    A, B = Device("aaaa", 0), Device("bbbb", 500); A.use(); luna.VAULT[0].put("https://x.pl", "u", "jeden"); luna.Bookmarks._items = [{"title": "A", "url": "https://a.pl"}]; SM.write(); F = HOME / "chmura" / "Luna-sync"; f = F / "aaaa.lunasync"
    if not f.exists():
        F.mkdir(exist_ok=True); SM.write()
    check("plik synchronizacji zapisany i zaszyfrowany", f.exists() and b"jeden" not in f.read_bytes(), SM.error); good = f.read_bytes(); B.use(); r = random.Random(3)
    for n in range(25):   # przerwane wysyłanie do chmury: ucięty albo przekłamany plik
        x = bytearray(good[:r.randrange(len(good))]) if n % 2 else bytearray(good)
        if n % 2 == 0:
            x[r.randrange(len(x))] ^= 1 << r.randrange(8)
        f.write_bytes(bytes(x)); SM.read_all()
    check("ucięte i przekłamane pliki: nic nie wczytane, jest komunikat", not luna.VAULT[0].logins() and SM.error, (luna.VAULT[0].logins(), SM.error))
    f.write_bytes(good); SM.read_all(); check("dokończony plik: dane wczytane, komunikat znika", [x["pw"] for x in luna.VAULT[0].logins()] == ["jeden"] and luna.Bookmarks.items() and not SM.error, SM.error)
    luna.Bookmarks._items = luna.Bookmarks.items() + [{"title": "B", "url": "https://b.pl"}]; luna.VAULT[0].put("https://x.pl", "u", "dwa"); full = F / "bbbb.lunasync"; SM.write(); before = full.read_bytes()
    with NoSpace():
        SM.write()
    check("pełny dysk: poprzedni plik synchronizacji cały, jest komunikat", full.read_bytes() == before and SM.error); SM.write(); check("miejsce wróciło: komunikat znika", not SM.error, SM.error)
    A.use(); SM.read_all(); check("zmiany wróciły na pierwszy komputer", [x["pw"] for x in luna.VAULT[0].logins()] == ["dwa"] and len(luna.Bookmarks.items()) == 2, (luna.VAULT[0].logins(), luna.Bookmarks.items()))
    shutil.rmtree(F); SM.write(); SM.read_all(); (HOME / "chmura").rename(HOME / "chmura2"); SM.write(); SM.read_all(); check("folder zniknął: dane na miejscu", len(luna.Bookmarks.items()) == 2)
    # zepsute dane od innego urządzenia nie psują Luny
    p = json.loads(json.dumps(SM.payload())); p["device"] = "zly"; far = int(time.time()) + 9 * 10 ** 6
    for k in p["mtime"]:
        p["mtime"][k] = far
    p["cols"].update(tiles=[None, 5, {"name": "x"}, {"url": "https://ok.pl"}], bookmarks=["x", {"url": "https://ok2.pl"}, {"title": "bez"}], readlater=[{"url": "https://ok3.pl"}, []], highlights={"https://a.pl": [None], "x": 5}, settings={"features": 7, "workspaces": [1, "Praca"], "containers": [None, {"id": 1}], "sleep_after": "x"})
    SM.merge(p); exercise(); check("zepsute wpisy pominięte, dobre wczytane", any(x["url"] == "https://ok.pl" for x in w.store.items) and any(x["url"] == "https://ok2.pl" for x in luna.Bookmarks.items()), (w.store.items, luna.Bookmarks.items()))
    no_errors()


# ------------------------------------------------------------------ połączone urządzenia: prawdziwa Luna i drugie urządzenie przez localhost
def czesc_urzadzenia():
    L = luna.luna_link; L.local_ips = lambda: ["127.0.0.1"]; _srv = L.ThreadingHTTPServer.__init__
    L.ThreadingHTTPServer.__init__ = lambda s, addr, h, *a: _srv(s, ("127.0.0.1", 0), h, *a); L.Link._start_discovery = lambda s: None   # tylko localhost, bez ogłoszeń w sieci
    luna.LinkManager.files_dir = lambda s: str(HOME / "Odebrane"); log = []

    class Phone(L.Handler):
        def features(self): return ["open", "tabs", "clip", "sync", "files", "notify"]
        def allowed(self, f, p): return True
        def on_open(self, p, url, title): log.append(url)
        def on_sync(self, p, d): log.append("sync"); return {"v": 1, "device": "tel", "cols": {"bookmarks": [{"title": "tel", "url": "https://tel.pl"}]}, "mtime": {"bookmarks": int(time.time()) + 10 ** 7}}
        def files_dir(self): return str(HOME / "TelOdebrane")
        def offer_files(self, s, f): return list(range(len(f)))
    luna.link_cfg(w.store)["on"] = True; m = luna.link_manager(w.store) or luna.link_manager(); check("Luna Link działa", m.start(), m.error); a = m.link; ph = L.Link(HOME / "tel.json", Phone(), name="Telefon", dev_type="phone", port=0, discovery=False); ph.start(); m.reachable = lambda pid: True

    def bg(fn, ms=20000):   # wywołanie z „telefonu” w tle; pętla Luny działa
        out = []; threading.Thread(target=lambda: out.append(_try(fn)), daemon=True).start(); until(lambda: out, ms); return out[0] if out else "brak odpowiedzi"

    def _try(fn):
        try:
            return fn()
        except Exception as e:
            return e
    d = L.Link.parse_pair_uri(a.pair_uri()); r = bg(lambda: ph.pair_with("127.0.0.1", a.port, a.fp, d["code"])); check("parowanie", isinstance(r, dict) and ph.id in a.peers(), r); a.state["peers"][ph.id].update(addr="127.0.0.1", port=ph.port); a.save()
    n = len(w.all_tabs()); r = bg(lambda: ph.open_on(a.id, U("tel", "/x"))); check("strona z telefonu otwiera się w karcie", until(lambda: len(w.all_tabs()) == n + 1), r)
    # synchronizacja: telefon z zegarem o miesiące do przodu, potem zmiana na komputerze
    m._sync_one(ph.id); check("dane z telefonu wczytane", until(lambda: any(x["url"] == "https://tel.pl" for x in luna.Bookmarks.items()), 8000), luna.Bookmarks.items()); luna.Bookmarks._items = luna.Bookmarks.items() + [{"title": "pc", "url": "https://pc.pl"}]
    m._sync_one(ph.id); until(lambda: not m._busy_sync, 8000); wait(300); check("zmiana po danych z zegara w przyszłości nie jest cofana", any(x["url"] == "https://pc.pl" for x in luna.Bookmarks.items()), luna.Bookmarks.items())
    # wiele wymian naraz i zmiany w trakcie
    rs = []; ths = [threading.Thread(target=lambda i=i: rs.append(_try(lambda: ph.sync_with(a.id, {"v": 1, "device": "tel", "name": "Telefon", "cols": {"readlater": [{"id": f"{i:012x}", "url": f"https://r{i}.pl", "title": "r"}]}, "mtime": {"readlater": 10 ** 10 + i}, "tabs": []}))), daemon=True) for i in range(12)]
    [t.start() for t in ths]; until(lambda: len(rs) == 12, 20000); check("12 synchronizacji naraz: każda dostaje odpowiedź, wygrywa najnowsza", len(rs) == 12 and all(isinstance(x, dict) for x in rs) and [x["url"] for x in luna.ReadLater.get().items] == ["https://r11.pl"], (rs[:1], luna.ReadLater.get().items))
    # pliki: przerwane w połowie, urwane połączenie, ponowione
    big = HOME / "duzy.bin"; big.write_bytes(os.urandom(6 << 20)); luna.link_cfg(w.store).setdefault("features", {}); m.feat = lambda k: k not in ("clip",); got = HOME / "Odebrane"; cut = [0]

    def stop():
        cut[0] += 1; return cut[0] > 6
    r = bg(lambda: ph.send_files(a.id, [str(big)], None, stop)); wait(500); check("przerwane wysyłanie: błąd i żadnych resztek", isinstance(r, L.LinkError) and not (got.exists() and list(got.iterdir())), (r, got.exists() and list(got.iterdir())))

    def torn():
        offer = ph._call("127.0.0.1", a.port, a.fp, "POST", "/v1/files", {"files": [{"name": "urwany.bin", "size": 1 << 20, "sha256": "0" * 64}]}, token=ph.peers()[a.id]["token"], timeout=20); c = ph._conn("127.0.0.1", a.port, a.fp, 5)
        c.putrequest("PUT", f"/v1/files/{offer['session']}/0"); [c.putheader(k, v) for k, v in ph._headers(ph.peers()[a.id]["token"], {"Content-Length": str(1 << 20)}).items()]; c.endheaders(); c.send(b"x" * 70000); c.sock.close(); return "ok"
    bg(torn); wait(1500); check("urwane połączenie: brak niepełnego pliku", not (got.exists() and list(got.iterdir())), got.exists() and list(got.iterdir()))
    r = bg(lambda: ph.send_files(a.id, [str(big)])); check("ponowione wysyłanie: plik bajt w bajt", r == 1 and (got / "duzy.bin").read_bytes() == big.read_bytes(), r)
    # urządzenie znika w trakcie i wraca
    ph.stop(); m._sync_one(ph.id); check("urządzenie niedostępne: synchronizacja nie utyka", until(lambda: not m._busy_sync, 15000)); m.send_url(ph.id, "https://x.pl"); check("niedostępne: komunikat", until(lambda: "Nie udało się wysłać" in w.notice.text.text(), 15000), w.notice.text.text())
    ph.start(); a.state["peers"][ph.id].update(port=ph.port); m.send_url(ph.id, "https://wrocil.pl"); check("po powrocie działa", until(lambda: "https://wrocil.pl" in log, 10000), log[-2:])
    # restart: tożsamość i sparowania zostają, także przy pliku zablokowanym albo uszkodzonym
    ident = a.id; m.stop(); path = luna.LINK_STATE; check("po restarcie to samo urządzenie", L.Link(path, port=0, discovery=False).peers().keys() == {ph.id}); lock = Locked(path); lock.__enter__(); threading.Timer(.25, lambda: lock.__exit__()).start(); x = L.Link(path, port=0, discovery=False)
    check("plik zablokowany na chwilę przy starcie: tożsamość i sparowania zostają", x.id == ident and ph.id in x.peers(), (x.id, ident))
    with Locked(path):
        x = L.Link(path, port=0, discovery=False)
    x.set_name("Nowy"); old = path.with_name(path.name + ".uszkodzony"); check("plik zablokowany dłużej: stary stan odłożony, nie zniszczony", old.exists() and json.loads(old.read_text(encoding="utf-8"))["id"] == ident)
    path.write_text('{"id": "abc', encoding="utf-8"); x = L.Link(path, port=0, discovery=False); x.set_name("N2"); check("plik ucięty: Luna Link startuje", len(x.id) == 16 and json.loads(path.read_text(encoding="utf-8"))["name"] == "N2"); ph.stop(); no_errors()


# ------------------------------------------------------------------ błędy znalezione przez część „losowe”, odtworzone krok po kroku
def czesc_regresje():
    # zamknięte okno (jego panele widgetów) nie reaguje już na zmiany układu i funkcji
    w.new_window(); b = luna.WINDOWS[-1]; wait(200); b.close(); wait(300); flush_deleted(); w.store.layout_changed.emit(); w.store.set_feature("right", False); w.store.set_feature("right", True); wait(200)
    no_errors("zmiana układu paneli po zamknięciu drugiego okna")
    # pionowe karty: panel schowany, karta zamknięta, panel pokazany
    ts = [tab(U("a", f"/v{i}")) for i in range(3)]; w.store.set_feature("vertical_tabs", True); wait(100); w.toggle_tab_popup(); check("panel schowany", not w.tabpanel.isVisible())
    w.close_tab(ts[1], remember=False); wait(50); flush_deleted(); w.toggle_tab_popup(); check("pokazany panel zna obecne karty", set(map(id, w.tabpanel.tabs.values())) == set(map(id, w.all_tabs())), (len(w.tabpanel.tabs), len(w.all_tabs())))
    for i in range(w.tabpanel.tree.topLevelItemCount()):
        it = w.tabpanel.tree.topLevelItem(i)
        try:
            it and w.tabpanel.tree.itemClicked.emit(it, 0)
        except RuntimeError as e:
            ERRORS.append(str(e))
    no_errors("klikanie w kolejne karty panelu"); w.store.set_feature("vertical_tabs", False)
    # usunięcie przestrzeni przy wyłączonej funkcji przestrzeni: wszystkie karty należą do niej
    w.workspaces()[:] = ["Ogólna", "Praca"]; w.ws = "Ogólna"; w.store.set_feature("workspaces", False)
    for t in w.all_tabs():
        t.ws = "Ogólna"
    old = luna.QMessageBox.question; luna.QMessageBox.question = lambda *a, **k: luna.QMessageBox.StandardButton.Yes; w.delete_ws(); luna.QMessageBox.question = old; wait(200)
    check("po usunięciu przestrzeni okno ma kartę", w.stack.count() >= 1 and w.bar.count() == w.stack.count() and w.cur() is not None, (w.stack.count(), w.bar.count())); w.palette(); w._palette.hide()
    no_errors("po usunięciu przestrzeni"); w.store.set_feature("workspaces", True)
    # menu przy kursorze i menu Luny nie zostają w pamięci (dokładniej: część „obciazenie”)
    n = len(w.findChildren(luna.QMenu))
    for _ in range(5):
        QTimer.singleShot(0, lambda: app.activePopupWidget() and app.activePopupWidget().close()); w.tab_menu(w.cur(), QPoint(0, 0)); w.burger_menu(); flush_deleted()
    check("menu nie gromadzą się", len(w.findChildren(luna.QMenu)) - n < 20, (n, len(w.findChildren(luna.QMenu))))


# ====KONIEC====
w = None


def start():
    global w
    try:
        if not CHILD:
            w = luna.Browser(); w.resize(1100, 800); w.show(); wait(200)
        globals()["czesc" + (PART if CHILD else "_" + PART)]()
    except BaseException:
        import traceback
        check("część doszła do końca", False, traceback.format_exc())
    finish()


QTimer.singleShot(0, start); app.exec()
