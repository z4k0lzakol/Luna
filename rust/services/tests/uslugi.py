"""To samo co examples/uslugi.rs, ale na oryginale (luna.py).

    python uslugi.py obrazy SCENA.json KATALOG | python uslugi.py agent OPCJE.json     (USERPROFILE i HOME → katalog tymczasowy)
"""
import json, os, socket, struct, subprocess, sys, threading, time
from pathlib import Path
tryb, plik = sys.argv[1:3]; kat = sys.argv[3] if len(sys.argv) > 3 else ""; sys.argv = ["luna.py"]
assert "scratchpad" in os.path.expanduser("~").replace("\\", "/") or "Temp" in os.path.expanduser("~"), "tylko tymczasowy katalog domowy"
sys.path.insert(0, str(Path(__file__).resolve().parents[3]))
import luna, luna_link
from luna import *
from PyQt6.QtNetwork import QNetworkProxy, QNetworkProxyFactory
from PyQt6.QtWidgets import QAbstractButton
O = json.load(open(plik, encoding="utf-8")); LOG = []


class Local(luna_link.ThreadingHTTPServer):   # tylko 127.0.0.1 – bez pytania zapory
    def __init__(self, addr, h): super().__init__(("127.0.0.1", addr[1]), h)


luna_link.ThreadingHTTPServer = Local


def local_discovery(self):
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); lo = socket.inet_aton("127.0.0.1")
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1); s.bind(("127.0.0.1", self.discovery_port))
    s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_IF, lo); s.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP, struct.pack("4s4s", socket.inet_aton(luna_link.GROUP), lo))
    s.settimeout(1.0); self.udp = s
    for fn in (self._listen, self._announce_loop): threading.Thread(target=fn, daemon=True).start()


PyLink = luna_link.Link; PyLink._start_discovery = local_discovery


def make_link(path, h=None, name="", dev_type="desktop", **_):
    return PyLink(path, h, name=O.get("name") or "Komputer testowy", dev_type=dev_type, port=0, discovery=bool(O.get("discovery")), discovery_port=O.get("discovery_port") or 0)


make_link.parse_pair_uri = PyLink.parse_pair_uri; luna_link.Link = make_link


class TylkoTu(QNetworkProxyFactory):
    def queryProxy(self, q): return [QNetworkProxy(QNetworkProxy.ProxyType.NoProxy) if q.peerHostName() == "127.0.0.1" else QNetworkProxy(QNetworkProxy.ProxyType.HttpProxy, "127.0.0.1", 1)]


app = QApplication(["luna"]); app.setCursorFlashTime(0); app.setQuitOnLastWindowClosed(False); fab = TylkoTu(); QNetworkProxyFactory.setApplicationProxyFactory(fab)
luna.load_local_fonts(); app.setStyleSheet(luna.full_style())


class Okno(QMainWindow):
    def __init__(self, store, tabs, private):
        super().__init__(); self.store, self.tabs, self.private, self.primary = store, tabs, private, not private; self.resize(900, 600)
        c = QWidget(); self.setCentralWidget(c); v = QVBoxLayout(c); self.notice = NoticeBar(); v.addWidget(self.notice); v.addStretch(1); self.setObjectName("okno")
    def session_data(self): return {"tabs": self.tabs}
    def all_tabs(self): return [type("T", (), {"ws": w}) for w in ("Główna", "Używana")]
    def open_url_new_tab(self, u): LOG.append(["open", u])
    def cycle_tab(self, s): LOG.append(["cycle", s])
    def cur(self): return type("K", (), {"web": self})
    def on_new_release(self, v, u, a): LOG.append(["release", v, u]); auto_installer().fetch(v, a)
    def apply_update(self): LOG.append(["pull", *updater().pull()])


luna.Browser = Okno; luna._safe_js = lambda v, js, cb=None: LOG.append(["js", js])

store = Store()   # sejf zakłada Store
if O.get("bez_sejfu"): luna.VAULT.clear()
W = Okno(store, O.get("tabs") or [], False); P = Okno(store, [{"url": "https://tajne.example/", "title": "Tajne"}], True); W.show()
if O.get("files"): luna.LinkManager.files_dir = lambda self: O["files"]
up = O.get("up")
RUNS = []
if up is not None:
    luna.AutoInstaller.kind = staticmethod(lambda: up.get("kind")); luna.msix_family = lambda: "Luna_x" if up.get("msix") else ""
    if up.get("api"): luna.RELEASES_API = up["api"]
    if up.get("folder"): luna.AutoInstaller.folder = staticmethod(lambda: Path(up["folder"]))
    luna.updater(); U = luna.UPDATER[0]; U.repo = Path(up.get("repo") or HOME / "brak")
    praw_run, praw_popen = subprocess.run, subprocess.Popen
    def run(a, *k, **kw):
        if a[0] == "powershell" and up.get("signature"): return type("R", (), {"stdout": up["signature"], "returncode": 0})
        return praw_run(a, *k, **kw)
    class Popen(praw_popen):
        def __init__(self, a, *k, **kw):
            if a[0] in ("powershell", "/bin/bash") and "L_ARG" in (kw.get("env") or {}): RUNS.append([a[0], a[1:], [[x, y] for x, y in kw["env"].items() if x.startswith("L_")]]); self.returncode = 0; self._child_created = False; return
            super().__init__(a, *k, **kw)
    subprocess.run, subprocess.Popen = run, Popen
if O.get("qr"):
    def qr(t, px=4):
        p = QPixmap(O["qr"]); return p
    praw_qr = luna.qr_pixmap; luna.qr_pixmap = qr
    if not os.path.exists(O["qr"]): praw_qr("luna://pair?d=test", px=4).save(O["qr"])


def pump(n=6):
    for _ in range(n): app.processEvents()


class Dlg(QDialog):
    def __init__(self, page):
        super().__init__(W); self.store, self.browser = store, W; self.setObjectName("settings"); self.setWindowFlag(Qt.WindowType.FramelessWindowHint, True); self.resize(750, 590); l = QVBoxLayout(self); l.setContentsMargins(1, 1, 1, 1)
        st = QStackedWidget(); st.setObjectName("clear"); l.addWidget(st); st.addWidget({"devices": page_devices, "sync": page_sync}.get(page, page_updates)(self))


def click(w, t, n=0):
    b = [b for b in w.findChildren(QAbstractButton) if b.text() == t]
    if len(b) > n: b[n].click(); return True
    return False


def add_peer(l, p):
    import tempfile
    d = os.path.join(tempfile.mkdtemp(), "s.json"); o = PyLink(d, luna_link.Handler(), name=p["name"], dev_type=p["type"], port=0, discovery=False); o.start()
    k = PyLink.parse_pair_uri(l.pair_uri())["code"]; o.pair_with("127.0.0.1", l.port, l.fp, k); o.stop()


def obrazy():
    os.makedirs(kat, exist_ok=True); n = O["name_"]
    save = lambda s, w: w.grab().save(os.path.join(kat, n + s + ".png"), "PNG")
    if O.get("pw"): VAULT[0].data["sync_pw"] = O["pw"]
    lm = link_manager(store)
    if O.get("start"):
        lm.start()
        for x in O.get("near") or []: lm.link.saw(*x)
    sm = SyncManager(store); SYNC.append(sm)
    if O.get("sync"): sm.start()
    if O.get("sync_error"): sm.error = O["sync_error"]
    updater().state = O.get("state") or {}; updater().busy = bool(O.get("busy")); pg = O["page"]
    if pg == "pair":
        lm.link.pair_uri_ = lm.link.pair_uri; praw = lm.link.pair_uri; lm.link.pair_uri = lambda: "x"; lm.link.code = ("042917", time.time() + 300)
        d = PairDialog(W); lm.link.pair_uri = praw; d.show(); pump(); save("", d); add_peer(lm.link, O["paired"]); pump(); save("_po", d)
    elif pg == "menu":
        m = QMenu(W); m.addAction("Otwórz w nowej karcie"); m.addSeparator(); send_to_device_menu(W, m, "https://example.com/", "Tytuł"); m.addAction("Kopiuj adres"); m.popup(QPoint(5, 5)); pump(); save("", m)
        for a in m.actions():
            if a.menu(): a.menu().popup(QPoint(50, 5)); pump(); save("_pod", a.menu())
    else:
        d = Dlg(pg); d.show(); pump(); save("", d)
        if O.get("klik"):
            click(d, O["klik"]); t = time.time()
            while time.time() - t < 7: pump(); time.sleep(0.005)
            save("_klik", d)
        d.resize(750, 1500); pump(); save("_cala", d)
    lm.stop(); sys.stdout.flush(); os._exit(0)


def wyslij(d):
    sys.stdout.buffer.write((json.dumps(d, ensure_ascii=False) + "\n").encode()); sys.stdout.buffer.flush()


def bg(i, f):
    def run():
        try: wyslij({"id": i, "r": f()})
        except Exception as e: wyslij({"id": i, "err": str(e)})
    threading.Thread(target=run, daemon=True).start()


BG = object(); PG = [None]; MN = [None]; RAZ = set()


def peer_v(i, p): return {"id": i, "name": p["name"], "type": p.get("type"), "fp": p.get("fp")}


def raz(k, f):
    if k not in RAZ: RAZ.add(k); f()


def cmd(c):
    i, a, k = c["id"], c.get("a") or [], c["c"]; lm = link_manager(store); sm = lambda: lm._sm(); st = store.settings; v = VAULT[0] if VAULT else None
    if k == "start": ok = lm.start(); l = lm.link; return {"ok": ok, "error": lm.error, "port": l and l.port, "id": l and l.id, "fp": l and l.fp}
    if k == "stop": lm.stop(); return
    if k == "on": lm.set_on(a[0]); return
    if k == "feat": link_cfg(store)["feat"][a[0]] = bool(a[1]); store.save_soon(); lm._refresh_tabs(); return
    if k == "code": return PyLink.parse_pair_uri(lm.link.pair_uri())["code"]
    if k == "pair": bg(i, lambda: {"id": lm.link.pair_with(*a)["id"]}); return BG
    if k == "saw": lm.link.saw(*a); return
    if k == "peers": return [peer_v(*x) for x in lm.peers().items()]
    if k == "reachable": return lm.reachable(a[0])
    if k == "nearby": return [[n["id"], n["name"], n["type"], n["fp"], n["addr"], n["port"], bool(n.get("paired"))] for n in lm.link.nearby.values()]
    if k == "send_url": lm.send_url(*a); return
    if k == "send_files": n = lm.link.nearby.get(a[0]); lm.send_files(n if n and not n.get("paired") else a[0], a[1]); return
    if k == "cancel": lm._cancel = True; return
    if k == "sync": lm.sync_all(); return
    if k == "clip": QGuiApplication.clipboard().setText(a[0]); return
    if k == "secret": luna.copy_secret(a[0]); return
    if k == "clip?": return QGuiApplication.clipboard().text()
    if k == "notify": lm.notify_phones(*a); return
    if k == "remote": bg(i, lambda: lm.link.remote(*a)); return BG
    if k == "tabs": bg(i, lambda: lm.link.tabs_of(a[0])); return BG
    if k == "forget": lm.link.forget(*a); return
    if k == "set":
        w, x = a
        if w == "tiles": store.items = x; store.save()
        elif w == "bookmarks": Bookmarks._items = x; Bookmarks.save()
        elif w == "highlights": Highlights._data = x; Highlights.save()
        elif w == "readlater": ReadLater.get().items = x; ReadLater.get().save()
        elif w == "settings": st.update(x); store.save_settings()
        else: v.data[w] = x; v.save()
        return
    if k == "state":
        d = v.data if v else {}
        return {"tiles": store.items, "bookmarks": Bookmarks.items(), "highlights": Highlights.data(), "readlater": ReadLater.get().items, "settings": st, "logins": d.get("logins"), "deleted": d.get("deleted"), "addresses": d.get("addresses"),
                "link_tabs": [list(x) for x in lm.other_tabs()], "sync_tabs": [list(x) for x in sm().other_tabs()], "sync_error": sm().error, "peers": [peer_v(*x) for x in lm.peers().items()]}
    if k == "vault": return Vault().data   # na nowo z dysku
    if k == "file":
        try: return json.loads((HOME / a[0]).read_text(encoding="utf-8"))
        except (OSError, ValueError): return None
    n = W.notice if not c.get("bez") else None
    if k == "notice": return {"text": n.text.text(), "visible": n.isVisible(), "buttons": [n.btns.itemAt(j).widget().text() for j in range(n.btns.count())]}
    if k == "nclick": return click(n, a[0])
    if k == "log": r = list(LOG); LOG.clear(); return r
    if k == "sync_start": sm().start(); return
    if k == "sync_write": sm().write(); return
    if k == "sync_read": sm().read_all(); return
    if k == "page": PG[0] and PG[0].deleteLater(); PG[0] = Dlg(a[0]); PG[0].show(); return
    if k == "page_close": PG[0].deleteLater(); PG[0] = None; return
    if k == "labels": return [x.text() for x in PG[0].findChildren(QLabel) if not x.isHidden()]
    if k == "pclick": return click(PG[0], a[0], a[1] if len(a) > 1 else 0)
    if k == "check": PG[0].findChildren(QCheckBox)[a[0]].setChecked(a[1]); return
    if k == "edit": e = PG[0].findChildren(QLineEdit)[a[0]]; e.setText(a[1]); e.editingFinished.emit(); return
    m = QApplication.activeModalWidget()
    if k == "dialog":
        if m is None: return None
        if isinstance(m, QInputDialog): return f"input|{m.windowTitle()}|{m.labelText()}|{';'.join(m.comboBoxItems())}"
        if isinstance(m, QMessageBox): return f"msg|{m.windowTitle()}|{m.text()}"
        return f"okno|{m.windowTitle()}|"
    if k == "answer":
        S = QMessageBox.StandardButton
        if isinstance(m, QInputDialog): (m.setTextValue(a[0]), m.accept()) if a[1] else m.reject()
        elif isinstance(m, QMessageBox):
            for b in m.buttons():
                if m.standardButton(b) in ((S.Yes, S.Ok) if a[1] else (S.No,)): b.click(); return
            m.reject()
        elif m: m.reject()
        return
    if k == "menu":
        MN[0] = m = QMenu(); send_to_device_menu(W, m, *a); s = [x.menu() for x in m.actions()]
        return [len(m.actions()), [[x.text(), x.isEnabled()] for x in s[0].actions()] if s else []]
    if k == "trigger": MN[0].actions()[0].menu().actions()[a[0]].trigger(); return
    if k == "fetch":
        ai = auto_installer(); raz("ai", lambda: (ai.ready.connect(lambda *r: LOG.append(["ready", *r])), ai.failed.connect(lambda e: LOG.append(["failed", e])), ai.progress.connect(lambda p: LOG.append(["progress", p])))); ai.fetch(*a); return
    if k == "install": r = auto_installer().install(a[0]); return [r, RUNS]
    if k == "release": rc = ReleaseCheck(app); rc.found.connect(lambda v, u: LOG.append(["found", v, u, rc.assets])); rc.done.connect(lambda x: LOG.append(["done", x])); rc.check(); return
    if k == "up_check": u = updater(); u.result.connect(lambda s: LOG.append(["result", s["behind"], s["dirty"], s["error"], s["auth"], s.get("changes", [])])); u.check(); return u.available()
    if k == "up_news": u = updater(); u.news.connect(lambda *x: LOG.append(["news", *x])); u.changes_since(a[0], 5); return
    if k == "up_version": return updater().version()
    if k == "up_pull": return list(updater().pull())
    if k == "block": time.sleep(a[0] / 1000); return
    if k == "close_window": W.deleteLater(); return
    if k == "quit": t = time.time(); lm.stop(); wyslij({"id": i, "r": time.time() - t}); os._exit(0)
    return "nieznane polecenie " + k


class Most(QObject):
    linia = pyqtSignal(str)
    def odbierz(self, l):
        c = json.loads(l)
        try: r = cmd(c)
        except Exception as e: import traceback; traceback.print_exc(); r = f"WYJĄTEK {e!r}"
        if r is not BG: wyslij({"id": c["id"], "r": r})


def agent():
    m = Most(); m.linia.connect(m.odbierz)
    def czytaj():
        for l in sys.stdin.buffer: m.linia.emit(l.decode())
        os._exit(0)
    threading.Thread(target=czytaj, daemon=True).start(); wyslij({"ready": True}); app.exec(); os._exit(0)


obrazy() if tryb == "obrazy" else agent()
