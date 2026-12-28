"""Testy złożone całego programu: awarie, uszkodzone dane, setki kart, pamięć, dwa profile, zawieszone strony, pobieranie, formularze
z prawdziwym pisaniem, połączenie Rust–Python. Tymczasowy dom, tylko 127.0.0.1, bez okien na ekranie.

    python zlozone.py KATALOG [CZĘŚĆ[:ZIARNO] …]     (bez części – wszystkie, najwyżej 3 naraz; WERSJE=rs,py – które wersje)
"""
import ctypes, ctypes.wintypes as wt, hashlib, json, os, random, re, shutil, subprocess, sys, tempfile, threading, time
from pathlib import Path
TU = Path(__file__).resolve().parent; sys.path.insert(0, str(TU)); import serwer
CEL = Path(os.environ["CARGO_TARGET_DIR"]) / "debug"; SRC = {"rs": [str(CEL / "examples/okno.exe")], "py": [sys.executable, str(TU / "okno.py")]}; WERSJE = os.environ.get("WERSJE", "rs").split(",")
ENV = {"QT_QPA_PLATFORM": "offscreen", "QT_QPA_FONTDIR": "C:/Windows/Fonts", "LUNA_NO_SOUND": "1", "LUNA_NO_WELCOME": "1", "PYTHONIOENCODING": "utf-8"}
FLAGI = '--disable-gpu --log-level=3 --mute-audio --process-per-site ' + ('' if os.environ.get('BEZ_IZOLACJI') else '--site-per-process ') + '--host-resolver-rules="MAP * ~NOTFOUND , EXCLUDE *.localhost , EXCLUDE 127.0.0.1"'; ENV["QTWEBENGINE_CHROMIUM_FLAGS"] = ENV["LUNA_TEST_FLAGS"] = FLAGI
UST = {"tour_seen": True, "onboarded": True, "default_asked": True, "install_never": True, "last_ver": "1.0.20", "features": {"updates": False, "auto_update": False, "spellcheck": False, "suggest_net": False, "ui_sounds": False, "translate_offer": False, "adblock": False}}
ILE = [0, 0]; ILE_TYPOW = 24


def ok(war, co, szczeg=""):
    ILE[0] += 1
    if not war: ILE[1] += 1; print(f"  BŁĄD: {co} {str(szczeg)[:900]}", flush=True)
    return bool(war)


def az(f, s=12):
    t = time.time()
    while time.time() - t < s:
        r = f()
        if r: return r
        time.sleep(0.04)
    return f()


class Strony(serwer.H):
    """Do stron z serwer.py: /wolna – treść po kawałku, /plik – pobieranie, /przyjmij – odesłany formularz."""
    dane = []; stop = threading.Event()
    def do_GET(self):
        u = serwer.up.urlsplit(self.path); q = {k: v[0] for k, v in serwer.up.parse_qs(u.query).items()}
        try:
            if u.path == "/wolna":
                n = int(q.get("n", 40)); self.send_response(200); self.send_header("Content-Type", "text/html; charset=utf-8"); self.send_header("Content-Length", str(n * 1000 + 60)); self.end_headers(); self.wfile.write(f"<!doctype html><title>{q.get('t', 'Wolna')}</title><body>".ljust(60).encode())
                for _ in range(n):
                    if self.stop.wait(0.1): return
                    self.wfile.write(b"<p>x</p>".ljust(1000))
            elif u.path == "/plik":
                n = int(q.get("n", 1000)); d = (q.get("z", "A") * n).encode()[:n]; self.send_response(200); self.send_header("Content-Type", "application/octet-stream"); self.send_header("Content-Length", str(n + int(q.get("brak", 0)))); self.send_header("Content-Disposition", "attachment; filename*=UTF-8''" + serwer.up.quote(q["nazwa"], safe="")); self.end_headers(); w = float(q.get("wolno", 0))
                for i in range(0, n, 20000):
                    self.wfile.write(d[i:i + 20000])
                    if w and self.stop.wait(w): return
                if "brak" in q: self.close_connection = True
            elif u.path == "/pola":
                self.out(f"<!doctype html><meta charset=utf-8><title>{q.get('t', 'Pola')}</title><style>body{{margin:0;background:#222}}form{{padding:10px}}input,button{{display:block;width:300px;height:30px;margin:6px 0;box-sizing:border-box}}</style><form method=post action=/przyjmij>{FORM[q['f']]}<button id=ok>Wyślij</button></form>".encode())
            elif u.path == "/ramka":   # formularz w ramce z obcej witryny; ramka mówi stronie, co ma w polach
                self.out(f"<!doctype html><meta charset=utf-8><title>Ramka</title><style>body{{margin:0;background:#222}}iframe{{border:0;width:520px;height:420px;display:block}}</style><iframe src='http://b.localhost:{PORT}/wramce?f={q['f']}'></iframe><script>window.W=null;window.M=0;let o=performance.now();setInterval(()=>{{const n=performance.now();window.M=Math.max(window.M,n-o);o=n}},10);addEventListener('message',e=>{{if(Array.isArray(e.data))window.W=e.data;else window.F=e.data}})</script>".encode())
            elif u.path == "/wramce":
                self.out(f"<!doctype html><meta charset=utf-8><title>W ramce</title><style>body{{margin:0;background:#333}}form{{padding:10px}}input,button,a{{display:block;width:300px;height:30px;margin:6px 0;box-sizing:border-box}}</style><form method=post action=/przyjmij>{FORM[q['f']]}<button>Wyślij</button></form><a href='/s?t=Z+ramki' target=_blank style='position:absolute;left:10px;top:300px'>nowa karta</a><script>setInterval(()=>{{parent.postMessage([...document.querySelectorAll('input')].map(x=>x.value),'*');parent.postMessage({{pole:(document.activeElement||{{}}).name||'',ma:document.hasFocus()}},'*')}},60);addEventListener('message',e=>{{if(e.data==='licz'){{const t=performance.now();while(performance.now()-t<1200);}}}})</script>".encode())
            elif u.path == "/okienka":
                self.out(f"<!doctype html><title>{q['co']}</title><body style='background:#222'><script>window.N=0;setTimeout(()=>{{{OKIENKA[q['co']]}}},300)</script>".encode())
            else: super().do_GET()
        except OSError: pass
    def do_POST(self):
        b = self.rfile.read(int(self.headers.get("Content-Length") or 0)).decode(); Strony.dane.append({k: v[0] for k, v in serwer.up.parse_qs(b).items()}); self.out("<!doctype html><title>po wysłaniu</title><body style='background:#222'>".encode())


FORM = {"login": "<input name=login autocomplete=username><input name=haslo type=password autocomplete=current-password>",
        "karta": "<input name=n autocomplete=cc-name><input name=c autocomplete=cc-number><input name=e autocomplete=cc-exp><input name=v autocomplete=cc-csc>",
        "pulapka": "<input id=a1 autocomplete=address-line1><input id=a2 autocomplete=postal-code><input id=a3 autocomplete=address-level2>" + "".join(f"<input id=t{i} name=tel{i} autocomplete=tel style='{c}'><input id=e{i} name=email{i} autocomplete=email style='{c}'>" for i, c in enumerate(("opacity:0", "position:absolute;left:-9000px", "visibility:hidden", "width:1px;height:1px;border:0;padding:0", "display:none", "position:absolute;top:-500px")))
            + "<div style='height:0;overflow:hidden'><input id=t6 autocomplete=tel><input id=e6 autocomplete=email></div><div style='opacity:0'><input id=t7 autocomplete=tel><input id=e7 autocomplete=email></div>",
        "adres": "<input name=n autocomplete=name><input name=u autocomplete=street-address><input name=k autocomplete=postal-code><input name=m autocomplete=address-level2><input name=t autocomplete=tel><input name=e autocomplete=email>"}


OKIENKA = {"jeden": "alert('a');window.C=confirm('b');window.P=prompt('c','abc')", **{k: f"for(let i=0;i<400;i++){{{k}('x'+i);window.N++}}" for k in ("alert", "confirm", "prompt")}}


class Luna:
    """Program z pełnym oknem sterowany liniami JSON."""
    def __init__(self, v, dom, ust=None, pliki=None, czekaj=True, **o):
        self.v, self.dom, self.n, self.odp = v, Path(dom), 0, {}; self.dom.mkdir(parents=True, exist_ok=True)
        if ust is not None: (self.dom / ".luna_ustawienia.json").write_text(json.dumps({**UST, **ust, "features": {**UST["features"], **ust.get("features", {})}}, ensure_ascii=False), encoding="utf-8")
        for n, t in (pliki or {}).items(): (self.dom / n).write_bytes(t if isinstance(t, bytes) else json.dumps(t, ensure_ascii=False).encode())
        self.t = Path(str(self.dom) + "_test"); self.t.mkdir(exist_ok=True); o.setdefault("files", (self.t / "odebrane").as_posix()); o.setdefault("port", str(PORT)); o["out"] = (self.t / "obrazy").as_posix(); (self.t / "opcje.json").write_text(json.dumps(o, ensure_ascii=False), encoding="utf-8")
        self.err = open(self.t / "bledy.txt", "ab"); self.p = subprocess.Popen([*SRC[v], "agent", str(self.t / "opcje.json")], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.err, env=srodowisko(self.dom)); PROC.append(self.p)
        self.ev = threading.Condition(); threading.Thread(target=self._czytaj, daemon=True).start(); czekaj and self.czekaj("gotowe", 60)
    def _czytaj(self):
        for l in self.p.stdout:
            try: d = json.loads(l)
            except ValueError: continue
            if isinstance(d, dict) and ("id" in d or "gotowe" in d):
                with self.ev: self.odp["gotowe" if "gotowe" in d else d["id"]] = d; self.ev.notify_all()
        with self.ev: self.odp["koniec"] = 1; self.ev.notify_all()
    def bledy(self): return (self.t / "bledy.txt").read_text("utf-8", "replace")
    def czekaj(self, i, s=30):
        with self.ev: self.ev.wait_for(lambda: i in self.odp or "koniec" in self.odp, s)
        if i not in self.odp: raise RuntimeError(f"{self.v} {self.dom.name}: brak odpowiedzi {i}, stan programu {self.p.poll()}\n{self.bledy()[-1500:]}")
        return self.odp.pop(i).get("r")
    def poslij(self, c, *a):
        self.n += 1; self.p.stdin.write((json.dumps({"id": self.n, "c": c, "a": list(a)}, ensure_ascii=False) + "\n").encode()); self.p.stdin.flush(); return self.n
    def __call__(self, c, *a, s=30): return self.czekaj(self.poslij(c, *a), s)
    def krok(self, *k, s=30): return self("krok", list(k), s=s)
    def gotowe(self, s=15): time.sleep(0.08); r = az(lambda: not self("laduje"), s); return r
    def adres(self, u): self.krok("adres", u); return self.gotowe()
    def js(self, k, s=15): return self("zwroc", k, s=s)
    def pole(self, nazwa):   # kliknięcie w pole i nic więcej – dalej tylko klawiatura
        r = self.js(f"(()=>{{const r=document.querySelector('{nazwa}').getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]}})()"); self("klik", *r); time.sleep(0.05)
    def pasek(self): return self("pasek")["text"] if self("pasek")["visible"] else ""
    def zabij(self): self.p.kill(); self.p.wait(10)   # tylko program uruchomiony przez ten test
    def zamknij(self, s=25):
        """Zwykłe zamknięcie; zwraca (kod, czas)."""
        t = time.time(); self.poslij("koniec")
        try: k = self.p.wait(s)
        except subprocess.TimeoutExpired: k = "nie kończy się"; self.zabij()
        return k, time.time() - t


PROC = []; PORT = 0; T = None; WYNIKI = {}
def srodowisko(d):
    for x in ("AppData/Local", "AppData/Roaming", "Downloads"): (d / x).mkdir(parents=True, exist_ok=True)
    return {**os.environ, **ENV, "USERPROFILE": str(d), "HOME": str(d), "LOCALAPPDATA": str(d / "AppData/Local"), "APPDATA": str(d / "AppData/Roaming"),
            "USERNAME": "test" + hashlib.md5(str(d).encode()).hexdigest()[:10]}   # nazwa kanału „luna-UŻYTKOWNIK-profil” nie zależy od katalogu danych: bez tego linki trafiłyby do otwartej Luny użytkownika
def S(t, **k): return f"http://127.0.0.1:{PORT}/s?t={serwer.up.quote(t)}" + "".join(f"&{a}={b}" for a, b in k.items())
def B(p): return f"http://127.0.0.1:{PORT}{p}"
def bez_awarii(l, co=""):
    """Żadnej paniki, wyjątku ani awarii w wyjściu i dziennikach programu."""
    t = l.bledy(); d = l.dom / ".luna_bledy.log"; t += d.read_text("utf-8", "replace") if d.exists() else ""; a = l.dom / ".luna_awaria.log"; t += a.read_text("utf-8", "replace") if a.exists() else ""
    z = [x for x in t.splitlines() if re.search(r"panicked|Traceback|Fatal|EXCEPTION|awari|Error:|already borrowed|already mutably", x) and "js:" not in x]; ok(not z, f"{l.v} {co}: błędy w dzienniku", z[:4])


class PMC(ctypes.Structure): _fields_ = [("cb", wt.DWORD), ("pf", wt.DWORD)] + [(f"x{i}", ctypes.c_size_t) for i in range(8)] + [("priv", ctypes.c_size_t)]
def zasoby(pid):
    """(pamięć własna MB, uchwyty, obiekty GDI, obiekty USER)"""
    k = ctypes.windll.kernel32; k.OpenProcess.restype = wt.HANDLE; h = wt.HANDLE(k.OpenProcess(0x410, False, pid)); c = PMC(); c.cb = ctypes.sizeof(c); ctypes.windll.psapi.GetProcessMemoryInfo(h, ctypes.byref(c), c.cb); n = wt.DWORD(); k.GetProcessHandleCount(h, ctypes.byref(n)); g = ctypes.windll.user32.GetGuiResources; r = (c.priv / 2**20, n.value, g(h, 0), g(h, 1)); k.CloseHandle(h); return r


# --- 1. awaria w losowym momencie zapisu ---
def awaria(z):
    """Program zabity w losowym momencie ciągłych zapisów: każdy plik jest całym JSON-em, ma ostatnią potwierdzoną wartość albo nowszą, a Luna wstaje z tymi danymi."""
    r = random.Random(z); d = T / f"awaria{z}"; ust = {}; nr = 0; DUZE = "zażółć " * 3000
    PL = {"zapisz": (".luna_ustawienia.json", lambda x: x.get("proba", [0])[0]), "kafelki": (".luna.json", lambda x: int(x[0]["name"])), "zakladki": (".luna_zakladki.json", lambda x: int(x[0]["title"]))}
    potw = dict.fromkeys(PL, 0); wys = dict.fromkeys(PL, 0); sejf = [0, 0]
    for runda in range(7):
        l = Luna("rs", d, ust); ust = None; dn = l("dane"); st = l("plik", ".luna_ustawienia.json")
        if runda:
            ok(int(dn["kafelki"][0]["name"]) >= potw["kafelki"] and int(dn["zakladki"][0]["title"]) >= potw["zakladki"], f"runda {runda}: dane po starcie", (potw, dn["kafelki"][:1])); ok(l("sejf")["logins"][0]["pw"] >= f"{sejf[0]:06}", f"runda {runda}: sejf po starcie", sejf); ok(st.get("features", {}).get("updates") is False, "ustawienia całe")
        for i in range(3): l.krok("nowa", S(f"Karta {runda}.{i}"), {})
        stop = time.time() + r.uniform(0.05, 1.2); czek = {}
        while time.time() < stop:   # bez czekania na odpowiedzi – kolejka zapisów trwa w chwili zabicia
            nr += 1; k = r.choice([*PL, "sejf"])
            if k == "sejf": i = l.poslij("sejf_ustaw", "logins", [{"origin": "https://a.example", "user": "ż", "pw": f"{nr:06}"}]); sejf[1] = nr
            else: i = l.poslij(k, *{"zapisz": ("proba", [nr, DUZE]), "kafelki": ([{"name": str(nr), "url": "https://a.example", "x": DUZE}],), "zakladki": ([{"title": str(nr), "url": "https://a.example/", "folder": "", "x": DUZE}],)}[k]); wys[k] = nr
            czek[i] = (k, nr); time.sleep(r.choice([0, 0, 0.002, 0.01]))
        l.zabij(); time.sleep(0.2)
        for i, (k, n) in czek.items():
            if i in l.odp and k != "sejf": potw[k] = max(potw[k], n)
            elif i in l.odp: sejf[0] = max(sejf[0], n)
        for k, (f, ile) in PL.items():
            if not (d / f).exists(): ok(not potw[k], f"runda {runda}: zniknął {f}"); continue
            try: n = ile(json.loads((d / f).read_text("utf-8")))
            except Exception as e: ok(False, f"runda {runda}: uszkodzony {f}", e); continue
            ok(potw[k] <= n <= wys[k], f"runda {runda}: {f} ma {n}, potwierdzone {potw[k]}, wysłane {wys[k]}")
    # te same dane czyta oryginał
    p = Luna("py", d); l_ = p("dane"); ok(int(l_["kafelki"][0]["name"]) >= potw["kafelki"], "Python czyta dane po awariach"); ok(p("sejf")["logins"][0]["pw"] >= f"{sejf[0]:06}", "Python czyta sejf"); p.zamknij(); ok(not list(d.glob("*.uszkodzony")), "plik uznany za uszkodzony", list(d.glob("*.uszkodzony")))
    print(f"awaria {z}: 7 zabić, {nr} zapisów, potwierdzone {potw}")


# --- 2. uszkodzone i ucięte pliki ---
PELNE = {".luna.json": [{"name": "Alfa", "url": "https://a.example"}, {"name": "Beta ż", "url": "https://b.example"}], ".luna_ostatnie.json": [{"name": "O", "url": "https://o.example"}], ".luna_historia.json": [{"name": "H", "url": "https://h.example/x", "ts": 1.7e9, "n": 3}],
         ".luna_zakladki.json": [{"title": "Z", "url": "https://z.example/", "folder": "F", "tags": ["t"]}], ".luna_zakreslenia.json": {"https://h.example/": [{"text": "x", "color": "y"}]}, ".luna_do_przeczytania.json": [{"url": "https://c.example/", "title": "C", "ts": 5, "read": False}],
         ".luna_ustawienia.json": {**UST, "workspaces": ["Główna", "Praca"], "containers": [{"id": "k1", "name": "Bank", "color": "#55cc77"}], "widgets": {"clock": {"x": 1}}, "side": ["clock"], "stats": {"2026-01-01": 3}, "days": {"2026-01-01": 5}, "toolbar_pins": ["home", "gear"], "ws_icons": {"Praca": "x"}, "keys": {}, "ntp": {}, "session": {"ws": "Główna", "cur": 0, "tabs": [{"url": "http://127.0.0.1:1/x", "title": "Sesja", "ws": "Główna", "group": "", "container": "k1", "pinned": True}]}}}
SMIECI = [None, True, 0, -1, 1e308, "", "tekst", [], {}, [[]], [None], {"a": None}, "ż" * 50, 10**30]
def zepsuj(x, r, p=0.12):
    if r.random() < p: return r.choice(SMIECI)
    if isinstance(x, dict): return {k: zepsuj(v, r, p) for k, v in x.items() if r.random() > p / 3}
    if isinstance(x, list): return [zepsuj(v, r, p) for v in x] + ([r.choice(SMIECI)] if r.random() < p else [])
    return x
def bajty(x): return json.dumps(x, ensure_ascii=False, indent=1).encode()
def uszkodzone(z):
    """Każdy plik ucięty, pusty albo pełen śmieci: wynik wczytania taki sam jak w oryginale. Poprawny JSON z danymi złego typu (typy…): Luna
    wstaje, ma przestrzeń i karty, zapisuje dane i kończy kodem 0 (bez porównania: oryginał przy części z nich w ogóle nie wstaje)."""
    r = random.Random(z); PRZ = []
    for n, f in {"puste": lambda b: b"", "uciete": lambda b: b[:r.randrange(1, len(b))], "zera": lambda b: b"\0" * len(b), "bajty": lambda b: bytes(r.randrange(256) for _ in range(200)), "zly_typ": lambda b: b"{}" if b[:1] == b"[" else b"[]", "bom": lambda b: b"\xef\xbb\xbf" + b, "ogon": lambda b: b + b"}", "zly_utf8": lambda b: b.replace("ż".encode(), b"\xff").replace(b"example", b"ex\xc3mple", 1), "nan": lambda b: b"[NaN, Infinity]", "gleboko": lambda b: b"[" * 5000 + b"]" * 5000}.items(): PRZ.append((n, {p: f(bajty(d)) for p, d in PELNE.items()}))
    for i in range(ILE_TYPOW): PRZ.append((f"typy{i}", {p: bajty(zepsuj(d, r) if not isinstance(d, dict) or i % 2 else {**{k: zepsuj(v, r) for k, v in d.items()}, "features": UST["features"], "tour_seen": True, "onboarded": True, "default_asked": True}) for p, d in PELNE.items()}))
    i0 = (z - 1) % 3; razem = 0
    for n, pl in PRZ[i0::3]:
        w = {}
        wz = not n.startswith("typy") and n != "gleboko"   # 5000 poziomów: oryginał czyta, Rust uznaje za uszkodzony i zachowuje kopię
        for v in ("py", "rs") if wz or os.environ.get("ORYGINAL") else ("rs",):
            d = T / f"usz_{n}_{v}"
            try:
                l = Luna(v, d, None, pl); s = l("stan"); dn = l("dane"); l.krok("nowa", S("Po"), {}); l.gotowe(); l.krok("ustaw", "test", 1); s2 = l("stan"); l("zapisz", "test", 2); k, _ = l.zamknij(); w[v] = {"dane": dn, "karty": s["karty"], "ws": s["ws"], "tytuł": s["tytuł"], "ust": {a: b for a, b in s["ust"].items() if a not in ("days", "stats", "keys_stats")}, "karty2": s2["karty"], "kod": k}
                ok(k == 0, f"{n} {v}: kod wyjścia", k); ok(json.loads((d / ".luna_ustawienia.json").read_text("utf-8")).get("test") == 2, f"{n} {v}: ustawienia zapisują się dalej")
                if v == "rs": bez_awarii(l, n)
                w[v]["zostawione"] = sorted(x.name for x in d.glob("*.uszkodzony"))
                ok(s["ws"] and all(c[1] for c in s["karty"]) and len(s2["karty"]) == len(s["karty"]) + 1, f"{n} {v}: przestrzeń i karty", (s["ws"], [c[:2] for c in s["karty"]]))
            except Exception as e: w[v] = {"wyjątek": str(e)[-600:]}; ok(False, f"{n} {v}: nie działa", str(e)[-600:])
        razem += 1
        for k in sorted(set(w["py"]) | set(w["rs"])) if wz else ():
            a, b = (json.dumps(w[v].get(k), ensure_ascii=False, sort_keys=True).replace("usz_" + n + "_py", "D").replace("usz_" + n + "_rs", "D") for v in ("py", "rs"))
            if k == "ust" and a != b: a, b = (str({x: y for x, y in w[v]["ust"].items() if w["py"]["ust"].get(x, "-") != w["rs"]["ust"].get(x, "-")}) for v in ("py", "rs")) if "ust" in w["py"] and "ust" in w["rs"] else (a, b)
            ok(a == b, f"{n}: {k} inne niż w oryginale", f"\n     py {a[:420]}\n     rs {b[:420]}")
    print(f"uszkodzone {z}: {razem} zestawów po {len(PELNE)} plików, w obu wersjach")


# --- 2b. pliki zablokowane przez inny program (antywirus, kopia zapasowa) ---
class Blokada:
    """Plik otwarty bez współdzielenia – nikt inny go nie przeczyta ani nie podmieni."""
    def __init__(self, p): f = ctypes.windll.kernel32.CreateFileW; f.restype = wt.HANDLE; self.h = wt.HANDLE(f(str(p), 0x80000000, 0, None, 3, 0, None)); assert self.h.value not in (None, 2**64 - 1), p
    def pusc(self): ctypes.windll.kernel32.CloseHandle(self.h)
def blokady(z):
    """Chwilowa blokada nie gubi zapisu; plik niedostępny przez cały start nie zostaje nadpisany danymi domyślnymi."""
    d = T / "blok"; l = Luna("rs", d, {}, {".luna.json": PELNE[".luna.json"], ".luna_zakladki.json": PELNE[".luna_zakladki.json"]}); l("sejf_ustaw", "logins", [{"origin": "https://a.example", "user": "u", "pw": "0", "ts": 1}])
    wsz = {"kafelki": (d / ".luna.json", lambda i: ([{"name": f"N{i}", "url": "https://n.example"}],)), "zakladki": (d / ".luna_zakladki.json", lambda i: ([{"title": f"N{i}", "url": "https://n.example/"}],)), "zapisz": (d / ".luna_ustawienia.json", lambda i: ("proba", f"N{i}"))}
    for i in range(4):
        for k, (p, arg) in wsz.items():
            b = Blokada(p); n = l.poslij(k, *arg(i)); time.sleep(0.13); b.pusc(); l.czekaj(n); time.sleep(0.05); ok(f'"N{i}"' in p.read_text("utf-8"), f"zapis {k} przy chwilowej blokadzie {i}", p.read_text("utf-8")[:80]); ok(not Path(str(p) + ".tmp").exists() and not p.with_suffix(".tmp").exists(), f"{k}: został plik tymczasowy")
    b = [Blokada(p) for p, _ in wsz.values()]; n = [l.poslij(k, *a(9)) for k, (_, a) in wsz.items()]; [l.czekaj(x) for x in n]; [x.pusc() for x in b]; ok(all('"N3"' in p.read_text("utf-8") for p, _ in wsz.values()), "długa blokada: stare dane całe")
    l.krok("nowa", S("Baza"), {}); l.gotowe()   # sejf zablokowany: komunikat mówi, że nie zapisano
    for f, pole in (({"k": "card", "number": "4242424242424242", "month": "12", "year": "30", "name": "Ala"}, "cards"), (None, "logins")):
        if f: l.krok("formularz", f)
        else: l.adres(B("/pola?f=login")); time.sleep(0.4); l.pole("input"); l("pisz", "ala\tZaq12\n"); time.sleep(0.8)
        ok(az(lambda: "?" in l.pasek(), 4), f"{pole}: pytanie", l.pasek()); b = Blokada(d / ".luna_hasla.bin"); l.krok("guzik", "Zapisz"); b.pusc(); t = l.pasek(); ok("Nie udało się zapisać" in t, f"{pole}: komunikat przy zablokowanym sejfie", t)
    l("sejf_ustaw", "test", 1); ok(len(l("sejf_plik")["cards"]) == 1 and len(l("sejf_plik")["logins"]) == 2, "po odblokowaniu sejf zapisuje się w całości"); l.zamknij(); bez_awarii(l, "blokady")
    d = T / "blok2"; d.mkdir(); PL = [".luna.json", ".luna_zakladki.json", ".luna_historia.json", ".luna_ostatnie.json", ".luna_zakreslenia.json", ".luna_do_przeczytania.json"]
    for p in PL: (d / p).write_bytes(bajty(PELNE[p]))
    b = [Blokada(d / p) for p in PL]; l = Luna("rs", d, {}); l.krok("nowa", S("Inna"), {}); l.gotowe(); l("dane"); [x.pusc() for x in b]; l("kafelki", [{"name": "Nowy", "url": "https://n.example"}]); l("zakladki", [{"title": "Nowa", "url": "https://n.example/"}]); l.krok("skrot", "Ctrl+Shift+L"); time.sleep(0.8); l.zamknij(); bez_awarii(l, "blokada przy starcie")
    for p in PL: ok(any(x.exists() and json.loads(x.read_text("utf-8")) == PELNE[p] for x in (d / p, Path(str(d / p) + ".uszkodzony"))), f"{p}: dane niedostępne przy starcie przepadły", [x.name for x in d.glob(p + "*")])
    d = T / "blok3"; d.mkdir(); (d / ".luna.json").write_bytes(bajty(PELNE[".luna.json"])); (d / ".luna.json.tmp").mkdir(); l = Luna("rs", d, {}); l("kafelki", [{"name": "Nowy", "url": "https://n.example"}]); ok(json.loads((d / ".luna.json").read_text("utf-8")) == PELNE[".luna.json"], "gdy plik tymczasowy nie powstał (np. pełny dysk), poprzednie dane zostają nietknięte"); l.zamknij()
    print("blokady: gotowe")


# --- 3. bardzo dużo kart ---
def sto_kart(z):
    """150 kart w 3 przestrzeniach i grupach, przełączanie, usypianie, ponowne uruchomienie z całą sesją."""
    r = random.Random(z)
    for v in WERSJE:
        d = T / f"sto_{v}"; l = Luna(v, d, {"workspaces": ["Główna", "Praca", "Hobby"]}); t = time.time()
        for i in range(150): l.krok("nowa", S(f"K{i}", i="cc4444"), {"activate": False, "ws": r.choice(["Główna", "Praca", "Hobby"]), "group": r.choice(["", "", "G1", "G2"])})
        t1 = time.time() - t; s = l("stan"); ok(len(s["karty"]) == 151, f"{v}: kart {len(s['karty'])}"); t = time.time()
        for i in r.sample(range(151), 40): l.krok("karta", i)
        t2 = time.time() - t; ok(l.gotowe(40), f"{v}: wczytały się"); mapa = {c[8] for c in l("stan")["karty"]}
        for i in r.sample(range(151), 25): l.krok("uspij", i)
        for i in (3, 50, 90): l.krok("przypnij", i, True)
        przed = l("stan"); zw = lambda s: sorted((c[8], c[1], c[2], c[4]) for c in s["karty"] if c[8]); k, tz = l.zamknij(); ok(k == 0 and tz < 15, f"{v}: zamykanie {k} {tz:.1f} s")
        l2 = Luna(v, d); po = az(lambda: len(l2("stan")["karty"]) >= 150 and l2("stan"), 15) or l2("stan"); ok(zw(przed) == zw(po), f"{v}: sesja po starcie", (len(przed["karty"]), len(po["karty"]), [x for x in zw(przed) if x not in zw(po)][:4], [x for x in zw(po) if x not in zw(przed)][:4])); ok({c[8] for c in po["karty"]} == mapa, f"{v}: adresy")
        t = time.time()
        for i in range(170, -1, -1): l2.krok("zamknij", i % max(1, l2("licz")["karty"]))
        t3 = time.time() - t; s = l2("stan")["karty"]; ok(len(s) <= 3 and not any(c[8] for c in s), f"{v}: zamknięte wszystkie (w każdej przestrzeni zostaje pusta karta)", s); k, tz2 = l2.zamknij(); ok(k == 0, f"{v}: kod {k}"); bez_awarii(l2, "sto kart"); print(f"sto_kart {v}: 150 kart w {t1:.1f} s, 40 przełączeń {t2:.1f} s, zamykanie okna {tz:.1f} s, zamknięcie 150 kart {t3:.1f} s")


# --- 4. pamięć i liczba obiektów przy powtarzaniu ---
def pamiec(z):
    """Te same działania w kółko: liczba widżetów, obiektów Qt, uchwytów i pamięć na końcu nie rosną."""
    for v in WERSJE:
        l = Luna(v, T / f"pam_{v}", {"workspaces": ["Główna", "Praca"]}); w = []; odp = lambda *x: {"odp": [list(i) for i in x]}
        for i in range(OB := int(os.environ.get("OBIEGI", "26"))):
            l.krok("nowa", S(f"P{i}", i="44cc44"), {"container": "" }); l.krok("nowa", S(f"Q{i}"), {}); l.gotowe(); l.krok("skrot", "Ctrl+\\"); l.krok("skrot", "Ctrl+F"); l.krok("guzik", "Menu Luny"); l.krok("menu_karty", 1); l.krok("skrot", "Ctrl+K"); l.krok("skrot", "Ctrl+Shift+A"); l.krok("skrot", "Ctrl+Shift+A")
            l.krok("przestrzen", "Praca"); l.krok("przestrzen", "Główna"); l.krok("ustawienia", "features"); l.krok("skrot", "Ctrl+H"); l.krok("funkcja", "vertical_tabs", i % 2 == 0); l.krok("skrot", "Ctrl+Shift+N"); time.sleep(0.05); l.krok("przelacz_okno", 1); l.krok("zamknij_okno")
            az(lambda: l("licz")["okna"] == 1, 5); n = l("licz")["karty"]
            for j in range(n, -1, -1): l.krok("zamknij", j % l("licz")["karty"])
            ok(l("licz")["karty"] <= 2, f"{v}: karty zamknięte")
            l.krok("menu_strony", {"edit": True}); time.sleep(0.25)
            if i % 5 == 0 or i == OB - 1: time.sleep(1.2); q = l("licz"); w.append((i, q["widzety"], q["obiekty"], *zasoby(l.p.pid)))
        for x in w: print(f"   {v} obieg {x[0]:2}: widżety {x[1]}, obiekty {x[2]}, pamięć {x[3]:.0f} MB, uchwyty {x[4]}, GDI {x[5]}, USER {x[6]}")
        a, b = w[2], w[-1]; ok(b[1] <= a[1] + 3, f"{v}: przybywa widżetów {a[1]} → {b[1]}"); ok(b[2] <= a[2] + 40, f"{v}: przybywa obiektów {a[2]} → {b[2]}"); ok(b[3] < a[3] * 1.25 + 10, f"{v}: rośnie pamięć {a[3]:.0f} → {b[3]:.0f} MB"); ok(b[4] < a[4] + 60, f"{v}: przybywa uchwytów {a[4]} → {b[4]}")
        k, _ = l.zamknij(); ok(k == 0, f"{v}: kod {k}"); bez_awarii(l, "pamięć")


# --- 5. dwa profile naraz, prawdziwy luna.exe ---
def profile(z):
    """Dwa profile jednocześnie i drugie uruchomienie tego samego: dane się nie mieszają, linki trafiają do właściwego procesu."""
    d = T / "profile"; e = srodowisko(d); EXE = str(CEL / "luna.exe"); (d / ".luna_ustawienia.json").write_text(json.dumps(UST), encoding="utf-8"); (d / ".luna_nic").write_text("")
    run = lambda *a: PROC.append(subprocess.Popen([EXE, *a], env=e, stdout=subprocess.DEVNULL, stderr=open(T / "profile.err", "ab"))) or PROC[-1]
    ses = lambda f: [t["title"] or t["url"] for t in ((json.loads(f.read_text("utf-8")).get("session") or {}).get("tabs") or [])] if f.exists() else []
    G = d / ".luna_ustawienia.json"; P = lambda: next(iter(sorted((d / ".luna_profile_uzytkownikow").glob("*/.luna_ustawienia.json"))), d / "brak")
    a = run(S("Glowny-1")); b = run("--luna-profile=Praca", S("Praca-1")); ok(az(lambda: any("Glowny-1" in x for x in ses(G)) and any("Praca-1" in x for x in ses(P())), 40), "oba profile mają swoje karty", (ses(G), ses(P())))
    c = [run(S(f"Glowny-{i}")) for i in (2, 3)] + [run("--luna-profile=Praca", S(f"Praca-{i}")) for i in (2, 3)]; ok(all(p.wait(40) == 0 for p in c), "kolejne uruchomienia przekazały linki", [p.returncode for p in c])
    ok(az(lambda: sum("Glowny" in x for x in ses(G)) == 3 and sum("Praca" in x for x in ses(P())) == 3, 40), "wszystkie linki doszły", (ses(G), ses(P()))); ok(not any("Praca" in x for x in ses(G)) and not any("Glowny" in x for x in ses(P())), "profile się nie mieszają", (ses(G), ses(P()))); ok(a.poll() is None and b.poll() is None, "oba działają")
    a.kill(); a.wait(); ok(b.poll() is None, "zabicie jednego profilu nie rusza drugiego"); t = time.time(); a = run("--luna-smoke-test"); k = a.wait(60); ok(k == 0, "start po zabiciu", k); ok(sum("Glowny" in x for x in ses(G)) == 3, "karty po awarii wróciły", ses(G)); b.kill(); b.wait(); print("profile: 2 profile, 4 przekazane linki, 1 awaria")


# --- 6. zamykanie w trakcie wczytywania ---
def szybkie(z):
    """Okno zamykane w losowym momencie: strony, pobieranie, podziały i okna prywatne w trakcie wczytywania. Zawsze kod 0 i szybki koniec."""
    r = random.Random(z)
    for v in WERSJE:
        n = 0; naj = 0
        for i in range(9 if v == "rs" else 4):
            l = Luna(v, T / f"szyb{z}_{v}", {} if not i else None)
            for j in range(r.randrange(1, 7)): l.poslij("krok", ["nowa", B(f"/wolna?t=W{j}"), {"activate": r.random() < .7}])
            for k in r.sample([["skrot", "Ctrl+\\"], ["skrot", "Ctrl+Shift+N"], ["skrot", "Ctrl+Shift+A"], ["funkcja", "vertical_tabs", True], ["adres", B("/plik?nazwa=w.bin&n=4000000&wolno=0.1")], ["skrot", "Ctrl+K"], ["guzik", "Widgety"], ["zamknij", 1], ["uspij", 1], ["skrot", "F5"]], r.randrange(0, 6)): l.poslij("krok", k)
            time.sleep(r.choice([0, 0.02, 0.1, 0.3, 0.8, 1.5])); k, t = l.zamknij(); n += 1; naj = max(naj, t); ok(k == 0, f"{v} próba {i}: kod wyjścia {k if isinstance(k, str) else hex(k & 0xffffffff)}", l.bledy()[-500:]); ok(t < 12, f"{v} próba {i}: zamykanie {t:.1f} s"); bez_awarii(l, f"próba {i}")
        print(f"szybkie {z} {v}: {n} zamknięć, najdłuższe {naj:.1f} s")


# --- 7. zawieszona strona i padający proces strony ---
def strona(z):
    """Strona z nieskończoną pętlą nie blokuje okna; po zabiciu procesu strony Luna działa, a odświeżenie przywraca stronę."""
    wyn = WYNIKI
    for v in WERSJE:
        l = Luna(v, T / f"strona_{v}", {}); w = {}; l.krok("nowa", f"http://a.localhost:{PORT}/s?t=Zdrowa", {}); l.gotowe(); l.krok("nowa", f"http://b.localhost:{PORT}/s?t=Zawieszona", {}); l.gotowe(); time.sleep(0.3)
        l.krok("js", "setTimeout(()=>{for(;;){}},0)"); time.sleep(0.3); naj = 0
        for k in (["karta", 1], ["karta", 2], ["guzik", "Menu Luny"], ["menu_karty", 2], ["skrot", "Ctrl+K"], ["karta", 1], ["skrot", "Ctrl+\\"], ["skrot", "Ctrl+\\"], ["karta", 0]): t = time.time(); l.krok(*k); naj = max(naj, time.time() - t)
        ok(naj < 4, f"{v}: okno czeka na zawieszoną stronę {naj:.1f} s"); l.krok("karta", 1); ok(l.js("1+1") == 2, f"{v}: zdrowa strona działa"); n = len(l("stan")["karty"]); t = time.time(); l.krok("zamknij", n - 1); ok(time.time() - t < 3, f"{v}: zamknięcie zawieszonej karty {time.time() - t:.1f} s"); w["po zamknięciu"] = [c[0] for c in l("stan")["karty"]]
        for proba in range(3):
            l.krok("nowa", f"http://c{proba}.localhost:{PORT}/s?t=Pada{proba}", {}); l.gotowe(); przed = set(l("procesy")); l.krok("karta", 1); inne = set(l("procesy")); l.krok("karta", len(l("stan")["karty"]) - 1); pid = l.krok("czekaj", 1) and None; moj = [p for p in przed if p in inne]
            pids = l("procesy"); ok(len(pids) >= 1, f"{v}: procesy {pids}")
            for p in pids: h = ctypes.windll.kernel32.OpenProcess(1, False, p); ctypes.windll.kernel32.TerminateProcess(wt.HANDLE(h), 5); ctypes.windll.kernel32.CloseHandle(wt.HANDLE(h))   # procesy stron tylko tej Luny
            time.sleep(1); s = l("stan"); w[f"padła {proba}"] = [[c[0] for c in s["karty"]], l("pasek")["text"], l("pasek")["visible"], [e[6] for e in s["elementy"] if isinstance(e[6], str) and ("przesta" in e[6] or "ponownie" in e[6])]]
            l.krok("skrot", "F5"); l.gotowe(); w[f"wróciła {proba}"] = az(lambda: l.js("document.title", 4) if l("procesy") else None, 8); ok(w[f"wróciła {proba}"] == f"Pada{proba}", f"{v}: strona po odświeżeniu", w[f"wróciła {proba}"])
        k, t = l.zamknij(); ok(k == 0 and t < 12, f"{v}: koniec {k} {t:.1f}"); bez_awarii(l, "strona"); wyn[v] = w; print(f"strona {v}: najdłuższe działanie przy zawieszonej stronie {naj:.2f} s")
    if len(wyn) == 2: ok(wyn["py"] == wyn["rs"], "inaczej niż w oryginale", f"\n     py {wyn['py']}\n     rs {wyn['rs']}")


# --- 8. pobieranie ---
def pobieranie(z):
    """Nazwy, dwa pliki naraz, przerwane i ucięte pobieranie, zamknięcie w trakcie. Pliki trafiają tylko do folderu Pobrane."""
    wyn = WYNIKI; q = serwer.up.quote
    for v in WERSJE:
        d = T / f"pob_{v}"; l = Luna(v, d, {}); P = d / "Downloads"; w = {}; l.krok("nowa", S("Baza"), {}); l.gotowe()
        sci = lambda nazwa, n=1000, **k: l.krok("js", f"document.body.appendChild(document.createElement('iframe')).src='/plik?nazwa={q(nazwa, safe='')}&n={n}" + "".join(f"&{a}={b}" for a, b in k.items()) + "'")
        for i, n in enumerate(["raport ż.pdf", "raport ż.pdf", "../../ucieczka.txt", "a/b\\c.txt", "CON.txt", ".luna_ustawienia.json", "kropki...txt", "x" * 180 + ".zip", "dziw<>:\"|?*ny.txt", "arch.tar.gz", "arch.tar.gz"]): sci(n, 1000 + i); time.sleep(0.25)
        ok(az(lambda: len(l("pobrane")) == 11 and all(x[1] in (2, 3, 4) for x in l("pobrane")), 20), f"{v}: 11 pobrań skończonych", l("pobrane")); w["lista"] = l("pobrane"); w["pliki"] = sorted((f.name, f.stat().st_size) for f in P.rglob("*") if f.is_file())
        ok(not list(T.glob("ucieczka*")) and not (d / "ucieczka.txt").exists() and json.loads((d / ".luna_ustawienia.json").read_text("utf-8")), f"{v}: plik poza folderem Pobrane")
        sci("rowno.bin", 3_000_000, wolno=0.004); sci("rowno.bin", 3_000_000, z="B", wolno=0.004); ok(az(lambda: sum(x[1] == 2 and x[0].startswith("rowno") for x in l("pobrane")[:2]) == 2, 25), f"{v}: dwa naraz", l("pobrane")[:3]); t = sorted(P.glob("rowno*")); ok(len(t) == 2 and {f.read_bytes()[:1] for f in t} == {b"A", b"B"} and all(len(set(f.read_bytes())) == 1 and f.stat().st_size == 3_000_000 for f in t), f"{v}: treści dwóch plików", t)
        sci("ucięty.bin", 50_000, brak=5000); az(lambda: l("pobrane")[0][1] in (3, 4), 10); w["ucięty"] = l("pobrane")[0]
        sci("wolny.bin", 5_000_000, wolno=0.05); az(lambda: l("pobrane")[0][2] > 0, 10); w["pasek"] = re.sub(r"\d+", "N", l.pasek()); l.krok("skrot", "Ctrl+Shift+Y", {"odp": [["guzik", "Anuluj"], ["zamknij"]]}); k = l("pobrane")[0]
        k, t = l.zamknij(); ok(k == 0 and t < 12, f"{v}: zamknięcie w trakcie pobierania {k} {t:.1f}"); bez_awarii(l, "pobieranie"); wyn[v] = w; print(f"pobieranie {v}: {len(w['lista'])} plików, ucięty {w['ucięty']}")
    if len(wyn) == 2:
        for k in wyn["py"]: ok(wyn["py"][k] == wyn["rs"][k], f"{k} inaczej niż w oryginale", f"\n     py {wyn['py'][k]}\n     rs {wyn['rs'][k]}")


# --- 9. formularze: pisanie klawiaturą na stronie, zapis i wypełnienie od początku do końca ---
def formularze(z):
    """Hasło, karta i adres: wpisane klawiszami na stronie, zapisane przyciskiem na pasku, wypełnione po ponownym uruchomieniu i wysłane na serwer."""
    wyn = WYNIKI; KARTA = "4242424242424242"; HASLO = "Zaq1!xsw2"
    for v in WERSJE:
        d = T / f"form_{v}"; l = Luna(v, d, {"look_film": True, "toolbar_pins": ["home", "key", "gear"]}); w = {}; Strony.dane.clear(); l.krok("nowa", S("Baza"), {}); l.gotowe()
        def wpisz(f, *pola):
            l.adres(B(f"/pola?f={f}&t={f}")); time.sleep(0.4); l.pole("input"); l("pisz", "\t".join(pola)); time.sleep(0.5); r = l.js("[...document.querySelectorAll('input')].map(x=>x.value)"); l("pisz", "\n"); l.gotowe(); time.sleep(0.6); return r
        def zapis(n):
            t = az(l.pasek, 6); w["pytanie " + n] = [t, l("pasek")["buttons"]]; l.krok("guzik", "Zapisz"); time.sleep(0.4)
        r = wpisz("login", "ala", HASLO); w["wpisane login"] = r; ok(r == ["ala", HASLO], f"{v}: pisanie klawiaturą", r); zapis("hasło"); ok(len(l("sejf")["logins"]) == 1 and l("sejf")["logins"][0].get("pw", HASLO) == HASLO, f"{v}: hasło w sejfie")
        r = wpisz("karta", "Ala Testowa", KARTA, "1230", "123"); w["wpisane karta"] = r; zapis("karta"); s = l("sejf").get("cards") or []; ok(len(s) == 1 and s[0].get("number") == KARTA, f"{v}: karta w sejfie", len(s)); ok("123" not in [str(x) for x in (s[0].values() if s else [])], f"{v}: kod CVC nie trafia do sejfu")
        r = wpisz("adres", "Ala Testowa", "Polna 1", "30-001", "Krakow", "600100200", "ala@example.com"); w["wpisane adres"] = r; zapis("adres"); w["adresy"] = [{k: x for k, x in a.items() if k not in ("id", "ts", "used")} for a in l("sejf").get("addresses") or []]; ok(len(w["adresy"]) == 1, f"{v}: adres w sejfie", w["adresy"]); w["wysłane"] = list(Strony.dane)
        k, _ = l.zamknij(); ok(k == 0, f"{v}: kod {k}"); l = Luna(v, d); Strony.dane.clear(); l.krok("nowa", S("Baza"), {}); l.gotowe(); wart = lambda: l.js("[...document.querySelectorAll('input')].map(x=>x.value)")   # od nowa: dane z dysku
        l.adres(B("/pola?f=login&t=login")); r = az(lambda: wart()[1] and wart(), 6) or wart()
        if r != ["ala", HASLO]: w["pasek hasła"] = l("pasek"); l.krok("guzik", "Wypełnij"); r = az(lambda: wart()[1] and wart(), 4) or wart()
        w["wypełnione hasło"] = r; ok(r == ["ala", HASLO], f"{v}: hasło wypełnione", r)
        for f, co in (("karta", "Wypełnij kartę"), ("adres", "Wypełnij adres")):
            l.pasek() and l.krok("guzik", "Nie"); l.adres(B(f"/pola?f={f}&t={f}")); time.sleep(0.6); l.pole("input"); time.sleep(0.4); w[f"menu {f}"] = l.krok("guzik", "Hasła", {"odp": [["wybierz", co]]}) if f == "karta" else [az(l.pasek, 5), l("pasek")["buttons"], l.krok("guzik", "Wypełnij")]; time.sleep(0.5); r = az(lambda: wart()[1] and wart(), 4) or wart(); w["wypełnione " + f] = r; ok(r[1], f"{v}: {f} wypełnione", (r, str(w[f"menu {f}"])[:600])); l.js("document.querySelector('button').click()"); l.gotowe(); time.sleep(0.4)
        w["wysłane po wypełnieniu"] = list(Strony.dane); l.zamknij(); bez_awarii(l, "formularze"); wyn[v] = w; print(f"formularze {v}: {w['wypełnione karta']} {w['wypełnione adres']}")
        jawne = [str(f.relative_to(d)) for f in d.rglob("*") if f.is_file() and any(x.encode() in f.read_bytes() for x in (KARTA, HASLO))]; ok(not jawne, f"{v}: hasło albo numer karty jawnie w pliku", jawne)
    if len(wyn) == 2:
        for k in wyn["py"]: ok(wyn["py"].get(k) == wyn["rs"].get(k), f"{k} inaczej niż w oryginale", f"\n     py {str(wyn['py'].get(k))[:500]}\n     rs {str(wyn['rs'].get(k))[:500]}")


def ramki(z):
    """Ramka z obcej witryny ma własny proces: jej skrypt nie zatrzymuje strony, a pisanie, hasła, karty i linki w ramce działają jak dotąd."""
    A = lambda f: f"http://a.localhost:{PORT}/ramka?f={f}"; KARTA = "4242424242424242"
    d = T / "ramki"; l = Luna("rs", d, {"look_film": True, "toolbar_pins": ["home", "key", "gear"]}); w = {}; Strony.dane.clear(); l.krok("nowa", S("Baza"), {}); l.gotowe(); W = lambda: l.js("window.W")
    def otworz(f): l.adres(A(f)); az(lambda: W() is not None, 8); time.sleep(0.4)
    def wejdz():   # osobny proces ramki przejmuje klawiaturę chwilę po kliknięciu
        for _ in range(4):
            l("klik", 100, 30)
            if az(lambda: (l.js("window.F") or {}).get("pole") and l.js("window.F")["ma"], 1.5): time.sleep(0.15); return
        ok(False, "kliknięcie nie wchodzi w pole ramki")
    otworz("login"); wejdz(); l("pisz", "ala\tZaq1!xsw2"); r = az(lambda: (W() or ["", ""])[1] and W(), 4) or W(); w["pisanie"] = r; ok(r == ["ala", "Zaq1!xsw2"], "pisanie w ramce", r)
    l("pisz", "\n"); time.sleep(1.2); w["pytanie"] = l.pasek(); w["wysłane"] = list(Strony.dane); l.pasek() and l.krok("guzik", "Zapisz"); time.sleep(0.4); w["sejf"] = [x.get("site") or x.get("host") or x.get("url") for x in l("sejf")["logins"]]
    otworz("karta"); wejdz(); l("pisz", "\t".join(["Ala Testowa", KARTA, "1230", "123"])); time.sleep(0.5); w["karta"] = W(); l("pisz", "\n"); time.sleep(1.2); w["pytanie o kartę"] = l.pasek(); l.pasek() and l.krok("guzik", "Zapisz"); time.sleep(0.4); w["karty"] = len(l("sejf").get("cards") or [])
    otworz("login"); time.sleep(1); w["po powrocie"] = [W(), l.pasek()]; l.pasek() and l.krok("guzik", "Wypełnij"); time.sleep(0.8); w["wypełnione"] = W()
    otworz("karta"); wejdz(); time.sleep(0.3); w["menu karta"] = str(l.krok("guzik", "Hasła", {"odp": [["wybierz", "Wypełnij kartę"]]}))[:300]; time.sleep(0.9); w["wypełniona karta"] = az(lambda: (W() or ["", ""])[1] and W(), 4) or W(); ok(w["wypełniona karta"] == ["Ala Testowa", KARTA, "12/30", ""], "karta w ramce", w["wypełniona karta"])
    n = len(l("stan")["karty"]); l("klik", 60, 315); az(lambda: len(l("stan")["karty"]) > n, 5); l.gotowe(); w["link z ramki"] = [x[0] for x in l("stan")["karty"]][n:]; ok(w["link z ramki"] == ["Z ramki"], "link z ramki w nowej karcie", w["link z ramki"])
    otworz("login"); l.js("window.M=0;document.querySelector('iframe').contentWindow.postMessage('licz','*');1"); time.sleep(1.9); m = l.js("window.M"); w["przerwa"] = m > 600; ok(m < 600 or os.environ.get("BEZ_IZOLACJI"), "ramka zatrzymuje stronę", m)
    # token DuckDuckGo: strona nie widzi klucza sesji Luny, a Luna i tak go zapisuje
    l.krok("nowa", S("Kaczka"), {}); l.gotowe()
    l("html", "<!doctype html><title>Kaczka</title><script>window.Z=[];for(const k of ['log','info','warn','debug','error']){const o=console[k];console[k]=function(){Z.push([...arguments].join(' '));return o.apply(this,arguments)}}</script><body>x", "https://duckduckgo.com/"); time.sleep(0.8)
    w["kaczka"] = l.js("location.hostname"); l.js("fetch('https://quack.duckduckgo.com/api/email/addresses',{method:'POST',headers:{Authorization:'Bearer probny-token-1'}}).catch(()=>0);1"); az(lambda: l("sejf").get("ddg"), 4)
    w["token"] = l("sejf").get("ddg"); ok(w["kaczka"] != "duckduckgo.com" or w["token"] == "probny-token-1", "token DuckDuckGo w sejfie", w["token"]); w["konsola strony"] = l.js("window.Z"); ok(not any("luna" in x or "ddg" in x for x in w["konsola strony"] or []), "klucz sesji w konsoli strony", w["konsola strony"])
    l.zamknij(); bez_awarii(l, "ramki"); WYNIKI["ramki"] = w; print(json.dumps(w, ensure_ascii=False, indent=1))


# --- 10. połączone urządzenia: pełne okno Rust i pełne okno Pythona ---
def lacze(z):
    """Parowanie, karty, schowek, pliki, synchronizacja danych i haseł w obie strony, zerwanie i powrót."""
    for va, vb in (("rs", "py"), ("py", "rs"))[(z - 1) % 2:][:1]:
        n = f"{va}–{vb}"; dn = lambda x: {".luna.json": [{"name": "K" + x, "url": f"https://k-{x}.example"}], ".luna_zakladki.json": [{"title": "Z" + x, "url": f"https://z-{x}.example/", "folder": "", "added": 100}]}; pr = {"feat": dict.fromkeys(("sync", "passwords", "clip", "files", "files_auto", "open", "tabs"), True)}
        a = Luna(va, T / f"la{z}", {"link": {"on": True, **pr}}, dn("a"), name="A"); b = Luna(vb, T / f"lb{z}", {"link": {"on": True, **pr}}, dn("b"), name="B"); H = lambda x: [{"origin": f"https://{x}.example", "user": "ż" + x, "pw": "tajne-" + x, "ts": int(time.time())}]
        a("sejf_ustaw", "logins", H("a")); b("sejf_ustaw", "logins", H("b")); a("sejf_ustaw", "cards", [{"number": "4111111111111111", "name": "A"}]); ia, ib = a("polacz"), b("polacz"); ok(ia["ok"] and ib["ok"], f"{n}: start", (ia, ib)); wid = lambda x, i, nn: x("widac", i["id"], nn, "desktop", i["fp"], "127.0.0.1", i["port"])
        kod = a("kod"); zly = f"{(int(kod) + 1) % 10**6:06}"; r = b("paruj", "127.0.0.1", ia["port"], ia["fp"], zly); ok(str(r).startswith("BŁĄD"), f"{n}: zły kod odrzucony", r); r = b("paruj", "127.0.0.1", ia["port"], ia["fp"], kod); ok(r == ia["id"], f"{n}: parowanie", r); az(lambda: a("sparowane") and b("sparowane"), 5); wid(a, ib, "B"); wid(b, ia, "A")
        for x in (a, b):
            for f in pr["feat"]: x("zgoda", f, True)
        for i, x, y in ((1, a, b), (2, b, a)): x("wyslij_adres", (ib if x is a else ia)["id"], S(f"Wyslana{i}"), "T"); ok(az(lambda: any(c[0] == f"Wyslana{i}" for c in y("stan")["karty"]), 12), f"{n}: karta {i} doszła", [c[0] for c in y("stan")["karty"]])
        time.sleep(4); a("synchronizuj"); b("synchronizuj"); razem = lambda x: ({k["name"] for k in x("dane")["kafelki"]} >= {"Ka", "Kb"} and {k["title"] for k in x("dane")["zakladki"]} >= {"Za", "Zb"} and len(x("sejf")["logins"]) == 2); ok(az(lambda: razem(a) and razem(b), 20), f"{n}: suma danych po obu stronach", (a("dane")["kafelki"], b("dane")["kafelki"], len(a("sejf")["logins"]), len(b("sejf")["logins"]))); ok(not b("sejf").get("cards"), f"{n}: karty płatnicze nie są wysyłane"); ok(sorted(x["pw"] for x in a("sejf")["logins"]) == sorted(x["pw"] for x in b("sejf")["logins"]) == ["tajne-a", "tajne-b"], f"{n}: hasła")
        a.krok("nowa", S("Nowa z A"), {}); a.gotowe(); time.sleep(3.5); b("zakladki", [{"title": "Tylko B ż", "url": "https://nowa.example/", "folder": "", "added": 200}]); ok(az(lambda: [k["title"] for k in a("dane")["zakladki"]] == ["Tylko B ż"], 25), f"{n}: nowsza lista zakładek wygrywa", a("dane")["zakladki"]); ok(az(lambda: "Nowa z A" in json.dumps(b("dane")["polaczone"], ensure_ascii=False), 20), f"{n}: karty z drugiego urządzenia", b("dane")["polaczone"])
        p = T / f"plik ż {z}.bin"; p.write_bytes(os.urandom(5_000_000)); a("wyslij_pliki", ib["id"], [p.as_posix()]); od = Path(json.loads((b.t / "opcje.json").read_text("utf-8"))["files"]) / p.name; ok(az(lambda: od.exists() and od.stat().st_size == 5_000_000 and hashlib.sha256(od.read_bytes()).digest() == hashlib.sha256(p.read_bytes()).digest(), 20), f"{n}: plik doszedł cały")
        a("schowek", "Zażółć " + n); ok(az(lambda: b("schowek") == "Zażółć " + n, 8), f"{n}: schowek", b("schowek"))
        time.sleep(1.2)   # obie strony zmieniają tę samą listę bez połączenia, potem jedno spotkanie: ta sama sekunda, a listy i tak mają się zgodzić
        for i in range(3):
            a("zakladki", [{"title": f"A{i}", "url": "https://a.example/", "folder": "", "added": 1}]); b("zakladki", [{"title": f"B{i}", "url": "https://b.example/", "folder": "", "added": 1}]); a("synchronizuj"); L = lambda x: [k["title"] for k in x("dane")["zakladki"]]; ok(az(lambda: L(a) == L(b) and L(a)[0][1:] == str(i), 6), f"{n}: zmiany po obu stronach naraz, próba {i}", (L(a), L(b)))
        if vb == "py" and not os.environ.get("ORYGINAL"): print(f"lacze {n}: gotowe (awaria odbiorcy tylko w Rust: luna.py nie zapisuje czasu zmian po wymianie, którą zaczął ktoś inny)"); return   # ORYGINAL=1 – pokaż to
        b.zabij(); a("zakladki", [{"title": "Po zerwaniu", "url": "https://z.example/", "folder": "", "added": 300}]); t = time.time(); a("stan"); ok(time.time() - t < 2, f"{n}: okno działa po zerwaniu"); b = Luna(vb, T / f"lb{z}", None, name="B"); ib = b("polacz"); ok(b("sparowane") == [ia["id"]], f"{n}: para po awarii", b("sparowane")); wid(a, ib, "B"); wid(b, ia, "A"); time.sleep(1); a("synchronizuj"); ok(az(lambda: [k["title"] for k in b("dane")["zakladki"]] == ["Po zerwaniu"], 25), f"{n}: synchronizacja po powrocie", (a("dane")["zakladki"], b("dane")["zakladki"]))
        for x in (a, b): k, t = x.zamknij(); ok(k == 0 and t < 12, f"{n}: koniec {x.v} {k} {t:.1f}"); bez_awarii(x, "łącze")
        print(f"lacze {n}: gotowe")


# --- 11. błędy znalezione w tests/test_zlozone.py i poprawione w obu wersjach ---
def regresje(z):
    """Strona zalewająca okienkami, ukryte pola adresu, usunięty kontener, pęk kluczy przy synchronizacji w tle, panel kart, usunięcie przestrzeni."""
    wyn = WYNIKI; KID = "praca-ab12cd"
    for v in WERSJE:
        d = T / f"regresje_{v}"; w = {}; l = Luna(v, d, {"containers": [{"id": KID, "name": "Praca", "color": "#5b9bff"}], "workspaces": ["Ogólna", "Praca"]}); l.krok("nowa", S("Baza"), {}); l.gotowe()
        # okienka strony: zwykłe działają, zalew kończy blokada, odświeżenie ją zdejmuje
        def okienka(krok, odp):   # następny krok kasuje niewykorzystane odpowiedzi – najpierw spokój
            r = l.krok(*krok, {"odp": odp}); t = time.time()
            while time.time() - t < 25 and (l("laduje") or time.time() - t < 1.5): time.sleep(0.05)
            return [x for x in l.krok("czekaj", 1) + r if x[0] == "okno"]
        n = okienka(["nowa", B("/okienka?co=jeden"), {}], [["guzik", "OK"]] * 3); w["zwykłe"] = l.js("[window.C,window.P]"); ok(w["zwykłe"] == [True, "abc"] and len(n) == 3, f"{v}: zwykłe okienka strony", (w["zwykłe"], len(n)))
        for co in ("alert", "confirm", "prompt"):
            n = okienka(["nowa", B(f"/okienka?co={co}"), {}], [["guzik", "OK"]] * 5 + [["guzik", "Zablokuj"]] + [["guzik", "OK"]] * 400); w[co] = [len(n), l.js("window.N")]; ok(w[co][1] == 400 and 0 < len(n) < 12, f"{v}: {co} w pętli", w[co])
            m = okienka(["skrot", "F5"], [["guzik", "OK"]] * 5 + [["guzik", "Zablokuj"]]); ok(m, f"{v}: po odświeżeniu okienka znów się pokazują"); ok(l.js("window.N") == 400, f"{v}: {co} po odświeżeniu"); l.krok("zamknij", len(l("stan")["karty"]) - 1)
        # ukryte pola nie dostają danych, których użytkownik nie widzi
        l("sejf_ustaw", "addresses", [{"first": "Anna", "last": "Nowak", "street": "Polna 1", "postal": "00-001", "city": "Warszawa", "country": "Polska", "tel": "600100200", "email": "tajny@example.org", "ts": 5}])
        l.krok("nowa", B("/pola?f=pulapka&t=pulapka"), {}); l.gotowe(); w["pytanie"] = az(l.pasek, 6); przed = l.js("[...document.querySelectorAll('input')].map(x=>x.value).join('')"); l.krok("guzik", "Wypełnij"); time.sleep(0.6)
        w["pola"] = l.js("Object.fromEntries([...document.querySelectorAll('input')].map(x=>[x.id,x.value]).filter(x=>x[1]))"); ok(not przed and w["pola"] == {"a1": "Polna 1", "a2": "00-001", "a3": "Warszawa"}, f"{v}: ukryte pola adresu", (przed, w["pola"]))
        # pęk kluczy: lista podmieniona w tle, gdy okno jest otwarte
        mk = lambda n: [{"label": f"A{i}", "street": f"Ulica {i}", "ts": i} for i in range(n)]; l("sejf_ustaw", "addresses", mk(3))
        l.krok("pek", {"odp": [["zaznacz", "A0"], ["sejf", "addresses", [{"label": "Nowy", "street": "Nowa 7", "ts": 9}] + mk(3)], ["guzik", "Usuń zaznaczone"], ["guzik", "Usuń"], ["zamknij"]]}); w["pęk"] = [a["label"] for a in l("sejf")["addresses"]]; ok(w["pęk"] == ["Nowy", "A1", "A2"], f"{v}: usunięty zaznaczony wpis, nie inny", w["pęk"])
        # pionowe karty: panel schowany, karta zamknięta, panel pokazany
        for i in range(3): l.krok("nowa", S(f"P{i}"), {})
        l.gotowe(); l.krok("funkcja", "vertical_tabs", True); l.krok("skrot", "Ctrl+Shift+A"); l.krok("zamknij", len(l("stan")["karty"]) - 2); l.krok("skrot", "Ctrl+Shift+A"); w["panel"] = len(l("stan")["karty"]); l.krok("skrot", "Ctrl+Shift+A"); l.krok("skrot", "Ctrl+Shift+A"); l.krok("funkcja", "vertical_tabs", False)
        # kontener usunięty przy dwóch oknach
        l.krok("nowa", S("K1"), {"container": KID}); l.gotowe(); l.krok("skrot", "Ctrl+N"); time.sleep(0.4); l.krok("przelacz_okno", 1); l.krok("nowa", S("K2"), {"container": KID}); l.gotowe(); kat = d / ".luna_profile/kontenery" / KID; ok(kat.is_dir(), f"{v}: folder kontenera")
        r = l.krok("ustawienia", "privacy", {"odp": [["zaznacz", "Praca"], ["guzik", "Usuń"], ["guzik", "&Yes"], ["zamknij"]]}); w["odpowiedzi"] = [x for x in r if isinstance(x[0], list)]; time.sleep(0.4); l.krok("adres", S("K3")); l.gotowe(); w["kontenery kart"] = sorted({t for o in l("kontenery") for t in o}); ok(w["kontenery kart"] == [""], f"{v}: karty usuniętego kontenera", (w["kontenery kart"], w["odpowiedzi"]))
        # zamknięte okno nie reaguje na zmiany układu; usunięcie przestrzeni ze wszystkimi kartami
        l.krok("zamknij_okno"); l.krok("przelacz_okno", 0); l.krok("funkcja", "right", False); l.krok("funkcja", "right", True); l.krok("funkcja", "workspaces", False); l.krok("usun_przestrzen", {"odp": [["guzik", "&Yes"]]}); s = l("stan"); w["karty po usunięciu przestrzeni"] = len(s["karty"]); ok(len(s["karty"]) >= 1, f"{v}: okno bez karty po usunięciu przestrzeni"); l.krok("skrot", "Ctrl+K")
        gone = l("plik", ".luna_ustawienia.json"); k, _ = l.zamknij(); ok(k == 0, f"{v}: kod {k}"); u = json.loads((d / ".luna_ustawienia.json").read_text("utf-8")); w["do usunięcia"] = u.get("containers_gone"); ok(w["do usunięcia"] == [KID] and not u.get("containers"), f"{v}: kontener na liście do usunięcia", w["do usunięcia"])
        # start: znika tylko folder usuniętego kontenera; podrobione identyfikatory nie wychodzą poza folder kontenerów
        for x in ("wazne", "Documents"): (d / x).mkdir(exist_ok=True); (d / x / "plik.txt").write_text("x")
        u["containers_gone"] = ["..", ".", "", "../../wazne", "..\\..\\wazne", str(d / "wazne"), "../../../" + d.name + "/Documents", KID + "/../../../wazne", KID]; (d / ".luna_ustawienia.json").write_text(json.dumps(u), encoding="utf-8")
        l = Luna(v, d); ok(not kat.exists(), f"{v}: folder kontenera znika po starcie"); ok((d / "wazne/plik.txt").exists() and (d / "Documents/plik.txt").exists() and (d / ".luna_profile").is_dir(), f"{v}: inne foldery nietknięte"); l("zapisz", "proba", 1); ok("containers_gone" not in l("plik", ".luna_ustawienia.json"), f"{v}: lista wyczyszczona"); k, _ = l.zamknij(); ok(k == 0, f"{v}: kod {k}")
        bez_awarii(l, "regresje"); wyn[v] = w; print(f"regresje {v}: {w}")
    if len(wyn) == 2:
        for k in wyn["py"]: ok(wyn["py"][k] == wyn["rs"][k], f"{k} inaczej niż w oryginale", f"\n     py {str(wyn['py'][k])[:500]}\n     rs {str(wyn['rs'][k])[:500]}")


CZ = {f.__name__: f for f in (awaria, uszkodzone, blokady, sto_kart, pamiec, profile, szybkie, strona, pobieranie, formularze, lacze, regresje, ramki)}
WSZYSTKIE = ["awaria:1", "awaria:2", "uszkodzone:1", "uszkodzone:2", "uszkodzone:3", "blokady:1", "sto_kart:1", "pamiec:1", "profile:1", "szybkie:1", "szybkie:2", "strona:1", "pobieranie:1", "formularze:1", "lacze:1", "lacze:2", "regresje:1", "ramki:1"]


def czesc(n, kat):
    global PORT, T
    T = Path(tempfile.mkdtemp(prefix=n.replace(":", "_") + "_", dir=kat)); T = T.resolve(); assert "Temp" in str(T), "tylko katalog tymczasowy"; s = serwer.S(("127.0.0.1", 0), Strony); PORT = s.server_port; threading.Thread(target=s.serve_forever, daemon=True).start(); n, _, z = n.partition(":"); t = time.time()
    try: CZ[n](int(z or 1))
    except Exception as e: import traceback; traceback.print_exc(file=sys.stdout); ok(False, f"{n}: test przerwany", e)
    Strony.stop.set(); WYNIKI and (T / "wyniki.json").write_text(json.dumps(WYNIKI, ensure_ascii=False, indent=1), encoding="utf-8")
    for p in PROC:
        if p.poll() is None: p.kill()
    print(f"{n}:{z}: {ILE[0]} sprawdzeń, błędów {ILE[1]}, {time.time() - t:.0f} s  ({T.as_posix()})", flush=True); os._exit(1 if ILE[1] else 0)


if __name__ == "__main__":
    kat, co = sys.argv[1], sys.argv[2:]; os.makedirs(kat, exist_ok=True); sys.stdout.reconfigure(encoding="utf-8")
    if len(co) == 1: czesc(co[0], kat)
    kol = list(co or WSZYSTKIE); zle = []; blok = threading.Lock()
    def robota():
        while True:
            with blok:
                if not kol: return
                n = kol.pop(0)
            r = subprocess.run([sys.executable, __file__, kat, n], stdout=subprocess.PIPE, stderr=subprocess.STDOUT); print(r.stdout.decode("utf-8", "replace"), end="", flush=True); r.returncode and zle.append(n)
    W = [threading.Thread(target=robota) for _ in range(int(os.environ.get("NARAZ", 3)))]; [w.start() for w in W]; [w.join() for w in W]; print("NIE PRZESZŁY: " + ", ".join(zle) if zle else "WSZYSTKO PRZESZŁO"); sys.exit(bool(zle))
