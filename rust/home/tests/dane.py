# Tworzy dane i kroki testów (te same dla luna.py i wersji w Rust).   python dane.py PLIK.json
import json, random, sys
R = random.Random(20)
SITES = [("YouTube", "https://www.youtube.com/"), ("Wikipedia, wolna encyklopedia", "https://pl.wikipedia.org/wiki/Żółw_błotny"), ("Allegro – zakupy", "https://allegro.pl/listing?string=buty%20zimowe"), ("Onet", "https://www.onet.pl/"),
    ("Żółte łódki: ćwiczenia", "https://łódki.pl/ćwiczenia?q=źdźbło#góra"), ("GitHub", "https://github.com/"), ("", "https://bez-tytulu.example.com/a/b?c=1&d=2"), ("Pogoda Kraków", "https://pogoda.example.pl/krakow"), ("Kotek <b>pogrubiony</b> & spółka", "https://koty.example/kot"),
    ("Mapy Google", "https://www.google.com/maps"), ("Kalkulator 2+2=4", "https://kalkulator.pl/2+2"), ("Bardzo długi tytuł strony, który na pewno nie zmieści się w wąskim okienku podpowiedzi ani na kafelku ekranu głównego", "https://dlugi.example.org/" + "x" * 90),
    ("Straße ΟΔΟΣ İstanbul", "https://example.com/STRASSE"), ("Serwer domowy", "http://localhost:8080/panel"), ("日本語のページ", "https://ja.wikipedia.org/wiki/日本"), ("Reddit – kot", "https://www.reddit.com/r/koty"), ("Gazeta Łódź", "https://lodz.gazeta.pl/"), ("X", "https://x.com/home"),
    ("Program TV", "https://programtv.onet.pl/"), ("plik.pdf", "file:///C:/Users/a/plik.pdf"), ("Poczta", "https://poczta.onet.pl/?a=%C5%BC"), ("Kot w butach – film", "https://filmy.example/kot-w-butach"), ("kot", "https://kot.pl"), ("KOTY", "https://KOTY.PL/Koty")]
WORDS = ["kot", "Kot", "ko", "k", "ż", "żół", "ŻÓŁW", "łódk", "łó", "o", "onet", "ONET.pl", "pl", "allegro buty", "buty zimowe", "wiki", "youtube.com", "https://", "https://www.onet.pl/", "2+2", "2+2*3", "12/4=", "sqrt(16)", "5% z 200", "www", "example", "example.com", "x", "a b", "?", "#", "@", "&", "%20", "\\",
    "straße", "STRASSE", "οδος", "ΟΔΟΣ", "istanbul", "İ", "日本", "🙂", "kot 🙂", "nie ma takiego", "zażółć gęślą jaźń", "localhost", "localhost:8080", "127.0.0.1:5000/x", "file:///C:", "about:blank", "pogoda kraków jutro", "http://x", "mailto:a@b.pl", "  kot  ", "\tkot", "kot\u00a0w", "a", "maps", "+", "C++", "50% taniej", "a/b?c=d&e", "ą" * 60,
    "yt", "yt ", "yt kot", "YT Kot", "yt @kanał", "yt #morze", "yt #", "yt @", "yt @a b", "sp lofi hip hop", "ig #morze", "ig @ktoś", "tt @ktoś", "fb", "rd koty", "x kot", "tw #luna", "nf film {p}", "yt {q}", "ytm a/b", "twitch  dwa  odstępy", "linkedin żółć", "insta", "spotify", "yt\tkot", "wiki kot", "soundcloud @dj", "pinterest 50%", "netflix kot"]
def site(i=None): return SITES[R.randrange(len(SITES)) if i is None else i]
def entry(**k): n, u = site(); return {"name": n, "url": u, **k}
ENG = ["Google", "DuckDuckGo", "Brave", "Bing"]
def tab(home=False):
    n, u = site(); lazy = R.random() < .2
    return {"title_text": "" if home else R.choice([n, n, ""]), "url": "" if home else u, "pending": u if lazy and not home else "", "home": home, "ws": R.choice(["Główna", "Praca", "Żółta"]), "group": R.choice(["", "", "Zakupy", "Łódź"]),
            "icon": R.choice([None, "#ff8800", "#3355ff"]), "container": R.choice([None, None, "#7aa2ff", "#ff8a8a"]), "asleep": R.random() < .25, "web": None if home or lazy else [n, u]}
def config(i):
    f = {"animations": False}
    if i % 7 == 3: f["suggest_net"] = False
    if i % 7 == 5: f["app_keywords"] = False
    if i % 11 == 10: f["suggest"] = False
    if i % 5 == 4: f["workspaces"] = False
    nt = [0, 6, 30, 1, 13, 4][i % 6]; items = [{"name": site()[0] or "Bez nazwy", "url": site()[1]} for _ in range(nt)]
    tabs = [tab(R.random() < .3) for _ in range(1 + i % 6)]
    return {"settings": {"features": f, "bg": ["stars", "night", "image", "solid"][i % 4], **({"home_list": R.choice(["recent", "closed", "reading", "zły"])} if i % 3 else {})}, "engine": ENG[i % 4], "items": items,
            "history": [entry(t=1700000000 + k) for k in range([0, 5, 40, 200][i % 4])], "recent": [entry() for _ in range([0, 3, 8][i % 3])],
            "closed": [{"id": 100 + k, "title": site()[0], "url": site()[1]} for k in range([0, 2, 10][i % 3])],
            "reading": [{"id": f"id{k}", "url": site()[1], "title": site()[0] or "bez", "t": 1700000000 + R.randrange(9) * 86400, "read": R.random() < .3} for k in range([0, 4, 20][(i + 1) % 3])], "tabs": tabs, "cur": R.randrange(len(tabs))}
def reply(q):
    q = q.strip(); base = [q, q.upper(), q + " pogoda", q + " w butach", "żółty " + q, q + " <b>x</b>", q + " cena", q + " film", q + " ósmy", "dziewiąty"]
    k = R.randrange(12)
    if k == 0: return None
    if k == 1: return {}
    if k == 2: return [q]
    if k == 3: return [q, "tekst"]
    if k == 4: return [q, [1, None, q + " a", ["x"], q + " b", True, q + " c", q + " d"]]
    if k == 5: return [q, []]
    if k == 6: return [q, base[:3], {"google:suggesttype": []}]
    R.shuffle(base); return [q, base]
def q_random():
    n, u = site(); t = R.choice([n, u, n.lower(), n.upper(), u.split("//")[-1]]); a = R.randrange(max(1, len(t))); t = t[a:a + R.randrange(1, 14)]
    return R.choice([t, t, t, R.choice(["yt ", "sp ", "ig ", "wiki ", "rd "]) + t, t + " " + R.choice(WORDS)])
configs = [config(i) for i in range(24)]
cases = [[c, q, reply(q)] for c in range(24) for q in (WORDS if c < 8 else R.sample(WORDS, 25)) + [q_random() for _ in range(30)]]

ICONS = ["plus", "window", "history", "gear", "shield", "moon", "star"]
CMD = ["Nowa karta", "Nowe okno", "Historia", "Ustawienia", "Tryb skupienia – 25 minut", "Żółty motyw", "Ćwiczenia łóżkowe", "Pobrane pliki", "Zakończ Lunę", "Tłumacz stronę", "Kopia zapasowa", "Ściśle tajne", "Karty i grupy", "<b>Html</b>"]
pal = [["cmd", 0, R.choice(ICONS), c, R.choice(["Ctrl+T", "", "Ctrl+Shift+L"]), "polecenie"] for c in CMD * 2] + [["tab", 1, R.choice(ICONS), site()[0] or "x", "karta  ·  onet.pl", site()[1]] for _ in range(9)] \
    + [["tile", 2, "app", site()[0] or "y", "zakładka  ·  pl", site()[1]] for _ in range(30)] + [["hist", 3, "history", site()[0] or site()[1], "historia  ·  a", site()[1]] for _ in range(60)]
PALQ = ["", "k", "ko", "kot", "kotek", "tlumacz", "tłumacz", "lodz", "ŁÓDŹ", "cwicz", "zolty", "nowa karta", "karta nowa", "onet.pl", "http://a b", "https://x", "nie ma", "a.b c", "  ", " karta ", "ctrl", "html", "日本", "STRASSE", "polecenie", "ﬁlm", "é", "."]

def fuzz(n):
    s = [["reset", R.randrange(24)], ["focus", "search"]]
    if R.random() < .5: s += [["mode", R.choice(["recent", "closed", "reading"])]]
    ed = "search"
    for _ in range(n):
        k = R.randrange(30)
        if k < 8: s.append(["ins", ed, R.choice(["k", "o", "t", " ", "ż", "o", "yt ", ".", "kot", "one", "pl", "łó"])])
        elif k < 10: s.append(["key", "main", "Backspace", 0])
        elif k < 15: s.append(["key", "main", R.choice(["Down", "Down", "Up"]), 0])
        elif k == 15: s.append(["key", "main", "Escape", 0])
        elif k < 18: s.append(["key", "main", R.choice(["Return", "Enter"]), R.choice([0, 0, "ctrl", "shift"])])
        elif k < 22: s += [["tick"], ["net", R.choice([-1, -1, -1, -2]), reply("kot")]]
        elif k == 22: s.append(["hidetick"])
        elif k == 23: ed = R.choice(["search", "address"]); s.append(["focus", ed])
        elif k == 24: s.append(["click", "popup", R.randrange(6), R.choice([1, 1, 4, 2])])
        elif k == 25: s.append(["click", "grid", R.randrange(8), R.choice([1, 1, 4])])
        elif k == 26: s.append(["click", "recent", R.randrange(5), 1])
        elif k == 27: s.append(["settle"])
        elif k == 28: s.append(["set", ed, R.choice(["", "kot", "onet.pl", "yt kot", "https://claude.ai/magic-link#x"])])
        else: s.append(["hover", "popup", R.randrange(5)])
    return s
def lists(which, qs):
    s = [["reset", R.randrange(24)], ["open", which]]
    for _ in range(30):
        k = R.randrange(12)
        if k < 5: s.append(["set", which, R.choice(qs)])
        elif k < 9: s.append(["key", which, R.choice(["Down", "Down", "Down", "Up"]), 0])
        elif k == 9: s += [["key", which, R.choice(["Return", "Enter"]), R.choice([0, "ctrl"])], ["wait", 5], ["open", which]]
        elif k == 10: s += [["click", which, R.randrange(5), R.choice([1, 1, 4])], ["wait", 5], ["open", which]]
        else: s += [["key", which, "Escape", 0], ["open", which]]
    return s + [["hide", which]]
seqs = {f"losowe_{i:02}": fuzz(60) for i in range(60)}
for i in range(20): seqs[f"karty_{i:02}"] = lists("ts", ["", "k", "ko", "kot", "ż", "łó", "praca", "Zakupy", "onet", "ekran", "główna", "a b", "nie ma", "pl", "https"]); seqs[f"paleta_{i:02}"] = lists("pal", PALQ)

# kafelki: przeciąganie, menu, dodawanie; stan pliku po każdym kroku
def tiles(c):
    s = [["reset", c], ["size", *R.choice([[1100, 760], [700, 760], [1500, 800]])]]
    for _ in range(12):
        k = R.randrange(8)
        if k < 4: s.append(["drag", R.randrange(14), R.randrange(0, 700), R.randrange(0, 300)])
        elif k < 7: s.append(["menu", R.randrange(14), R.choice([0, 0, 1, 2, -1]), R.choice([["Nowa żółta", "onet.pl"], ["  ", "x"], [None], ["Inna", None], ["Inna", " "], ["Szukaj", "dwa słowa"], ["Skrót", "yt kot"]])])
        else: s.append(["add", R.choice([None, [], [["Nowa", "nowa.pl"], ["Łódź", "https://łódź.pl"]]])])
        s.append(["settle"])
    return s
for i in range(16): seqs[f"kafelki_{i:02}"] = tiles([1, 2, 4, 5, 7, 8][i % 6])
seqs["kafelek_dodaj"] = [["reset", 1], ["addans", [["Z okna", "z.pl"]]], ["click", "grid", 6, 1], ["settle"], ["addans", None], ["click", "grid", 7, 1], ["click", "grid", 7, 4]]
# prawdziwe czasy: 250 ms ciszy przed siecią, 400 ms do schowania pustego okienka, odświeżenie po 120 ms
seqs["czasy"] = [["reset", 1], ["focus", "search"], ["ins", "search", "ko"], ["wait", 120], ["ins", "search", "t"], ["wait", 120], ["wait", 260], ["net", -1, ["kot", ["kot w butach", "kotek"]]], ["set", "search", "qqzz"], ["ins", "search", "x"], ["wait", 150], ["wait", 450],
    ["ins", "search", "y"], ["wait", 400], ["net", 0, ["kot", ["stara odpowiedź"]]], ["net", -1, ["x", ["nowa odpowiedź", "druga"]]], ["focus", "address"], ["changed"], ["wait", 30], ["wait", 200], ["ins", "address", "kot"], ["wait", 60], ["focus", "search"], ["wait", 400]]

# obrazy
sh = []
for i, (w, h) in enumerate([(1100, 760), (640, 560), (1600, 960), (420, 700)]):
    for bg in ("stars", "night", "image", "solid"):
        for c in (0, 1, 2): sh += [["reset", c], ["bg", bg], ["size", w, h], ["shot", f"dom_{w}_{bg}_{[0, 6, 30][c]}", "frame"]]
sh += [["reset", 2], ["size", 1100, 900], ["bg", "stars"]]
for m in ("recent", "closed", "reading"): sh += [["mode", m], ["lista", True], ["shot", f"lista_{m}", "frame"]]
sh += [["reset", 0]]
for m in ("recent", "closed", "reading"): sh += [["mode", m], ["lista", True], ["shot", f"lista_pusta_{m}", "frame"]]
sh += [["lista", False], ["reset", 1], ["priv"], ["shot", "prywatne", "frame"], ["reset", 1], ["hover", "grid", 2], ["shot", "kafelek_nad", "frame"], ["click", "grid", 1, 1], ["shot", "kafelek_klik", "frame"], ["menushot", 2, "menu_kafelka"]]
for i, q in enumerate(["kot", "o", "yt kot", "żół", "pl"]):
    sh += [["reset", 3], ["size", [1100, 640, 1600][i % 3], 760], ["focus", "search"], ["ins", "search", q], ["shot", f"okienko_{i}", "popup"], ["tick"], ["net", -1, [q, [q + " <b>bardzo długa podpowiedź z sieci, która nie zmieści się w okienku podpowiedzi</b> na pewno nie", "żółw", q + " 2"]]], ["shot", f"okienko_{i}_siec", "popup"],
           ["key", "main", "Down", 0], ["key", "main", "Down", 0], ["shot", f"okienko_{i}_wybor", "popup"], ["hover", "popup", 3], ["shot", f"okienko_{i}_nad", "popup"], ["shot", f"dom_wpisane_{i}", "frame"], ["focus", "address"], ["ins", "address", q], ["shot", f"okienko_{i}_adres", "popup"], ["key", "main", "Escape", 0]]
for i, c in enumerate((5, 10, 11, 4)):
    sh += [["reset", c], ["open", "ts"], ["shot", f"karty_{i}", "ts"], ["set", "ts", "o"], ["key", "ts", "Down", 0], ["shot", f"karty_{i}_szukaj", "ts"], ["hover", "ts", 0], ["shot", f"karty_{i}_nad", "ts"], ["set", "ts", "nie ma"], ["shot", f"karty_{i}_brak", "ts"], ["hide", "ts"]]
sh += [["open", "pal"], ["shot", "paleta", "pal"]]
for i, q in enumerate(["kot", "tlumacz", "onet.pl", "karta", "html"]): sh += [["set", "pal", q], ["shot", f"paleta_{i}", "pal"], ["key", "pal", "Down", 0], ["hover", "pal", 0], ["shot", f"paleta_{i}_wybor", "pal"]]
sh += [["hide", "pal"], ["reset", 1], ["find"], ["shot", "znajdz_pusty", "find"], ["ins", "find", "żółw"], ["shot", "znajdz_brak_strony", "find"], ["found", 0, 0], ["shot", "znajdz_brak", "find"], ["found", 3, 12], ["shot", "znajdz_jest", "find"], ["key", "main", "Escape", 0], ["find"], ["key", "main", "Return", "shift"], ["key", "main", "Return", 0]]
seqs["obrazy"] = sh
json.dump({"configs": configs, "cases": cases, "seqs": seqs, "palette": pal}, open(sys.argv[1], "w", encoding="utf-8"), ensure_ascii=False)
print("przypadków:", len(cases), "ciągów:", len(seqs), "kroków:", sum(map(len, seqs.values())))
