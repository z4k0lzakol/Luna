# Porównanie luna-base z luna.py: magazyn danych, sieć, blokada profilu i przekazywanie linków, dziennik awarii, instalacja.
#   python -I porownaj.py <proba.exe> [--rejestr]     (proba.exe: cargo build -p luna-base --example proba)
import concurrent.futures as cf, ctypes, hashlib, http.server, json, os, random, re, shutil, subprocess, sys, tempfile, threading, time
from datetime import date, timedelta
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE); EXE = os.path.abspath(sys.argv[1]); PY = [sys.executable, "-I", os.path.join(HERE, "proba.py")]
TMP = tempfile.mkdtemp(prefix="luna_base_por_"); good = bad = 0
def ok(name, cond, info=""):
    global good, bad
    if cond: good += 1
    else: bad += 1; print("ŹLE:", name, str(info)[:1500])
def env(home, **k): return dict(os.environ, **{x: home for x in ("USERPROFILE", "HOME", "LOCALAPPDATA", "APPDATA", "LUNA_TEST_HOME")}, QT_QPA_PLATFORM="offscreen", USERNAME="Tést ąć-1", PYTHONIOENCODING="utf-8", **k)
def first(x, y):   # tylko miejsce pierwszej różnicy
    i = next((i for i, (a, b) in enumerate(zip(x, y)) if a != b), min(len(x), len(y))); return f"\n py …{x[max(0, i - 60):i + 200]}\n rs …{y[max(0, i - 60):i + 200]}"
def run(prog, home, args, inp="", **k):
    try: p = subprocess.run(prog + args, input=inp.encode(), capture_output=True, env=env(home, **k), timeout=40)
    except subprocess.TimeoutExpired as e: return "", f"PRZEKROCZONY CZAS {prog} {args} {home} {e.stdout} {e.stderr}", -1
    return p.stdout.decode("utf-8", "replace"), p.stderr.decode("utf-8", "replace"), p.returncode
def tree(home):
    out = {}
    for d, _, fs in os.walk(home):
        for f in fs:
            p = os.path.join(d, f); r = os.path.relpath(p, home)
            if r.startswith((".luna_ikony", ".luna_slowniki")): continue
            out[r] = re.sub(rb'"t": 1[789]\d{8}\b', b'"t": T', open(p, "rb").read())
    return out

# --- magazyn ---
today = date.today(); iso = lambda n: (today - timedelta(days=n)).isoformat(); R = random.Random(3)
days = {iso(n): R.choice([0, 1, 5, 2]) for n in range(0, 60)} | {iso(n): 1 for n in range(100, 140)} | {iso(1): 3, iso(2): 1, "2024-02-29": 2.5}
hist = [{"name": f"Strona {i} ż", "url": f"https://site{i % 700}.invalid/{i}", "t": 1700000000 - i} for i in range(1005)]
good_s = {"engine": "Google", "glass": 120, "features": {"left": False, "app_keywords": True, "nieznana": 1}, "widgets": {"notes": {"on": True, "side": "right", "order": 0, "x": [1, {"ą": None}]}, "calc": {"order": 2.5}}, "days": days,
          "gemini_key": "tajne", "ai_keys": {}, "notes": "zażółć \"gęślą\"\n\t\\ 😀 \u2028", "liczby": [1.0, 1e-7, 1e22, -0.0, 12345678.9]}
J = lambda v, **k: json.dumps(v, ensure_ascii=False, **k).encode()
S, D, H, Z = ".luna_ustawienia.json", ".luna.json", ".luna_historia.json", ".luna_ostatnie.json"
base = {S: J(good_s, indent=1), D: J([{"name": "Żółw", "url": "https://z.invalid/"}]), H: J(hist), Z: J(hist[:8])}
var = {"puste": {}, "dobre": {}, "crlf": {S: J(good_s, indent=1).replace(b"\n", b"\r\n"), D: b"[]\r\n"}, "ascii": {S: json.dumps(good_s).encode()}, "nan": {S: b'{"a": NaN, "b": [Infinity, -Infinity], "engine": 5, "glass": "99"}'},
       "uciete": {k: v[:len(v) // 2] for k, v in base.items()}, "uciete_kopia": {S: b'{"engine": "Bi', S + ".kopia": J({"engine": "Bing", "k": "ż"}), D: b"[{", D + ".kopia": b"[]"}, "zla_kopia": {S: b"{", S + ".kopia": b"[]", D: b"", D + ".kopia": b"\xff"},
       "zly_typ": {S: b"[]", D: b"{}", H: b"null", Z: b'"x"'}, "utf8": {S: b'{"a": "\xb3"}', D: b"\xff\xfe[]"}, "bom": {S: b"\xef\xbb\xbf{}", D: b"\xef\xbb\xbf[]"}, "zera": {S: b"\0" * 500, H: b"\0"}, "stary_uszk": {S: b"nic", S + ".uszkodzony": b"wczesniejszy"},
       "tylko_kopia": {S: None, D: None, S + ".kopia": J({"engine": "Bing"})}, "dziwne": {S: b'{"engine": null, "features": {"left": null, "right": 0, "markets": "nie"}, "widgets": {}, "glass": 7.9, "days": {}}'}, "silnik": {S: J({"engine": "Nieznany \u017c", "glass": True})},
       "powtorzone": {S: b'{"a": 1, "engine": "Bing", "a": 2, "engine": "Google"}'}, "katalog": {S: "DIR"}, "odczyt": {S: ("RO", J({"engine": "Bing"}))}}
W = ["streak", "todo", "notes", "calc", "pomodoro"]; ops = [["failed"], ["features"], ["wcfg"], ["side"], ["streak"], ["stats"], ["engine", "DuckDuckGo"], ["feature", "left", True], ["feature", "right", False], ["set_wcfg", "notes", True, {"on": False, "nowe": [1, "ż"]}], ["set_wcfg", "todo", False, {"side": "right"}],
    ["layout", ["calc", "notes"], ["streak", "todo"], {"calc": 1, "todo": 0}], ["wcfg"], ["side"], ["add", "Dom", "nas:5000", True], ["add", "Szukaj „ż”", "kot ż", False], ["recent", "A", "https://site3.invalid/3"], ["recent", "B ą", "https://b.invalid/x"], ["recent", "A2", "https://site3.invalid/3"],
    ["bump", 2, True], ["streak"], ["stats"], ["city", {"name": "Łódź", "lat": 51.77, "lon": 19, "cc": "PL"}], ["save"], ["remove", "site1"], ["save"], ["frozen", True], ["engine", "Bing"], ["save"], ["frozen", False], ["quiet"], ["recent", "C", "https://c.invalid/"], ["save"]]
more = [["clear"], ["stats"]]
def store_case(name):
    ex = var[name]; res = []; homes = []
    for who, prog in (("py", PY), ("rs", [EXE])):
        h = os.path.join(TMP, name, who); homes.append(h); os.makedirs(os.path.join(h, ".luna_ikony")); os.makedirs(os.path.join(h, ".luna_miniatury"))
        for x in ("https://site10.invalid/10", "https://b.invalid/x"): open(os.path.join(h, ".luna_miniatury", hashlib.sha1(x.encode()).hexdigest()[:24] + ".jpg"), "wb").write(b"x")
        for host in ("search.brave.com", "google.com", "duckduckgo.com", "bing.com", "startpage.com", "chatgpt.com", "claude.ai", "gemini.google.com", "chat.deepseek.com", "open.spotify.com", "discord.com", "ecosia.org", "qwant.com", "search.brave.com", "youtube.com", "pl.wikipedia.org", "nas"): open(os.path.join(h, ".luna_ikony", host + ".png"), "wb").write(b"")
        for f, v in ({} if name == "puste" else base | ex).items():
            p = os.path.join(h, f)
            if v == "DIR": os.mkdir(p)
            elif isinstance(v, tuple): open(p, "wb").write(v[1]); os.chmod(p, 0o444)
            elif v is not None: open(p, "wb").write(v)
        o, e, c = run(prog, h, ["magazyn"], json.dumps(ops + (more if name in ("dobre", "crlf") else [])))
        try: res.append(json.loads(o))
        except ValueError: res.append((c, o[-500:], e[-1500:]))
    return name, res, [tree(h) for h in homes]
def stores():
    with cf.ThreadPoolExecutor(4) as ex:
        for name, (a, b), (ta, tb) in ex.map(store_case, var):
            fa = isinstance(a, tuple) or isinstance(b, tuple); ok(f"{name}: działa", not fa, (a, b) if fa else "")
            if fa: continue
            for i, (x, y) in enumerate(zip(a, b, strict=True)):
                x, y = (re.sub(r'"t": 1[789]\d{8}\b', '"t": 0', json.dumps(q, ensure_ascii=False)) for q in (x, y))
                ok(f"{name}: wynik {([['start']] + ops + more)[i]}", x == y, first(x, y))
            ok(f"{name}: te same pliki", sorted(ta) == sorted(tb), (sorted(ta), sorted(tb)))
            for f in ta: ok(f"{name}: plik {f}", ta[f] == tb.get(f), first(ta[f], tb.get(f) or b""))

# --- sieć ---
class Srv(http.server.BaseHTTPRequestHandler):
    def log_message(s, *a): pass
    def do_GET(s):
        ua = s.headers.get("User-Agent", "") + "|" + s.headers.get("Add-Padding", ""); p = s.path
        body = {"/json": json.dumps({"ż": ua}, ensure_ascii=False).encode(), "/latin": '{"a": "\u00f3"}'.encode("latin-1"), "/zly": b"{nie", "/nan": b"[NaN]", "/404": b'{"e": 1}', "/bin": bytes(range(256)), "/pusty": b"", "/bom": b"\xef\xbb\xbf[1]"}.get(p, b"")
        if p == "/wolny": time.sleep(5)
        s.send_response(404 if p == "/404" else 302 if p == "/przek" else 200)
        if p == "/przek": s.send_header("Location", "/json")
        s.send_header("Content-Length", str(len(body))); s.end_headers()
        try: s.wfile.write(body)
        except OSError: pass
def network():
    srv = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Srv); srv.daemon_threads = True; srv.handle_error = lambda *a: None; threading.Thread(target=srv.serve_forever, daemon=True).start()
    u = f"http://127.0.0.1:{srv.server_port}"; urls = [[u + p, raw] for p in ("/json", "/latin", "/zly", "/nan", "/404", "/bin", "/pusty", "/bom", "/przek", "/wolny") for raw in (False, True)] + [["http://127.0.0.1:1/", False], ["zły adres", False]]
    r = []
    for who, prog in (("py", PY), ("rs", [EXE])): h = os.path.join(TMP, "siec", who); os.makedirs(h); o, e, _ = run(prog, h, ["siec"], json.dumps(urls)); r.append(json.loads(o) if o.strip() else [e])
    for i, (x, y) in enumerate(zip(*r)): ok(f"sieć {urls[i]}", json.dumps(x) == json.dumps(y), (x, y))
    ok("sieć: komplet", len(r[0]) == len(r[1]) == len(urls), r)

# --- blokada profilu i przekazywanie ---
class Proc:
    def __init__(s, prog, home, *a):
        s.p = subprocess.Popen(prog + ["profil", *a], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, env=env(home)); s.out = []; threading.Thread(target=lambda: [s.out.append(json.loads(l)) for l in s.p.stdout if l.startswith(b"[")], daemon=True).start()
    def wait(s, n, t=25):
        end = time.time() + t
        while len(s.out) < n and time.time() < end: time.sleep(.05)
        return s.out[:n]
    def end(s):
        try: s.p.stdin.write(b"x"); s.p.stdin.close()
        except OSError: pass
        s.p.wait(20)
def locks():
    for (a, pa), (b, pb) in ((x, y) for x in (("py", PY), ("rs", [EXE])) for y in (("py", PY), ("rs", [EXE]))):
        for prof in ("", "Praca ż"):
            n = f"{a}←{b} {prof}"; h = os.path.join(TMP, "blok", a + b + str(len(prof))); os.makedirs(h); extra = [f"--luna-profile={prof}"] if prof else []
            s = Proc(pa, h, *extra); ok(f"{n}: start", s.wait(1) == [["DZIALA", "pl.luna.browser" + ("." + prof if prof else "")]], s.out)
            f = open(os.path.join(h, "strona ż.html"), "w"); f.close(); uri = "file:///" + f.name.replace("\\", "/")
            c = Proc(pb, h, *extra, "https://a.pl/ż?q=1&b=„x”", f.name); ok(f"{n}: druga Luna przekazuje", c.wait(1) == [["PRZEKAZANO", ""]], c.out); c.p.wait(20)
            got = s.wait(3); ok(f"{n}: linki dotarły", len(got) == 3 and got[1] == ["URL", "https://a.pl/ż?q=1&b=„x”"] and got[2][0] == "URL" and got[2][1] == uri, got)
            for arg, want in (("--luna-new-tab", ["KARTA", ""]), ("--luna-private", ["OKNO", "prywatne"])):
                k = len(s.out); c = Proc(pb, h, *extra, arg); c.wait(1); c.p.wait(20); ok(f"{n}: {arg}", s.wait(k + 1)[k:] == [want], s.out)
            if prof == "": s.end()
            else: s.p.kill(); s.p.wait(20)   # awaria: porzucona blokada nie może zamknąć profilu na zawsze
            c = Proc(pb, h, *extra); ok(f"{n}: profil wolny po zamknięciu", c.wait(1)[:1] and c.out[0][0] == "DZIALA", c.out); c.end()

def is_default():   # sam odczyt
    import winreg
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https\UserChoice") as k: return str(winreg.QueryValueEx(k, "ProgId")[0] == "LunaHTML").lower()
    except OSError: return "false"
def crash():
    h = os.path.join(TMP, "awaria"); os.makedirs(h)
    o, e, c = run([EXE], h, ["awaria", "--padnij"]); ok("awaria: proces pada", c not in (0, 1), c); t = open(os.path.join(h, ".luna_awaria.log"), encoding="utf-8").read()
    ok("awaria: stos w pliku", "Windows fatal exception: access violation" in t and "proba.exe" in t, t)
    o, e, c = run([EXE], h, ["awaria"]); d = json.loads(o)[1]; ok("awaria: w dzienniku", c == 0 and "Luna zakończyła się awarią:\nWindows fatal exception" in d, o); ok("awaria: plik wyczyszczony", os.path.getsize(os.path.join(h, ".luna_awaria.log")) == 0)
    o, e, c = run([EXE], h, ["awaria", "--panika"]); d = json.loads(o.splitlines()[-1])[1]; ok("panika w Qt i w wątku: dziennik, program działa", c == 0 and "próba ąę" in d and "wątek ż" in d and "w tle" in d, (c, o[-800:], e[-800:]))
    o, e, c = run([EXE], h, ["pasek"]); ok("postęp na pasku zadań", json.loads(o)[1] == "null 420 -1 1000 null", o)
    os.makedirs(os.path.join(h, ".luna_profile_uzytkownikow", "Praca")); o, e, c = run([EXE], h, ["profile"]); ok("lista profili", json.loads(o)[1] == f'true ["", "Praca"] {is_default()}', o + e)

# --- instalacja: rejestr obu programów przekierowany do osobnych plików (RegLoadAppKey), prawdziwy HKCU nietknięty ---
def dump(hive):
    import winreg; k = ctypes.c_void_p(); assert ctypes.windll.advapi32.RegLoadAppKeyW(hive, ctypes.byref(k), 0x20019, 0, 0) == 0; out = {}
    def go(h, path):
        i = 0
        while True:
            try: n, v, t = winreg.EnumValue(h, i); out[path + "|" + n] = (v, t); i += 1
            except OSError: break
        i = 0
        while True:
            try: s = winreg.EnumKey(h, i); i += 1
            except OSError: break
            out[path + "\\" + s] = None
            with winreg.OpenKey(h, s) as c: go(c, path + "\\" + s)
    go(k.value, ""); ctypes.windll.advapi32.RegCloseKey(k); return out
REG_PY = r'''
import ctypes, os, sys, winreg
sys.path.insert(0, sys.argv[1]); from wspolne import luna
L = luna(os.environ["LUNA_TEST_HOME"]); from pathlib import Path
from PyQt6.QtWidgets import QApplication; app = QApplication([]); adv = ctypes.windll.advapi32; k = ctypes.c_void_p()
assert adv.RegLoadAppKeyW(os.environ["T_HIVE"], ctypes.byref(k), 0xF003F, 0, 0) == 0
HKCU = ctypes.c_void_p(winreg.HKEY_CURRENT_USER); assert adv.RegOverridePredefKey(HKCU, k) == 0
winreg.CloseKey(winreg.CreateKey(winreg.HKEY_CURRENT_USER, "LunaProba")); winreg.CloseKey(winreg.OpenKey(k.value, "LunaProba")); winreg.DeleteKey(k.value, "LunaProba")
ctypes.windll.shell32.SHChangeNotify = lambda *a: 0
assert not L.is_default_browser()
sys.frozen = True; sys.executable = os.path.join(os.environ["T_SRC"], "Luna.exe"); L._MSIX.append("")
exe = L.self_install(True)
if os.environ["T_STEP"] != "instalacja": assert L.register_default_browser(exe)
if os.environ["T_STEP"] == "usuniecie": L.unregister_default_browser()
adv.RegOverridePredefKey(HKCU, None); adv.RegCloseKey(k); os._exit(0)
'''
PROG = open(os.path.join(os.environ['SYSTEMROOT'], 'System32', 'whoami.exe'), 'rb').read()   # skrót wymaga prawdziwego programu
def registry():
    script = os.path.join(TMP, "rej.py"); open(script, "w", encoding="utf-8").write(REG_PY); testbin = os.environ["T_TESTY"]
    for step in ("instalacja", "domyslna", "usuniecie"):
        r = []
        for who in ("py", "rs"):
            h = os.path.join(TMP, "rej"); shutil.rmtree(h, ignore_errors=True); src = os.path.join(h, "src"); os.makedirs(os.path.join(src, "_internal", "ż")); inst = os.path.join(h, "Programy ż", "Luna"); os.makedirs(inst)
            for f, d in (("Luna.exe", PROG), ("_internal/a.dll", b"a" * 5000), ("_internal/ż/ó.txt", b"x")): open(os.path.join(src, f), "wb").write(d)
            open(os.path.join(inst, "stary.txt"), "w").close(); open(os.path.join(inst, "Luna.exe"), "wb").write(b"stara"); hive = os.path.join(TMP, f"rej_{step}_{who}.dat")
            e = dict(T_HIVE=hive, T_SRC=src, T_STEP=step, LUNA_INSTALL_DIR=inst.replace("\\", "/"), LUNA_SHORTCUT_DIR=os.path.join(h, "skroty"))
            o = run([sys.executable, "-I", script, HERE], h, [], **e) if who == "py" else run([testbin], h, ["--ignored", "--exact", "tests::instalacja_i_rejestr"], **e)
            ok(f"rejestr {step} {who}: działa", o[2] == 0, o); r.append(dump(hive))
            if who == "rs" and step == "usuniecie": time.sleep(6); ok("odinstalowanie: folder programu znika", not os.path.exists(inst)); continue
            ok(f"{step} {who}: pliki i skrót", sorted(os.listdir(inst)) == ["Luna.exe", "_internal", "stary.txt"] and os.path.getsize(os.path.join(inst, "Luna.exe")) == len(PROG) and os.path.exists(os.path.join(inst, "_internal", "ż", "ó.txt")) and os.listdir(os.path.join(h, "skroty")) == ["Luna.lnk"], (os.listdir(inst), os.path.getsize(os.path.join(inst, "Luna.exe")), os.listdir(os.path.join(h, "skroty"))))
        ok(f"rejestr {step}: identyczny ({len(r[0])} wpisów)", r[0] == r[1] and len(r[0]) > 10, {k: (r[0].get(k), r[1].get(k)) for k in set(r[0]) | set(r[1]) if r[0].get(k) != r[1].get(k)})
try:
    for f in (stores, network, locks, crash) + ((registry,) if "--rejestr" in sys.argv else ()): g = good; f(); print(f.__name__, good - g, flush=True)
finally: shutil.rmtree(TMP, ignore_errors=True)
print(f"zgodne {good}, różne {bad}"); sys.exit(bad > 0)
