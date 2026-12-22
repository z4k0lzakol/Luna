# To samo co examples/proba.rs, ale oryginalną Luną (luna.py).
import json, os, sys, threading, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from wspolne import luna
argv = sys.argv[1:]; home = os.environ["LUNA_TEST_HOME"]
L = luna(home, *[a for a in argv if a not in ("magazyn", "siec", "profil")])
from PyQt6.QtCore import QCoreApplication, QTimer
from PyQt6.QtWidgets import QApplication, QWidget
app = QApplication(sys.argv); cmd = argv[0]
def say(a, b): print(json.dumps([a, b]), flush=True)
if cmd == "magazyn":
    L.Store.fetch_icon = lambda *a, **k: None; L.Store.fetch_weather = lambda s: None
    s = L.Store(); n = [0] * 4
    def inc(i): n[i] += 1
    for i, g in enumerate((s.changed, s.weather_changed, s.layout_changed, s.features_changed)): g.connect(lambda i=i: inc(i))
    L.FEAT_STORE.append(s)
    out = [json.loads(json.dumps([s.items, s.recent, s.history, s.settings, L.CURRENT[0], L.GLASS_ALPHA[0], True]))]
    def feat(a, b): s.set_feature(a, b); return s.feature(a)
    F = {"engine": lambda a: s.set_engine(a), "feature": feat, "features": lambda: [s.feature(k) for k in L.FEATURES], "wcfg": lambda: [s.wcfg(k) for k in L.WIDGETS], "set_wcfg": lambda w, e, k: s.set_wcfg(w, e, **k),
         "side": lambda: [s.side_order("left"), s.side_order("right")], "layout": s.apply_layout, "add": s.add, "recent": s.add_recent, "bump": lambda n, e: s.bump_day(n, e), "remove": lambda t: s.remove_history(lambda h: t in h["url"]),
         "clear": s.clear_history, "streak": lambda: list(s.streak()), "stats": s.stats, "save": lambda: (s.save(), s.save_settings()) and None, "quiet": s.save_quiet, "city": s.set_city,
         "failed": lambda: [f in L.LOAD_FAILED for f in (".luna.json", ".luna_ustawienia.json", ".luna_historia.json", ".luna_ostatnie.json")], "frozen": lambda v: L.FROZEN.__setitem__(0, v)}
    for o in json.load(sys.stdin): r = F[o[0]](*o[1:]); out.append(json.loads(json.dumps([r, n])))
    print(json.dumps(out), flush=True); os._exit(0)
if cmd == "siec":
    L.Store.fetch_icon = lambda *a, **k: None; s = L.Store(); urls = json.load(sys.stdin); out = {}
    def got(i, raw):
        def f(d, e, st):
            out[i] = [d.decode("utf-8", "replace") if raw else d, e is not None, st]
            if len(out) == len(urls): app.quit()
        return f
    for i, (u, raw) in enumerate(urls): s.http(u, got(i, raw), headers={"Add-Padding": "tak"}, timeout=3000, raw=raw)
    app.exec(); print(json.dumps([out[i] for i in range(len(urls))]), flush=True); os._exit(0)
if cmd == "profil":
    lock = L.profile_lock(L.PROFILE); urls, c = L.startup_urls(sys.argv), L.startup_cmd(sys.argv); end = time.time() + 15   # pętla z końca luna.py
    while not lock.tryLock(200):
        if L.forward_to_running(urls, c): say("PRZEKAZANO", ""); os._exit(0)
        if time.time() >= end: say("ZAJETY", ""); os._exit(0)
    class Okno(QWidget):
        def __init__(s, private=False): super().__init__(); s.private = private; s.show()
        def open_url_new_tab(s, u): say("URL", u)
        def new_tab(s): say("KARTA", "")
        def new_window(s, p): say("OKNO", "prywatne" if p else ""); L.WINDOWS.append(Okno(p))
    g = Okno(); srv = L.listen_for_instances(app, g); say("DZIALA", L.app_user_model_id())
    threading.Thread(target=lambda: (sys.stdin.read(1), os._exit(0) if "--zabij" in argv else lock.unlock() or os._exit(0)), daemon=True).start(); app.exec()
