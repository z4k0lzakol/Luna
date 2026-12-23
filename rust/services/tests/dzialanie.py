"""Działanie: dwa programy na 127.0.0.1 (Rust i oryginał w każdej parze) – parowanie, karty, schowek, pliki, pilot, zgody, zerwania,
synchronizacja przez połączenie i folder; aktualizacje z lokalnego serwera i repozytorium git. Zapis zdarzeń i stan danych każdej pary
muszą być takie same jak w parze oryginał–oryginał. Prawdziwy instalator nigdy nie jest uruchamiany.

    python tests/dzialanie.py KATALOG_ROBOCZY [link|folder|aktualizacje|git …]
"""
import hashlib, http.server, json, os, re, subprocess, sys, tempfile, threading, time
from pathlib import Path
TU = Path(__file__).resolve().parent; T = Path(tempfile.mkdtemp(prefix="dzialanie_", dir=sys.argv[1])); print("wyniki:", T.as_posix(), flush=True)
EXE = Path(os.environ["CARGO_TARGET_DIR"]) / "debug/examples" / ("uslugi.exe" if os.name == "nt" else "uslugi")
SRC = {"rs": [str(EXE)], "py": [sys.executable, str(TU / "uslugi.py")]}; ILE = [0, 0]
ENV = {"QT_QPA_PLATFORM": "offscreen", "LUNA_NO_SOUND": "1", "PYTHONIOENCODING": "utf-8", "QTWEBENGINE_CHROMIUM_FLAGS": "--disable-gpu --log-level=3"}


def ok(war, co):
    ILE[0] += 1
    if not war: ILE[1] += 1; print("  BŁĄD:", co, flush=True)


class Agent:
    def __init__(self, v, kat, dane=None, pliki=None, **o):
        self.v, self.dom, self.n, self.odp, self.t0 = v, kat, 0, {}, time.time(); kat.mkdir(parents=True, exist_ok=True); self.pliki = kat / "odebrane"
        for n, t in (pliki or {}).items(): (kat / n).write_text(json.dumps(t, ensure_ascii=False), encoding="utf-8")
        if dane is not None: (kat / ".luna_ustawienia.json").write_text(json.dumps(dane, ensure_ascii=False), encoding="utf-8")
        o.setdefault("files", self.pliki.as_posix()); (kat / "opcje.json").write_text(json.dumps(o, ensure_ascii=False), encoding="utf-8"); d = kat.as_posix(); self.err = open(kat / "bledy.txt", "ab")
        self.p = subprocess.Popen([*SRC[v], "agent", str(kat / "opcje.json")], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.err, env={**os.environ, **ENV, "USERPROFILE": d, "HOME": d})
        self.ev = threading.Condition(); threading.Thread(target=self._czytaj, daemon=True).start(); self.czekaj("ready", 40)

    def _czytaj(self):
        for l in self.p.stdout:
            try: d = json.loads(l)
            except ValueError: continue
            with self.ev: self.odp["ready" if "ready" in d else d["id"]] = d; self.ev.notify_all()
        with self.ev: self.odp["koniec"] = 1; self.ev.notify_all()

    def czekaj(self, i, s=30):
        with self.ev: self.ev.wait_for(lambda: i in self.odp or "koniec" in self.odp, s)
        d = self.odp.pop(i, None)
        if d is None: raise RuntimeError(f"{self.v} {self.dom.name}: brak odpowiedzi {i}, stan programu {self.p.poll()}\n" + (self.dom / "bledy.txt").read_text("utf-8", "replace")[-1500:])
        return "BŁĄD: " + d["err"] if "err" in d else d.get("r")

    def poslij(self, c, *a):
        if self.p.poll() is not None: raise RuntimeError(f"{self.v} {self.dom.name}: program zakończył się kodem {self.p.returncode & 0xffffffff:#x} przed poleceniem {c}\n" + (self.dom / "bledy.txt").read_text("utf-8", "replace")[-1500:])
        self.n += 1; self.p.stdin.write((json.dumps({"id": self.n, "c": c, "a": list(a)}, ensure_ascii=False) + "\n").encode()); self.p.stdin.flush(); return self.n

    def __call__(self, c, *a, s=30): return self.czekaj(self.poslij(c, *a), s)
    def tekst(self): return self("notice")["text"]
    def zabij(self): self.p.kill(); self.p.wait()   # tylko program uruchomiony przez ten test
    def koniec(self):
        r = self("quit"); self.p.wait(15); return r


def az(f, s=12):
    t = time.time()
    while time.time() - t < s:
        r = f()
        if r: return r
        time.sleep(0.05)
    return f()


def norm(x, zam):
    t = json.dumps(x, ensure_ascii=False, sort_keys=True)
    for a, b in zam: t = t.replace(a, b)
    return json.loads(re.sub(r"\b\d\d\.\d\d \d\d:\d\d\b", "CZAS", re.sub(r"\b1[789]\d{8}(\d{9}|\.\d+)?\b", "0", t)))


# Serwer (w obu wersjach) odmawia i zamyka połączenie bez czytania treści żądania; Windows czasem zrywa je wtedy, zanim klient odczyta odmowę.
ZERWANE = []
def rozne(a, b, sc=""):
    if isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(set(a) | set(b)): yield from rozne(a.get(k, "-brak-"), b.get(k, "-brak-"), f"{sc}/{k}")
    elif isinstance(a, list) and isinstance(b, list) and len(a) == len(b):
        for i, (x, y) in enumerate(zip(a, b)): yield from rozne(x, y, f"{sc}[{i}]")
    elif a != b and any("WinError 10053" in str(x) for x in (a, b)) and any("nie przyjmuje" in str(x) or "wyłączona" in str(x) for x in (a, b)): ZERWANE.append(sc)
    elif a != b: yield f"{sc}: oryginał {str(a)[:200]} | {str(b)[:200]}"


def porownaj(nazwa, wz, w):
    r = list(rozne(wz, w)); ILE[0] += max(1, sum(1 for _ in w)); ILE[1] += len(r)
    for x in r[:25]: print("  RÓŻNICA", nazwa, x)
    print(f"{nazwa}: {len(w)} zapisów, różnych {len(r)}", flush=True)


KAF = lambda n: {"name": n, "url": f"https://{n.lower()}.example/"}
ZAK = lambda n: {"title": n, "url": f"https://zak-{n.lower()}.example/a?ą=1", "folder": "Test"}
SEJF = lambda n: {"logins": [{"origin": f"https://{n}.example", "user": "ż" + n, "pw": "tajne „" + n, "ts": 100}, {"origin": "https://wspolny.example", "user": "u", "pw": n, "ts": 100 if n == "a" else 200}]}
def dane(n, **k): return {"link": {"on": True, "feat": {"sync": False}}, "sync": {"device": n * 12, "name": f"Komputer {n.upper()}"}, "engine": "Brave" if n == "a" else "DuckDuckGo", "reader": {"font": n}, "zoom_sites": {f"{n}.example": 1.25}, **k}
def polacz_plik(n, typ): return {".luna_polaczenie.json": {"id": n * 16, "name": f"Komputer {n.upper()}", "type": typ, "peers": {}}}
def napelnij(x, n):
    x("set", "tiles", [KAF("K" + n), KAF("Wspólny")]); x("set", "bookmarks", [ZAK("Z" + n), ZAK("Wsp")]); x("set", "readlater", [{"id": f"id-{n}", "url": f"https://czytaj-{n}.example/", "title": "Czytaj " + n, "ts": 5, "read": False}])
    x("set", "highlights", {f"https://{n}.example/": [{"text": "zażółć " + n, "color": "y"}]}); x("set", "addresses", [{"name": "Jan " + n, "city": "Łódź"}]); x("set", "logins", SEJF(n)["logins"]); x("set", "deleted", {})
SEKR = {"cards": [{"number": "4111111111111111", "name": "Test"}], "forms": [{"origin": "https://f.example", "v": "ż"}], "never_fill": ["https://n.example"]}   # nie są synchronizowane
def stan(x):
    s = x("state"); s["settings"] = {k: v for k, v in s["settings"].items() if k not in ("stats", "days", "last_ver")}; return s


def link(va, vb):
    k = T / f"link_{va}_{vb}"; w = {}; W = lambda n, v: w.__setitem__(f"{len(w):02} {n}", v)
    KA = [{"url": "https://karta-a.example/", "title": "Karta A"}, {"url": "", "title": "pusta"}]; KB = [{"url": "https://karta-b.example/", "title": "Karta „B”"}]
    a = Agent(va, k / "a", dane("a"), polacz_plik("a", "desktop"), name="A", tabs=KA); b = Agent(vb, k / "b", dane("b"), polacz_plik("b", "phone"), name="B", tabs=KB)
    napelnij(a, "a"); napelnij(b, "b"); [a("set", x, y) for x, y in SEKR.items()]; ia, ib = a("start"), b("start"); ok(ia["ok"] and ib["ok"], f"start {ia} {ib}"); A, B = ia["id"], ib["id"]
    zam = [(ia["fp"], "FPA"), (ib["fp"], "FPB"), (str(ia["port"]), "0"), (str(ib["port"]), "0"), (k.as_posix(), "KAT"), (str(k).replace("\\", "\\\\"), "KAT")]
    adr = lambda i, n, t: (i["id"], n, t, i["fp"], "127.0.0.1", i["port"])
    a("page", "devices"); W("strona przed", a("labels")); W("menu bez urządzeń", a("menu", "https://x.example/", "X"))
    # pliki od niesparowanego: wyłączone, potem z pytaniem
    pl = k / "wys"; pl.mkdir(); (pl / "zdjęcie ż.bin").write_bytes(os.urandom(300_000)); (pl / "notatka.txt").write_text("ąę\n" * 50, encoding="utf-8"); (pl / "duży.bin").write_bytes(os.urandom(60_000_000)); P = lambda *n: [(pl / x).as_posix() for x in n]
    b("saw", *adr(ia, "Komputer A", "desktop")); W("w pobliżu", b("nearby"))
    b("send_files", A, P("notatka.txt")); W("niesparowany – wyłączone", az(lambda: "Nie udało" in b.tekst() and b.tekst()))
    a("feat", "files_unpaired", True); time.sleep(0.3); b("send_files", A, P("notatka.txt")); W("pytanie niesparowany", az(lambda: "chce wysłać" in a.tekst() and a("notice"))); a("nclick", "Przyjmij"); W("po przyjęciu", az(lambda: "Wysłano" in b.tekst() and b.tekst())); W("odebrano", az(lambda: "Odebrano" in a.tekst() and a("notice")))
    # parowanie: złe kody, dobry kod, kod jednorazowy
    kod = a("code"); zly = "000000" if kod != "000000" else "111111"; W("zły kod", b("pair", "127.0.0.1", ia["port"], ia["fp"], zly)); W("zły certyfikat", b("pair", "127.0.0.1", ia["port"], "0" * 64, kod)); W("brak zgody bez parowania", b("tabs", A))
    r = b("pair", "127.0.0.1", ia["port"], ia["fp"], kod); W("parowanie", r); W("kod drugi raz", b("pair", "127.0.0.1", ia["port"], ia["fp"], kod)); W("komunikaty", [az(lambda: "Sparowano" in x.tekst() and x.tekst()) for x in (a, b)]); W("urządzenia", [a("peers"), b("peers")])
    a("saw", *adr(ib, "Komputer B", "phone")); b("saw", *adr(ia, "Komputer A", "desktop")); W("dostępne", [a("reachable", B), b("reachable", A)]); W("strona po", az(lambda: any("w tej sieci" in t for t in a("labels")) and a("labels"))); W("menu", a("menu", "https://menu.example/", "Z menu"))
    # karta z menu i adresy
    a("log"); b("log"); a("trigger", 0); W("karta z menu", az(lambda: b("log"))); W("komunikat karty", [b.tekst(), az(lambda: "Wysłano na" in a.tekst() and a.tekst())])
    for u in ("javascript:alert(1)", "file:///C:/x", "https://ok.example/ż?a=1&b=„2”"): a("send_url", B, u, "T"); time.sleep(0.6); W("adres " + u, [b("log"), a.tekst()])
    b("feat", "open", False); time.sleep(0.2); a("send_url", B, "https://x.example/", ""); W("strony wyłączone", [az(lambda: "Nie udało" in a.tekst() and a.tekst()), b("log")])
    # synchronizacja przez połączenie: pierwsze spotkanie, hasła wyłączone; potem włączone po obu stronach i usunięcie
    time.sleep(4.5); a("sync"); b("sync"); time.sleep(0.5); W("sync wyłączony", [a("state")["link_tabs"], b("state")["link_tabs"], len(b("state")["bookmarks"])])   # minęły też synchronizacje po starcie i wykryciu
    for x in (b, a): x("feat", "sync", True)
    a("sync"); az(lambda: a("state")["link_tabs"]); W("sync bez haseł", [stan(a), stan(b)])
    for x in (a, b): x("feat", "passwords", True)
    time.sleep(0.3); a("sync"); az(lambda: len(a("state")["logins"]) == 3); W("sync z hasłami", [stan(a), stan(b)]); time.sleep(3.6)   # suma przy pierwszym spotkaniu dostaje czas o 1–2 s późniejszy
    b("set", "bookmarks", [ZAK("Nowa")]); b("set", "deleted", {"https://a.example|ża": 10**10}); b("sync"); az(lambda: a("state")["bookmarks"] == b("state")["bookmarks"]); W("sync nowsza wygrywa", [stan(a), stan(b)])
    b("feat", "sync", False); time.sleep(0.2); a("set", "bookmarks", [ZAK("Nie dojdzie")]); a("sync"); time.sleep(1); W("sync wyłączony u odbiorcy", b("state")["bookmarks"]); b("feat", "sync", True)
    b("feat", "tabs", False); time.sleep(0.3); W("karty wyłączone", a("tabs", B)); b("feat", "tabs", True); time.sleep(0.3); b("stop"); b("on", True); b("start"); pn = b("start")["port"]; zam.append((str(pn), "0")); a("saw", B, "Komputer B", "phone", ib["fp"], "127.0.0.1", pn); b("saw", *adr(ia, "Komputer A", "desktop")); W("karty", a("tabs", B)); W("czas wymiany", bool(a("state")["settings"]["link"].get("last_sync")))
    W("karty i formularze w sejfie", [{x: y("vault").get(x) for x in SEKR} for y in (a, b)]); ok(all(a("vault").get(x) == y for x, y in SEKR.items()) and not any(b("vault").get(x) for x in SEKR), "karty i formularze")
    # schowek
    a("clip", "nie powinno dojść"); time.sleep(0.6); W("schowek wyłączony", b("clip?")); [x("feat", "clip", True) for x in (a, b)]; time.sleep(0.2); a("clip", "Zażółć\n„gęślą”"); W("schowek", az(lambda: b("clip?") == "Zażółć\n„gęślą”" and [b("clip?"), b.tekst()])); b("clip", "odwrotnie"); W("schowek odwrotnie", az(lambda: a("clip?") == "odwrotnie" and a("clip?")))
    # hasło skopiowane przez Lunę zostaje na tym komputerze (w obie strony), zwykły tekst po nim znów przechodzi
    a("secret", "Tajne-hasło-1"); b("secret", "123456"); time.sleep(1.2); W("sekret zostaje", [a("clip?"), b("clip?")]); a("clip", "zwykły po sekrecie"); W("zwykły tekst po sekrecie", az(lambda: b("clip?") == "zwykły po sekrecie" and b("clip?"))); a("clip", "Tajne-hasło-1"); time.sleep(0.8); W("ten sam sekret wpisany ręcznie", b("clip?")); b("feat", "clip", False)
    # pilot i powiadomienia
    for c in (("playpause", None), ("seek", -10), ("seek", "abc"), ("volume", 0.5), ("mute", None), ("fullscreen", None), ("next_tab", None), ("prev_tab", None), ("nieznane", 1), ("seek", {"a": 1})): W(f"pilot {c}", [b("remote", A, *c), (time.sleep(0.15), a("log"))[1]])
    a("feat", "remote", False); time.sleep(0.2); W("pilot wyłączony", [b("remote", A, "mute", None), a("log")])
    a("notify", "Nie", "x"); time.sleep(0.3); b("nclick", "nic"); a("feat", "notify_send", True); a("notify", "Pobrano", "plik.zip"); W("powiadomienie", az(lambda: "Pobrano" in b.tekst() and b.tekst())); a("notify", "Bez treści"); W("powiadomienie bez treści", az(lambda: "Bez treści" in b.tekst() and b.tekst()))
    # pliki: zgoda, odmowa, automatycznie, wyłączone, przerwanie, zerwanie połączenia
    a("send_files", B, P("zdjęcie ż.bin", "notatka.txt")); W("pliki pytanie", [az(lambda: "chce wysłać" in b.tekst() and b("notice")), a.tekst()]); b("nclick", "Przyjmij"); W("pliki przyjęte", [az(lambda: "Wysłano" in a.tekst() and a.tekst()), az(lambda: "Odebrano" in b.tekst() and b("notice"))])
    for f in ("zdjęcie ż.bin", "notatka.txt"): ok((b.pliki / f).exists() and (b.pliki / f).read_bytes() == (pl / f).read_bytes(), "treść " + f)
    if os.name == "nt": W("znacznik pobrania", open(str(b.pliki / "notatka.txt") + ":Zone.Identifier").read())
    a("send_files", B, P("notatka.txt")); az(lambda: "chce wysłać" in b.tekst() and b("notice")["visible"]); b("nclick", "Odrzuć"); W("odmowa", az(lambda: "Nie udało" in a.tekst() and a.tekst()))
    b("feat", "files_auto", True); time.sleep(0.2); a("send_files", B, P("notatka.txt")); W("automatycznie", [az(lambda: "Wysłano" in a.tekst() and a.tekst()), az(lambda: "Odebrano" in b.tekst() and b.tekst())])
    b("feat", "files", False); time.sleep(0.2); a("send_files", B, P("notatka.txt")); r = az(lambda: "Nie udało" in a.tekst() and a.tekst()) or ""; W("pliki wyłączone", bool(r)); ok("nie przyjmuje plików" in r or (vb == "py" and "WinError 100" in r), "pliki wyłączone: " + r); b("feat", "files", True); time.sleep(0.2)
    a("send_files", B, P("duży.bin")); a("cancel"); W("przerwane przez nadawcę", az(lambda: "przerwano" in a.tekst() and a.tekst())); time.sleep(1)
    a("send_files", B, P("duży.bin")); W("duży plik", az(lambda: "Wysłano" in a.tekst() and a.tekst(), 60)); time.sleep(0.5)
    W("pliki odbiorcy", sorted(f.name for f in b.pliki.iterdir()) if vb else 0); d = [f for f in b.pliki.iterdir() if f.stat().st_size == 60_000_000]; ok(len(d) == 1 and hashlib.sha256(d[0].read_bytes()).digest() == hashlib.sha256((pl / "duży.bin").read_bytes()).digest(), "suma dużego pliku")
    # (przy wyłączonych plikach serwer oryginału zrywa czasem połączenie, zanim nadawca odczyta odpowiedź – stąd dwa dozwolone komunikaty)
    # zajęty odbiorca: czeka, a potem synchronizuje
    b("set", "bookmarks", [ZAK("Po blokadzie")]); i = b.poslij("block", 2500); a("sync"); b.czekaj(i); W("zajęty odbiorca", az(lambda: a("state")["bookmarks"] == [ZAK("Po blokadzie")]))
    # wyłączenie w trakcie pytania i całkowite zerwanie
    b("feat", "files_auto", False); time.sleep(0.2); a("send_files", B, P("notatka.txt")); az(lambda: "chce wysłać" in b.tekst() and b("notice")["visible"]); t = b.koniec(); ok(t < 5, f"zamykanie w trakcie pytania trwało {t}"); W("zamknięty w trakcie pytania", bool(az(lambda: "Nie udało" in a.tekst(), 20)))
    b = Agent(vb, k / "b", None, name="B", tabs=KB); ib2 = b("start"); zam.append((str(ib2["port"]), "0")); W("po ponownym uruchomieniu", [ib2["id"] == B, ib2["fp"] == ib["fp"], b("peers"), {x: y for x, y in stan(b).items() if x != "settings"}]); a("saw", B, "Komputer B", "phone", ib["fp"], "127.0.0.1", ib2["port"])
    b("close_window"); time.sleep(0.4); a("send_url", B, "https://po-zamknieciu.example/", ""); time.sleep(0.8); a("sync"); time.sleep(0.8); W("okno odbiorcy zamknięte", [a.tekst(), len(b("peers"))])
    b.zabij(); a("send_url", B, "https://x.example/", ""); W("zabity odbiorca", bool(az(lambda: "Nie udało" in a.tekst(), 25)))
    # usunięcie urządzenia
    b = Agent(vb, k / "b", None, name="B", tabs=KB); ib3 = b("start"); zam.append((str(ib3["port"]), "0")); a("saw", B, "Komputer B", "phone", ib["fp"], "127.0.0.1", ib3["port"]); a("forget", B, True); W("usunięte", [a("peers"), az(lambda: b("peers") == [], 6)]); W("strona po usunięciu", a("labels"))
    b.zabij() if vb == "py" and False else b.koniec(); t = a.koniec(); ok(t < 5, f"zamykanie {t}")
    return norm(w, zam)


def folder(va, vb):
    k = T / f"folder_{va}_{vb}"; w = {}; W = lambda n, v: w.__setitem__(f"{len(w):02} {n}", v); f = k / "chmura"; f.mkdir(parents=True)
    d = lambda n, **s: {**dane(n), "link": {"on": False}, "sync": {"device": n * 12, "name": f"Komputer {n.upper()}", "on": True, "folder": f.as_posix(), **s}}
    a = Agent(va, k / "a", d("a"), tabs=[{"url": "https://a.example/", "title": "A"}]); b = Agent(vb, k / "b", d("b"), tabs=[]); napelnij(a, "a"); napelnij(b, "b")
    time.sleep(1.2)   # zapis po starcie (pół sekundy ciszy) przesuwałby pierwsze wysłanie, tak samo w obu wersjach
    a("set", "sync_pw", "haslo-testowe"); a("sync_start"); W("wysłane po 5 s", bool(az(lambda: list((f / "Luna-sync").glob("*.lunasync")), 9))); ok(b"example" not in next((f / "Luna-sync").glob("a*.lunasync")).read_bytes(), "plik nie jest zaszyfrowany")
    b("page", "sync"); W("strona – brak hasła", b("labels")); b("set", "sync_pw", "inne-haslo"); b("sync_start"); W("inne hasło", [b("state")["sync_error"], b("labels")]); b("set", "sync_pw", "haslo-testowe"); time.sleep(1.1); b("sync_read"); W("po odczycie", stan(b)); b("sync_write")
    W("obserwator folderu", bool(az(lambda: len(a("state")["tiles"]) == 3, 9))); a("sync_read"); W("obie strony", [stan(a), stan(b)]); time.sleep(3.6)   # suma przy pierwszym spotkaniu dostaje czas o 1–2 s późniejszy
    a("set", "tiles", [KAF("Jedyny")]); a("sync_write"); W("zmiana przechodzi sama", bool(az(lambda: b("state")["tiles"] == [KAF("Jedyny")], 9))); time.sleep(0.3)
    b("check", 0, False); W("wyłączona", [b("labels"), b("state")["settings"]["sync"].get("on")]); a("set", "tiles", [KAF("Drugi")]); a("sync_write"); time.sleep(2.2); W("wyłączona nie odbiera", b("state")["tiles"])
    b("edit", 1, "  Nowa nazwa  "); W("nazwa", b("state")["settings"]["sync"]["name"]); (f / "Luna-sync" / "zepsuty.lunasync").write_bytes(b"xyz"); b("check", 0, True); W("zepsuty plik", [b("state")["sync_error"], b("state")["tiles"]])
    i = b.poslij("pclick", "Ustaw hasło…"); W("okno hasła", az(lambda: b("dialog"))); b("answer", "krótkie", True); W("krótkie hasło", az(lambda: "msg" in (b("dialog") or "") and b("dialog"))); b("answer", "", True); b.czekaj(i)
    i = b.poslij("pclick", "Ustaw hasło…"); az(lambda: b("dialog")); b("answer", "nowe-haslo-1", True); az(lambda: "Powtórz" in (b("dialog") or "")); b("answer", "nowe-haslo-2", True); W("różne hasła", az(lambda: "msg" in (b("dialog") or "") and b("dialog"))); b("answer", "", True); b.czekaj(i)
    b("page_close"); a.koniec(); b.koniec(); return norm(w, [(k.as_posix(), "KAT")])


class Serwer(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.0"; pliki = {}; zap = []
    def log_message(self, *a): pass
    def do_GET(self):
        Serwer.zap.append([self.path, self.headers.get("Accept", "")]); x = Serwer.pliki.get(self.path)
        if x is None: self.send_error(404); return
        if isinstance(x, str): self.send_response(302); self.send_header("Location", x); self.end_headers(); return
        t, dl = x if isinstance(x, tuple) else (x, len(x)); self.send_response(200); self.send_header("Content-Length", str(dl)); self.end_headers(); self.wfile.write(t)


def aktualizacje(v, _=None):
    s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Serwer); threading.Thread(target=s.serve_forever, daemon=True).start(); u = f"http://127.0.0.1:{s.server_port}"; Serwer.zap = []
    k = T / f"akt_{v}"; w = {}; fo = k / "pobrane"; fo.mkdir(parents=True); W = lambda n, x: w.__setitem__(f"{len(w):02} {n}", x); N = "Luna-Windows-Setup.exe"; tr = b"MZ" + os.urandom(200_000); su = lambda b_: hashlib.sha256(b_).hexdigest()
    def wyd(tag, nazwy=(N, "SHA256SUMS.txt"), **x): return json.dumps({"tag_name": tag, "html_url": u + "/strona", "assets": [{"name": n, "browser_download_url": f"{u}/{n}"} for n in nazwy], **x}).encode()
    a = Agent(v, k / "dom", {}, up={"kind": "win", "api": u + "/api", "folder": str(fo), "signature": "NotSigned"})
    def spr(n, tresc):
        Serwer.pliki["/api"] = tresc; a("log"); a("release"); W("wydanie " + n, az(lambda: a("log"), 15))
    for n, t in (("nowsze", wyd("v99.0.1")), ("starsze", wyd("v0.0.9")), ("takie samo", wyd("1.0.20")), ("duże V", wyd("V2.0")), ("bez numeru", b"{}"), ("zły JSON", b"<html>"), ("lista", b"[]"), ("assets null", b'{"tag_name":"v9","assets":null}'), ("ucięte", (b'{"tag_name":"v9"', 500)), ("dziwny numer", wyd("v9.x-beta")), ("bez strony", b'{"tag_name":"v9","html_url":null}')): spr(n, t)
    del Serwer.pliki["/api"]; a("log"); a("release"); W("wydanie 404", az(lambda: a("log")))
    As = {N: f"{u}/{N}", "SHA256SUMS.txt": u + "/SHA256SUMS.txt"}; lista = lambda: sorted(f.name for f in fo.iterdir())
    def pob(n, ver, plik, sumy, as_=As, sekund=20):
        Serwer.pliki.update({"/" + N: plik, "/SHA256SUMS.txt": sumy}); a("log"); a("fetch", ver, as_); l = []
        az(lambda: (l.extend(a("log")), any(x[0] in ("ready", "failed") for x in l))[1], sekund); W("pobranie " + n, [[x for x in l if x[0] != "progress"], lista(), a("install", True)[0] if not any(x[0] == "ready" for x in l) else "-"]); return l
    pob("bez sum w wydaniu", "9.1", tr, b"", {N: As[N]}); pob("bez instalatora", "9.1", tr, b"", {"SHA256SUMS.txt": As["SHA256SUMS.txt"], "Luna-Linux-x86_64.AppImage": "x"})
    pob("brak sumy pliku", "9.1", tr, (su(tr) + "  inny.exe\n").encode()); pob("suma nie szesnastkowa", "9.1", tr, ("z" * 64 + "  " + N).encode()); pob("zła suma", "9.1", tr, ("0" * 64 + "  " + N + "\n").encode()); pob("ucięty plik", "9.1", (tr[:90_000], len(tr)), f"{su(tr)}  {N}\n".encode()); pob("podmieniony", "9.1", tr[:-1] + b"?", f"{su(tr)}  {N}\n".encode()); pob("404 instalatora", "9.1", None, f"{su(tr)}  {N}\n".encode()); pob("404 sum", "9.1", tr, None)
    martwy = {N: "http://127.0.0.1:1/x", "SHA256SUMS.txt": u + "/SHA256SUMS.txt"}; l = pob("brak sieci", "9.1", tr, f"{su(tr)}  {N}\n".encode(), martwy, 30); n = [x for x in w if x.endswith("brak sieci")][0]; w[n][0] = [x[0] for x in w[n][0]]
    # starsze pliki i części: porzucone znikają, świeża część innego profilu zostaje
    for x, g in (("Luna-0.1-Windows-Setup.exe", 0), (N + ".1-aa.part", 7200), (N + ".2-bb.part", 0), ("obcy.txt", 9999)): p = fo / x; p.write_bytes(b"x"); g and os.utime(p, (time.time() - g,) * 2)
    Serwer.pliki["/dalej"] = "/" + N; l = pob("poprawne przez przekierowanie", "9.2", tr, f"{'1' * 64}  inny\n{su(tr).upper()} *{N}\r\n".encode(), {**As, N: u + "/dalej"}); pr = [x[1] for x in l if x[0] == "progress"]; ok(pr and pr[-1] == 100 and pr == sorted(pr), f"postęp {pr[:5]}"); ok((fo / N).read_bytes() == tr, "zapisany plik")
    z = len(Serwer.zap); pob("drugi raz ta sama wersja", "9.2", tr, b""); W("bez zapytań", len(Serwer.zap) - z)
    r = a("install", True); r[1] = [[x[0], x[1], sorted(y for y in x[2] if y[0] != "L_RUN"), sorted(y[0] for y in x[2])] for x in r[1]]; W("instalacja", r); W("instalacja drugi raz", a("install", True)[0]); ok("uslugi" in EXE.name, "")
    W("zapytania", Serwer.zap); a.koniec()
    for st in ("HashMismatch", "NotTrusted", "Valid"):   # podpis Authenticode; gotowy poprawny plik nie jest pobierany drugi raz
        a = Agent(v, k / "dom2", {}, up={"kind": "win", "folder": str(fo), "signature": st}); pob("podpis " + st, "9.2", tr, f"{su(tr)}  {N}\n".encode()); a.koniec()
    if os.name == "nt": a = Agent(v, k / "dom3", {}, up={"kind": "win", "folder": str(fo)}); pob("prawdziwe sprawdzenie podpisu", "9.2", tr, f"{su(tr)}  {N}\n".encode(), sekund=60); a.koniec()
    a = Agent(v, k / "dom4", {}, up={"kind": "win", "folder": str(fo), "signature": "Valid"}); (fo / N).write_bytes(b"MZ podmieniony"); pob("podmieniony gotowy plik", "9.2", tr, f"{su(tr)}  {N}\n".encode()); ok((fo / N).read_bytes() == tr, "podmieniony plik zastąpiony")
    if v == "rs": a("side"); a("log"); a("fetch", "9.9", As); ok(az(lambda: a("log")) == [["failed", "ta wersja Luny nie aktualizuje się sama"]] and a("install", True)[0] is False and a("side") == [True, False] and a("up_pull")[0] is False, "blokada wersji dodatkowej")
    a.koniec(); s.shutdown(); return norm(w, [(u, "ADRES"), (k.as_posix(), "KAT"), (str(k).replace("\\", "\\\\"), "KAT")])


def git(v, _=None):
    k = T / f"git_{v}"; w = {}; W = lambda n, x: w.__setitem__(f"{len(w):02} {n}", x); k.mkdir(); e = {**os.environ, "GIT_CONFIG_GLOBAL": str(k / "cfg"), "GIT_CONFIG_NOSYSTEM": "1"}; (k / "cfg").write_text("[user]\nname=Test\nemail=test@example.com\n[init]\ndefaultBranch=main\n")
    def g(d, *a, t="2026-01-03T10:00:00"): return subprocess.run(["git", "-C", str(d), *a], env={**e, "GIT_AUTHOR_DATE": t, "GIT_COMMITTER_DATE": t}, check=True, capture_output=True).stdout.decode().strip()
    src, kl = k / "zrodlo", k / "klon"; src.mkdir(); g(src, "init"); zap = lambda i, m: ((src / "a.txt").write_text(str(i)), g(src, "add", "."), g(src, "commit", "-m", m)); zap(0, "Początek"); g(k, "clone", str(src), str(kl)); h0 = g(kl, "rev-parse", "HEAD")
    a = Agent(v, k / "dom", {}, up={"repo": kl.as_posix()}); W("wersja", a("up_version"))
    def spr(n): a("log"); a("up_check"); W(n, az(lambda: a("log"))[:1])
    spr("aktualna"); zap(1, "Szybsze karty\n\nOpis zmiany\n- punkt pierwszy\n  dalszy ciąg\n- punkt <drugi> ż\n\nCo-Authored-By: X <x@example.com>"); zap(2, "Druga"); spr("dwie nowe")
    (kl / "a.txt").write_text("lokalna"); spr("niezapisane zmiany"); W("pull przy zmianach", a("up_pull")[0]); g(kl, "checkout", "a.txt"); W("pull", a("up_pull")); spr("po pull")
    for n, x in (("od początku", h0), ("nieznany commit", "0" * 40), ("pierwszy raz", ""), ("bieżący", g(kl, "rev-parse", "HEAD"))): a("log"); a("up_news", x); W("zmiany " + n, az(lambda: a("log"))[:1])
    (k / "zrodlo").rename(k / "zniknelo"); a("log"); a("up_check"); r = az(lambda: a("log"))[0]; W("brak źródła", [r[1:3], bool(r[3]), r[4:]]); a.koniec(); return norm(w, [(k.as_posix(), "KAT"), (str(k).replace("\\", "\\\\"), "KAT")])


def okna(v, _=None):
    """Okna: parowanie z listy i kodem, nazwa, usuwanie, wybór urządzenia, zamykanie strony w trakcie pobierania aktualizacji."""
    k = T / f"okna_{v}"; w = {}; W = lambda n, x: w.__setitem__(f"{len(w):02} {n}", x); fo = k / "pobrane"; fo.mkdir(parents=True); N = "Luna-Windows-Setup.exe"; tr = b"MZ" + os.urandom(3_000_000)
    s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Wolny); threading.Thread(target=s.serve_forever, daemon=True).start(); u = f"http://127.0.0.1:{s.server_port}"
    Serwer.pliki.update({"/api": json.dumps({"tag_name": "v99.1", "html_url": u + "/strona", "assets": [{"name": n, "browser_download_url": f"{u}/{n}"} for n in (N, "SHA256SUMS.txt")]}).encode(), "/" + N: tr, "/SHA256SUMS.txt": f"{hashlib.sha256(tr).hexdigest()}  {N}".encode()})
    up = {"kind": "win", "api": u + "/api", "folder": str(fo), "signature": "NotSigned"}
    a = Agent(v, k / "a", dane("a", link={"on": False, "feat": {"sync": False}}), polacz_plik("a", "desktop"), name="A", up=up); b = Agent("py", k / "b", dane("b"), polacz_plik("b", "phone"), name="B"); c = Agent("py", k / "c", dane("c"), polacz_plik("c", "desktop"), name="C"); ib, ic = b("start"), c("start"); okno = lambda x, t: az(lambda: t in (x("dialog") or "") and x("dialog"))
    a("page", "devices"); W("wyłączone", a("labels")); a("check", 0, True); W("włączone przełącznikiem", a("labels")); i = a.poslij("pclick", "Wyślij pliki…"); W("brak urządzeń", okno(a, "msg")); a("answer", "", True); a.czekaj(i)
    i = a.poslij("pclick", "Sparuj urządzenie…"); W("okno parowania", okno(a, "okno")); ia = a("start"); a("saw", ib["id"], "Komputer B", "phone", ib["fp"], "127.0.0.1", ib["port"]); W("z telefonu", b("pair", "127.0.0.1", ia["port"], ia["fp"], a("code"))); a.czekaj(i); W("okno zamknęło się samo", a("dialog")); a("saw", ib["id"], "Komputer B", "phone", ib["fp"], "127.0.0.1", ib["port"]); a("page", "devices"); time.sleep(0.4); W("po parowaniu", a("labels"))   # oryginał do następnego ogłoszenia pokazuje je też jako niesparowane
    a("saw", ic["id"], "Komputer C", "desktop", ic["fp"], "127.0.0.1", ic["port"]); time.sleep(0.4); W("widać drugi", a("labels"))
    for kod in ("12", "000000", None):
        i = a.poslij("pclick", "Połącz…"); W(f"pytanie o kod {kod}", okno(a, "input")); a("answer", kod or "", kod is not None); W("odpowiedź", okno(a, "msg") if kod else None); kod and a("answer", "", True); a.czekaj(i)
    i = a.poslij("pclick", "Połącz…"); okno(a, "input"); kod = c("code"); a("answer", f" {kod[:3]} {kod[3:]} ", True); a.czekaj(i); az(lambda: len(a("peers")) == 2); time.sleep(0.4); W("połączone z listy", [bool(az(lambda: len(a("peers")) == 2)), a("labels")])
    i = a.poslij("pclick", "Wyślij pliki…"); W("wybór urządzenia", okno(a, "input")); a("answer", "", False); a.czekaj(i)
    a("edit", 0, "  Nowa nazwa  "); W("nazwa", a("file", ".luna_polaczenie.json")["name"]); a("edit", 0, "   "); W("pusta nazwa", a("file", ".luna_polaczenie.json")["name"])
    for t in (False, True): i = a.poslij("pclick", "Usuń"); W(f"usuwanie {t}", okno(a, "msg")); a("answer", "", t); a.czekaj(i); W("zostały", [p["name"] for p in a("peers")])
    i = a.poslij("pclick", "Sparuj urządzenie…"); okno(a, "okno"); a("answer", "", False); a.czekaj(i); W("okno zamknięte ręcznie", a("labels"))
    a("page_close"); c("forget", ia["id"], True); W("zdarzenie po zamknięciu strony", az(lambda: a("peers") == [] and "żyje"))
    # aktualizacje: strona otwarta, potem zamknięta w trakcie pobierania
    a("page", "updates"); a("log"); a("pclick", "Sprawdź teraz"); W("nowa wersja", az(lambda: (lambda x: [y.replace(x, "") for y in a("labels") if "gotowa" in y])(""), 15)); W("zgłoszenie", a("log")); a("page_close"); a.koniec()
    a = Agent(v, k / "a", None, name="A", up=up); (fo / N).unlink(); a("page", "updates"); a("pclick", "Sprawdź teraz"); W("postęp", bool(az(lambda: any("%" in y for y in a("labels")), 15))); a("page_close"); W("pobrane mimo zamknięcia strony", bool(az(lambda: (fo / N).exists(), 15))); (fo / N).unlink(); a.koniec()
    a = Agent(v, k / "a", None, name="A", up=up); a("page", "updates"); a("pclick", "Sprawdź teraz"); az(lambda: any("%" in y for y in a("labels")), 15); t = a.koniec(); ok(t < 5, f"zamykanie przy pobieraniu {t}"); W("przerwane zamknięciem", (fo / N).exists())
    for x in (b, c): x.koniec()
    s.shutdown(); return norm(w, [(u, "ADRES"), (k.as_posix(), "KAT"), (str(k).replace("\\", "\\\\"), "KAT")])


class Wolny(Serwer):   # duży plik w kawałkach, żeby zdążyć zamknąć stronę
    def do_GET(self):
        x = Serwer.pliki.get(self.path)
        if not isinstance(x, bytes) or len(x) < 10**6: return super().do_GET()
        self.send_response(200); self.send_header("Content-Length", str(len(x))); self.end_headers()
        try:
            for i in range(0, len(x), 100_000): self.wfile.write(x[i:i + 100_000]); time.sleep(0.05)
        except OSError: pass


CO = sys.argv[2:] or ["link", "folder", "aktualizacje", "git", "okna"]
for n in CO:
    f = {"link": link, "folder": folder, "aktualizacje": aktualizacje, "git": git, "okna": okna}[n]; pary = [("py", "py"), ("rs", "rs"), ("rs", "py"), ("py", "rs")] if n in ("link", "folder") else [("py", ""), ("rs", "")]; wz = None
    for p in pary:
        t = time.time(); r = f(*p); (T / f"{n}_{p[0]}{p[1]}.json").write_text(json.dumps(r, ensure_ascii=False, indent=1), encoding="utf-8")
        if wz is None: wz = r; print(f"{n} {'–'.join(x for x in p if x)}: {len(r)} zapisów (wzór), {time.time() - t:.0f} s; puste: {[k for k, v in r.items() if not v or v == [None]]}", flush=True)
        else: porownaj(f"{n} {'–'.join(x for x in p if x)}", wz, r)
print(f"RAZEM: {ILE[0]} sprawdzeń, błędów {ILE[1]}; odmowy ze zerwanym połączeniem (tak samo możliwe w oryginale): {len(ZERWANE)}"); sys.exit(1 if ILE[1] else 0)
