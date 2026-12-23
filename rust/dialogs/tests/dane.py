# Tworzy sztuczne dane i kroki testów okien (te same dla luna.py i wersji w Rust).   python dane.py PLIK.json
# {D} – tymczasowy katalog domowy. Odpowiedzi na okienka: ["tak", tekst], ["nie"], ["menu", pozycja] albo lista kroków dla okna Luny.
import json, random, sys
R = random.Random(7); NOW = 1767441845; DAY = 86400
SITES = [("YouTube", "https://www.youtube.com/"), ("Wikipedia, wolna encyklopedia", "https://pl.wikipedia.org/wiki/Żółw"), ("Allegro – zakupy", "https://allegro.pl/listing?string=buty%20zimowe"), ("", "https://bez-tytulu.example.com/a/b/"), ("Kotek <b>pogrubiony</b> & spółka", "https://koty.example/kot"),
    ("Bardzo długi tytuł strony, który na pewno nie zmieści się w jednym wierszu listy ani na kafelku miniatury", "https://dlugi.example.org/" + "x" * 160), ("日本語のページ", "https://ja.wikipedia.org/wiki/日本"), ("Gazeta Łódź", "https://lodz.gazeta.pl/"), ("plik.pdf", "file:///C:/Users/a/plik.pdf"), ("GitHub", "https://github.com/")]
E = lambda i, **k: {"name": SITES[i % 10][0], "url": SITES[i % 10][1] + ("" if i < 10 else f"?n={i}"), **k}
hist = [E(i, t=t) for i, t in enumerate([NOW - 60, NOW - 3600, NOW - DAY, NOW - DAY - 500, NOW - 5 * DAY, NOW - 40 * DAY, NOW - 200 * DAY, NOW - 800 * DAY, 0, NOW - 801 * DAY] )] + [E(i, t=NOW - 900 * DAY - i * 7777) for i in range(10, 60)]
tiles = [{"name": n or "Bez", "url": u} for n, u in SITES[:5]]
bms = [{"title": SITES[i % 10][0], "url": SITES[i % 10][1] + f"?z={i}", "folder": f} for i, f in enumerate(["Luna", "Żółte / Łódki", "", "Luna", "Praca", "Praca", "", "Żółte / Łódki", "Luna"])]
login = lambda o, u, p, **k: {"origin": o, "user": u, "pw": p, "ts": NOW - 99, **k}
vault = {"logins": [login("https://sklep.example", "ala@example.com", "haslo-Ala-1"), login("https://bank.example:8443", "", "zażółć 😀"), login("https://forum.example", "ola", "password", totp="JBSWY3DPEHPK3PXP"), login("https://forum.example", "ala", "password")],
    "never": ["https://a.pl", "https://b.pl"], "ddg": "zeton-sztuczny", "addresses": [{"label": "Dom", "first": "Jan", "last": "Testowy", "street": "Długa 1/2", "postal": "00-001", "city": "Łódź", "country": "Polska"}, {"first": "X"}],
    "cards": [{"number": "4111111111111111", "month": "04", "year": "2029", "name": "Jan Testowy", "label": "Moja żółta karta", "ts": NOW - 9}, {"number": "5555555555554444", "month": "12", "year": "2031", "ts": NOW - 9}, {"number": "378282246310005", "month": "01", "year": "2030", "name": "Ala Łódzka", "obce": [1, {"ż": 2.5}]}],
    "forms": [{"origin": "https://klub.example", "fields": [{"n": "klub", "l": "Nazwa klubu", "v": "Orzeł"}, {"n": "legit", "l": "", "v": "A-77"}, {"n": "x", "l": "Bardzo długa nazwa pola, która na pewno nie zmieści się w jednym wierszu okna szczegółów", "v": "ąę " * 40}], "ts": NOW - 9}, {"origin": "https://duzy.example:8443", "fields": [{"n": f"p{i}", "l": f"Pole {i}", "v": str(i)} for i in range(30)]}],
    "never_fill": ["card https://a.pl"], "z_przyszlosci": {"a": [1, 2.5, None, "ż"]}}
tab = lambda t, u, **k: {"title": t, "url": u, "icon": None, "asleep": False, "pending": False, "split": False, "audible": False, "ws": "Główna", "container": "", "pids": [], **k}
tabs = [tab("", None), tab("Wikipedia", "https://pl.wikipedia.org/", pids=[101], icon="#3355ff"), tab("", "https://bez.example/x", pids=[101, 102], split=True), tab("Muzyka", "https://m.example/", pids=[103], audible=True, ws="Praca", icon="#ff8800"),
    tab("Uśpiona", "https://s.example/", asleep=True, container="k2"), tab("Czeka", None, pending=True, ws="Żółta"), tab("Tło", "https://t.example/", pids=[104], container="k2")]
exc = {"https": {}, "b.example": ["t.example", "a.example"], "a.example": ["x.example"]}; del exc["https"]
sett = {"features": {"animations": False}, "bg": "image", "glass": 120, "dark_except": ["jasna.example", "druga.example"], "shield_allow": ["wolno.example", "żółw.example"], "shield_exc": exc, "translate_target": "de", "sleep_after": 60, "pw_len": 24, "alias_base": "ty@example.com",
    "workspaces": ["Główna", "Praca", "Żółta"], "containers": [{"id": "k1", "name": "Praca", "color": "#7aa2ff"}, {"id": "k2", "name": "Zakupy ąę", "color": "#ff8a8a"}], "adblock_user": "! moje\n||reklamy.example.com^", "shield_total": 12345, "shield_days": {"2025-12-20": 1000, "2025-12-28": 9000, "2026-01-01": 11000}}
perms = [["kamera.example", "MediaVideoCapture", True], ["mapa.example", "Geolocation", False], ["pytam.example", "Notifications", None]]
dl = [["raport żółty.pdf", 2, 0, 0], ["duży.iso", 1, 4 * 2 ** 30, 2 ** 30], ["nieznany.bin", 1, 0, 0], ["bez-rozmiaru.zip", 1, -1, 5000], ["film.mp4", 3, 900, 100], ["przerwany.exe", 4, 10, 1], ["plik.txt", 2, 5, 5]]
dom = {"a.pl": {"doubleclick.net": 9, "zz.example": 2}, "b.pl": {"zz.example": 5, "hotjar.com": 30, "q1.example": 1, "q2.example": 1, "q3.example": 4, "q4.example": 3}}
P0 = {"settings": {"features": {"animations": False}}, "items": [], "recent": [], "history": [], "bookmarks": [], "vault": {"logins": [], "never": [], "ddg": ""}, "tabs": [tabs[0]], "tabs2": [], "cur": 0, "perms": [], "dl": [], "dom": {}, "sync": False, "battery": False, "default": True, "shield": True}
P1 = {"settings": sett, "items": tiles, "recent": tiles[:2], "history": hist, "bookmarks": bms, "vault": vault, "tabs": tabs[:5], "tabs2": tabs[5:], "cur": 1, "perms": perms, "dl": dl, "dom": dom, "sync": True, "battery": True, "default": False, "shield": True, "highlights": {"https://a.pl": [{"t": "Żółte"}]}, "readlater": [{"id": "ab", "url": "https://a.pl", "title": "A"}]}
P2 = json.loads(json.dumps(P1)); P2["shield"] = False; P2["settings"]["features"].update({k: False for k in ("history_thumbs", "adblock", "passwords", "dark_pages", "workspaces", "suggest_net", "webapps", "assistant")}); P2["settings"].update(webapps=[["Messenger", "https://www.messenger.com/"], ["Mój", "https://moj.example/"]], ai_provider="Claude", engine="Google", compact=True, ui_volume=15); P2["vault"]["ddg"] = ""; P2["sync"] = False
P3 = json.loads(json.dumps(P1)); P3["settings"].pop("shield_days"); P3["settings"]["shield_total"] = 0; P3["settings"]["history_grid"] = False; P3["dom"] = {}
S = {}
def click(t, *a, kind="B", n=0): return ["click", kind, t, n, list(a)]
PAGES = ["features", "tabs", "privacy", "passwords", "look", "keys"]
# --- obrazy: ustawienia
for c in range(4):
    s = [["reset", c], ["open", "settings"]]
    for p in PAGES: s += [["page", p], ["shot", f"ust_{c}_{p}"], ["size", 700, 520], ["shot", f"ust_{c}_{p}_male"]] + [x for i, f in enumerate((.25, .5, .75, 1)) for x in (["scroll", f], ["shot", f"ust_{c}_{p}_{i + 1}"])] + [["size", 1000, 720], ["scroll", 1], ["shot", f"ust_{c}_{p}_duze"], ["size", 940, 640], ["scroll", 0]]
    S[f"obrazy_ustawienia_{c}"] = s
s = [["reset", 0], ["open", "settings"], ["page", "features"]]
for i in range(24): s += [["click", "B", "", 2 + i, []], ["shot", f"ust_przelacznik_{i:02}"]] if i % 4 == 0 else [["click", "B", "", 2 + i, []]]
S["przelaczniki"] = s
# --- obrazy: okna
OKNA = ["backup", "bookmarks", "import", "history", "report", "downloads", "tasks", "clear", "keychain", "news", "news0"]
for c in range(4):
    s = [["reset", c]]
    for o in OKNA: s += [["open", o], ["shot", f"okno_{c}_{o}"], ["size", 620, 420], ["shot", f"okno_{c}_{o}_male"], ["size", 1000, 800], ["shot", f"okno_{c}_{o}_duze"], ["close"]]
    S[f"obrazy_okna_{c}"] = s
    s = [["reset", c], ["open", "wizard"]]
    for i in range(8): s += [["shot", f"kreator_{c}_{i}"], ["scroll", 1], ["shot", f"kreator_{c}_{i}_dol"]] + ([click("Dalej")] if i < 7 else [])
    for i in range(7): s += [click("Wstecz")]
    S[f"obrazy_kreator_{c}"] = s + [["shot", f"kreator_{c}_koniec"]]
s = [["reset", 0], ["open", "tour"]]
for i in range(8): s += [x for k in (0, .1, .2, .3, .37, .44, .5, .58, .66, .74, .82, .9, .96, 1) for x in (["prog", k], ["shot", f"przewodnik_{i}_{int(k * 100):03}"])] + [["key", "Right", ""], ["prog", 1]]
S["obrazy_przewodnik"] = s
# --- działanie: przewodnik
S["przewodnik"] = [["reset", 1], ["open", "tour"], click("Dalej"), click("Dalej"), click("Wstecz"), ["key", "Right", ""], ["key", "Left", ""], ["key", "Left", ""], ["key", "Left", ""], click("Pomiń")]
S["przewodnik_koniec"] = [["reset", 0], ["open", "tour"]] + [click("Dalej")] * 7 + [click("Zaczynamy")]
S["przewodnik_kreator"] = [["reset", 0], ["open", "tour"]] + [["key", "Right", ""]] * 7 + [click("Przenieś dane i ustaw Lunę"), ["wait", 30]]
S["przewodnik_esc"] = [["reset", 0], ["open", "tour"], ["key", "Escape", "\x1b"]]
S["animacje"] = [["reset", 0], ["anim_on"], ["open", "tour"], ["anim"], ["wait", 100], ["anim"], ["key", "Escape", "\x1b"], ["anim"], ["open", "tour"], click("Dalej"), ["anim"], click("Pomiń"), ["anim"], ["open", "tour"], ["wait", 1700], ["anim"], ["close"]]
# --- kreator
def losowy(c, seed):
    r = random.Random(seed); s = [["reset", c], ["open", "wizard"], click("Dalej"), click("Dalej")]
    for i in range(2, 7):
        for _ in range(7): s.append(["los", "B", r.randrange(1000), ["Dalej", "Wstecz", "Pomiń przewodnik", "Importuj teraz", "Wybierz plik zakładek…", "Zamknij (Esc)"]])
        if i == 4: s += [["slider", 0, r.randrange(101)]]
        s.append(click("Dalej"))
    return s + [click("Zaczynamy"), ["flush"]]
for i in range(8): S[f"kreator_{i}"] = losowy(i % 4, i)
S["kreator_import"] = [["reset", 1], ["open", "wizard"], click("Dalej"), click("Zakładki"), click("Zakładki"), click("Hasła"), click("Importuj teraz"), ["shot", "kreator_po_imporcie"], click("Wybierz plik zakładek…", ["tak", "{D}/zakladki.html"]), click("Po przewodniku otwórz ustawienia synchronizacji (folder OneDrive / Dysku Google)"), click("Pomiń przewodnik"), ["wait", 30], ["flush"]]
S["kreator_pomin"] = [["reset", 0], ["open", "wizard"], click("Pomiń przewodnik"), ["flush"]]; S["kreator_esc"] = [["reset", 0], ["open", "wizard"], ["key", "Escape", "\x1b"], ["flush"]]
# --- ustawienia
for c in (0, 1):
    for p, omit in (("features", ["Ustaw jako domyślną"]), ("tabs", []), ("look", [])):
        r = random.Random(c); s = [["reset", c], ["open", "settings"], ["page", p]]
        for _ in range(14): s.append(["los", "B", r.randrange(1000), omit + ["CLOSE"]])
        for k in range(2): s += [["combo", 0, r.randrange(5)], ["slider", 0, 60 + r.randrange(170)]]
        S[f"ust_{p}_{c}"] = s + [["shot", f"ust_po_{p}_{c}"], ["flush"]]
if "--nowe" in sys.argv:   # tylko wersja w Rust: wyszukiwarka ustawień i animacje okien
    S["nowe_szukaj"] = [["reset", 1], ["open", "settings"], ["szukaj", "anim", 600], ["shot", "szukaj_anim"], ["szukaj", "zolw nic takiego", 100], ["shot", "szukaj_brak"], ["szukaj", "przegladarki", 60], ["szukaj", "polaczen", 60], ["szukaj", "Ctrl+T", 60], ["szukaj", "karty usypiaj", 60], ["szukaj", "generator", 60], ["key", "Return"], ["wait", 120], ["shot", "szukaj_otwarte"], ["wait", 1500], ["shot", "szukaj_po"]]
    S["nowe_ruch"] = [["reset", 1], ["ruch"]]
S["ust_wyglad"] = [["reset", 1], ["open", "settings"], ["page", "look"], click("Usuń zaznaczoną (ciemny tryb wróci)"), ["row", 1, 1], click("Usuń zaznaczoną (ciemny tryb wróci)"), ["row", 1, 0], click("Usuń zaznaczoną (ciemny tryb wróci)"), ["shot", "ust_wyglad_puste"], ["flush"]]
S["ust_prywatnosc"] = [["reset", 1], ["open", "settings"], ["page", "privacy"], ["scroll", 1], click("Usuń zaznaczoną (włącz blokadę)"), ["row", 1, 0], click("Usuń zaznaczoną (włącz blokadę)"), click("Usuń zaznaczony wyjątek (blokuj znowu)"), ["row", 2, 1], click("Usuń zaznaczony wyjątek (blokuj znowu)"),
    click("Usuń zaznaczone (strona zapyta ponownie)"), ["row", 3, 0], click("Usuń zaznaczone (strona zapyta ponownie)"), ["row", 3, 0], click("Usuń zaznaczone (strona zapyta ponownie)"), ["row", 3, 0], click("Usuń zaznaczone (strona zapyta ponownie)"), ["shot", "ust_prywatnosc_po"],
    click("Zmień nazwę…"), click("Usuń"), ["row", 4, 1], click("Zmień nazwę…", ["nie"]), ["row", 4, 1], click("Zmień nazwę…", ["tak", "   "]), click("Zmień nazwę…", ["tak", " Żółty "]), ["row", 4, 1], click("Usuń", ["nie"]), click("Usuń", ["tak", ""]), click("Nowy kontener…"), ["shot", "ust_kontenery_po"], ["sig"], ["flush"]]
S["ust_hasla"] = [["reset", 1], ["open", "settings"], ["page", "passwords"], ["type", "E", 0, "forum"], ["shot", "hasla_szukaj"], ["row", 1, 1], ["shot", "hasla_ukryte"], click("Pokaż"), ["shot", "hasla_pokazane"], click("Kopiuj hasło"), ["clip"], click("Kopiuj login"), ["clip"], ["set", "E", 0, ""], ["row", 1, 0], click("Usuń", ["nie"]), click("Usuń", ["tak", ""]),
    ["row", 1, 0], click("Klucz 2FA…", ["nie"]), ["row", 1, 0], click("Klucz 2FA…", ["tak", "to nie klucz!"], ["tak", ""]), ["row", 1, 0], click("Klucz 2FA…", ["tak", "JBSWY3DPEHPK3PXP"], ["tak", ""]), ["row", 1, 1], click("Klucz 2FA…", ["tak", ""]), click("Wyczyść listę „Nigdy” (2)"), ["combo", 0, 4], click("Nowe"), click("Kopiuj"), ["clip"],
    click("Rozłącz DuckDuckGo"), click("Połącz DuckDuckGo"), ["set", "E", 2, " nowy@example.com "], ["key", "Tab", "\t"], ["flush"]]
S["ust_hasla_bez_zaznaczenia"] = [["reset", 1], ["open", "settings"], ["page", "passwords"]] + [click(t) for t in ("Pokaż", "Kopiuj hasło", "Kopiuj login", "Klucz 2FA…", "Usuń")] + [click("Usuń", n=1), click("Edytuj"), ["flush"]]
S["ust_ddg"] = [["reset", 0], ["open", "settings"], ["page", "passwords"], click("Połącz DuckDuckGo"), ["flush"]]
S["ust_wycieki"] = [["reset", 1], ["open", "settings"], ["page", "passwords"], ["http", "blad"], click("Sprawdź wycieki haseł"), ["http", "czysto"], click("Sprawdź wycieki haseł"), ["http", "wyciek"], click("Sprawdź wycieki haseł"), ["shot", "hasla_wycieki"], ["reset", 0], ["open", "settings"], ["page", "passwords"], click("Sprawdź wycieki haseł"), ["shot", "hasla_wycieki_brak"]]
ADR = [["shot", "adres_nowy"], ["type", "E", 0, "Praca"], ["type", "E", 1, " Ala "], ["type", "E", 3, "Żółta 5"], click("Zapisz")]
S["ust_adresy"] = [["reset", 1], ["open", "settings"], ["page", "passwords"], ["scroll", 1], click("Dodaj adres", ADR), click("Dodaj adres", [["type", "E", 0, "Nie"], click("Anuluj")]), ["row", 2, 0], click("Edytuj", [["shot", "adres_edycja"], ["set", "E", 0, "Dom 2"], click("Zapisz")]), ["row", 2, 1], click("Usuń", n=1), ["shot", "adresy_po"], click("Importuj hasła, zakładki i historię z innej przeglądarki…", [click("Zamknij")]), ["flush"]]
# --- kopia zapasowa
BK, RS = "Utwórz kopię…", "Przywróć z kopii…"
S["kopia"] = [["reset", 1], ["open", "backup"], click(BK, ["nie"]), click(BK, ["tak", "{D}/a.lunabak"], ["nie"]), click(BK, ["tak", "{D}/a.lunabak"], ["tak", "krótkie"], ["tak", ""]), click(BK, ["tak", "{D}/a.lunabak"], ["tak", "haslo-testowe"], ["nie"]), click(BK, ["tak", "{D}/a.lunabak"], ["tak", "haslo-testowe"], ["tak", "inne-haslo"], ["tak", ""]),
    ["exists", "a.lunabak"], click(BK, ["tak", "{D}/katalog-ktorego-nie-ma/a.lunabak"], ["tak", ""], ["nie"]), click(BK, ["tak", "{D}/a.lunabak"], ["tak", "haslo-testowe"], ["tak", "haslo-testowe"]), ["dec", "a.lunabak", "haslo-testowe"], ["notice", "Pokaż w folderze"], ["flush"]]
S["kopia_przywroc"] = [["reset", 0], ["open", "backup"], click(RS, ["nie"]), click(RS, ["tak", "{D}/kopia.lunabak"], ["nie"]), click(RS, ["tak", "{D}/kopia.lunabak"], ["tak", "krótkie"], ["tak", ""]), click(RS, ["tak", "{D}/kopia.lunabak"], ["tak", "zle-haslo-xx"], ["tak", ""]), click(RS, ["tak", "{D}/zakladki.html"], ["tak", "haslo-testowe"], ["tak", ""]),
    click(RS, ["tak", "{D}/kopia.lunabak"], ["tak", "haslo-testowe"], ["nie"]), ["files"], click(RS, ["tak", "{D}/kopia.lunabak"], ["tak", "haslo-testowe"], ["tak", ""]), ["flush"]]
# --- zakładki
ZN = "Szukaj w zakładkach…"
S["zakladki"] = [["reset", 1], ["open", "bookmarks"], ["type", "E", 0, "lodki"], ["shot", "zakladki_szukaj"], ["set", "E", 0, "nie ma takiej"], ["shot", "zakladki_brak"], ["set", "E", 0, ""], ["row", 0, 1], click("Usuń", [["shot", "pytanie_kafelki"], click("Anuluj")]), click("Usuń", [click("Usuń")]), ["row", 0, 7], ["row", 0, 8, "ctrl"], ["shot", "zakladki_zaznaczone"], click("Usuń"),
    ["row", 0, 1], ["row", 0, 7, "ctrl"], click("Usuń", [["key", "Escape", "\x1b"]]), ["key", "Delete", "\x7f"], ["ctx", 0, 3, [["menu", "Kopiuj link"]]], ["clip"], ["ctx", 0, 3, [["menu", "Kod QR (otwórz na telefonie)"]]], ["ctx", 0, 0, []], ["ctx", 0, 6, [["menu", "Usuń"]]], ["ctx", 0, 3, [["nie"]]], click("Synchronizuj teraz"), ["row", 0, 2], ["row", 0, 3, "ctrl"], click("Otwórz"), ["flush"]]
S["zakladki_otworz"] = [["reset", 1], ["open", "bookmarks"], click("Otwórz"), click("Usuń"), ["dbl", 0, 2], ["open", "bookmarks"], ["row", 0, 0], ["key", "Return", "\r"], ["open", "bookmarks"], ["ctx", 0, 3, [["menu", "Otwórz w nowej karcie"]]], ["reset", 0], ["open", "bookmarks"], click("Włącz synchronizację…")]
S["zakladki_plik"] = [["reset", 1], ["open", "bookmarks"], click("Eksportuj plik…", ["nie"]), click("Eksportuj plik…", ["tak", "{D}/eksport.html"]), ["read", "eksport.html"], ["notice", "Pokaż w folderze"], click("Importuj plik…", ["nie"]), click("Importuj plik…", ["tak", "{D}/zakladki.html"]), ["shot", "zakladki_po_imporcie"], click("Importuj plik…", ["tak", "{D}/zakladki.html"]), ["reset", 0], ["open", "bookmarks"], click("Importuj plik…", ["tak", "{D}/eksport.html"]), ["flush"]]
# --- import
S["import"] = [["reset", 0], ["open", "import"], click("Importuj"), ["shot", "import_wynik"], click("Importuj"), ["combo", 0, 1], click("Hasła"), click("Importuj"), ["shot", "import_wynik2"], click("Zakładki"), click("Historia (ostatnie 1000 stron)"), click("Importuj"), click("Hasła z pliku CSV…", ["nie"]), click("Hasła z pliku CSV…", ["tak", "{D}/hasla.csv"]), ["shot", "import_csv"], click("Hasła z pliku CSV…", ["tak", "{D}/zly.csv"]), click("Zamknij"), ["flush"]]
S["import_do_danych"] = [["reset", 1], ["open", "import"], click("Importuj"), click("Hasła z pliku CSV…", ["tak", "{D}/hasla.csv"]), ["key", "Escape", "\x1b"], ["flush"]]
# --- historia
W = ["wait", 220]
S["historia"] = [["reset", 3], ["open", "history"], ["shot", "historia_lista"], ["type", "E", 0, "WIKI"], W, ["shot", "historia_szukaj"], ["set", "E", 0, " nie ma "], W, ["shot", "historia_brak"], ["set", "E", 0, ""], W, ["row", 0, 1], ["row", 0, 4, "ctrl"], ["shot", "historia_zaznaczone"], click("Usuń zaznaczone"), ["row", 0, 2], ["key", "Delete", "\x7f"],
    ["ctx", 0, 3, [["menu", "Kopiuj link"]]], ["clip"], ["ctx", 0, 3, [["menu", "Usuń z historii"]]], ["ctx", 0, 3, [["nie"]]], ["ctx", 0, 1, [["menu", "Usuń wszystko z pl.wikipedia.org"]]], ["key", "F", "\x06", "ctrl"], click("Wyczyść całą historię…", [["shot", "pytanie_historia"], click("Anuluj")]), click("Miniatury stron / lista"), ["shot", "historia_siatka"], ["row", 0, 2], ["row", 0, 3, "ctrl"], click("Usuń zaznaczone"), ["ctx", 0, 1, [["menu", "Usuń z historii"]]], ["set", "E", 0, "kot"], W,
    click("Wyczyść całą historię…", [click("Wyczyść")]), ["shot", "historia_pusta"], ["flush"]]
S["historia_otworz"] = [["reset", 1], ["open", "history"], click("Otwórz"), ["row", 0, 1], ["row", 0, 2, "ctrl"], click("Otwórz"), ["open", "history"], ["ctx", 0, 2, [["menu", "Otwórz w bieżącej karcie"]]], ["open", "history"], ["ctx", 0, 2, [["menu", "Otwórz w nowej karcie"]]], ["open", "history"], ["row", 0, 3], ["key", "Return", "\r"], ["open", "history"], ["dbl", 0, 1], ["open", "history"], ["key", "Escape", "\x1b"], ["flush"]]
# --- pobrane, zadania, dane, raport
S["pobrane"] = [["reset", 1], ["open", "downloads"]] + [x for i in range(7) for x in (["row", 0, i], click("Otwórz plik"), click("Pokaż w folderze"), click("Anuluj pobieranie"))] + [["dbl", 0, 0], ["dbl", 0, 1], click("Otwórz folder Pobrane"), ["dl", [["nowy.pdf", 1, 1000, 333]]], ["shot", "pobrane_postep"], ["dl", [["nowy.pdf", 2, 1000, 1000]]], ["shot", "pobrane_gotowe"], ["dl", []], ["shot", "pobrane_puste"], click("Pokaż w folderze"), ["close"], ["dl", dl]]
S["zadania"] = [["reset", 1], ["open", "tasks"]] + [x for i in range(8) for x in (["trow", 0, i], ["shot", f"zadania_{i}"], click("Uśpij"), click("Przejdź do karty"))] + [["trow", 0, 2], click("Zamknij kartę"), ["wait", 400], ["trow", 0, 5], click("Zamknij kartę"), ["wait", 400], ["trow", 0, 0], click("Zamknij kartę"), ["trow", 0, 3], ["wait", 2200], ["close"]]
S["usun_dane"] = [["reset", 1], ["open", "clear"], click("Anuluj"), ["files"], ["open", "clear"], ["key", "Escape", "\x1b"], ["open", "clear"], click("Usuń dane"), ["flush"], ["reset", 1], ["open", "clear"], click("Historia przeglądania"), click("Ciasteczka i dane stron"), click("Obrazy i pliki w pamięci podręcznej"), click("Zapisane hasła"), click("Karty, adresy i formularze"), ["shot", "usun_dane_zaznaczone"], click("Usuń dane"), ["flush"]]
# --- pęk kluczy
ESC, PK = ["key", "Escape", "\x1b"], "Pęk kluczy – wszystkie zapisane dane…"
# wiersze: 0 Hasła, 1–4, 5 Karty, 6–8, 9 Adresy, 10–11, 12 Formularze, 13–14
s = [["reset", 1], ["open", "keychain"]]
for i in (1, 2, 6, 7, 8, 10, 11, 13, 14): s += [["row", 0, i], ["shot", f"pek_wiersz_{i}"], click("Pokaż", [["shot", f"pek_wpis_{i}"], click("Pokaż"), ["shot", f"pek_wpis_{i}_pokazany"], ["size", 440, 400], ["scroll", 1], ["shot", f"pek_wpis_{i}_maly"], ESC])]
S["pek_obrazy"] = s + [click("Dodaj kartę", [["shot", "pek_nowa_karta"], click("Zapisz"), ["shot", "pek_nowa_karta_blad"], ESC]), click("Dodaj adres", [["shot", "pek_nowy_adres"], click("Zapisz"), ["shot", "pek_nowy_adres_blad"], ESC])]
s = [["reset", 1], ["open", "keychain"]]
for i in range(5): s += [["combo", 0, i], ["shot", f"pek_rodzaj_{i}"]]
for i, q in enumerate(("polna", "DŁUGA", " visa ", "Żółta", "orzeł", "klub", "łódź", "nie ma", "1111", "4111111111111111")): s += [["combo", 0, 0], ["set", "E", 0, q], ["shot", f"pek_szukaj_{i}"]]
S["pek_szukaj"] = s + [["combo", 0, 1], ["shot", "pek_szukaj_brak"], ["key", "F", "\x06", "ctrl"]]
KA = lambda *k: click("Dodaj kartę", [*k])
S["pek_karty"] = [["reset", 1], ["open", "keychain"], KA(["set", "E", 0, " Nowa "], ["set", "E", 1, "4111 1111-1111 1112"], ["set", "E", 2, "13/30"], click("Zapisz"), ["set", "E", 2, "5/30"], click("Zapisz"), ["shot", "pek_zly_numer"], ["set", "E", 1, "4242 4242-4242 4242"], ["set", "E", 3, " Ola "], click("Zapisz")),
    KA(["set", "E", 1, "4242424242424242"], click("Anuluj")), KA(["set", "E", 1, "٤242424242424242"], ["set", "E", 2, "05/2030"], click("Zapisz"), ["set", "E", 1, "4242424242424242"], ["set", "E", 2, "05/2030/1"], click("Zapisz"), ["set", "E", 2, "05 - 2030"], click("Zapisz")), ["shot", "pek_po_dodaniu"],
    ["row", 0, 6], click("Pokaż", [click("Kopiuj", n=1), ["clip"], click("Kopiuj", n=0), ["clip"], click("Pokaż"), click("Ukryj"), ["set", "E", 0, "Inna"], ["set", "E", 2, "06/31"], click("Zapisz")]), ["row", 0, 6], click("Pokaż", [click("Zapisz")]), ["row", 0, 8], click("Pokaż", [["set", "E", 3, "Zmieniona"], click("Zapisz")]), ["dbl", 0, 7], ["files"]]
S["pek_wpisy"] = [["reset", 1], ["open", "keychain"], ["row", 0, 1], click("Pokaż", [["set", "E", 2, " nowe hasło "], click("Kopiuj", n=2), ["clip"], click("Zapisz")]), ["row", 0, 2], click("Pokaż", [click("Zapisz")]), ["row", 0, 11], click("Pokaż", [["set", "E", 4, "Lipowa 5"], click("Zapisz")]), ["row", 0, 10], click("Pokaż", [click("Zapisz")]),
    click("Dodaj adres", [["set", "E", 0, "sama nazwa"], click("Zapisz"), ["set", "E", 1, " Żaneta "], click("Zapisz")]), ["row", 0, 14], click("Pokaż", [["set", "E", 1, "B-88 "], ["shot", "pek_formularz_zmiana"], click("Zapisz")]), ["row", 0, 15], click("Pokaż", [["set", "E", 0, "0"], click("Zapisz")]), ["shot", "pek_wpisy_po"], ["files"]]
S["pek_usun"] = [["reset", 1], ["open", "keychain"], click("Usuń zaznaczone"), ["row", 0, 0], click("Usuń zaznaczone"), click("Pokaż"), ["row", 0, 3], ["row", 0, 6, "ctrl"], ["row", 0, 10, "ctrl"], ["row", 0, 13, "ctrl"], click("Usuń zaznaczone", [["shot", "pek_pytanie"], click("Anuluj")]), click("Usuń zaznaczone", [click("Usuń")]), ["shot", "pek_po_usunieciu"], ["row", 0, 1], ["key", "Delete", "\x7f"], ["files"],
    ["reset", 0], ["open", "keychain"], ["shot", "pek_pusty"], click("Pokaż"), click("Usuń zaznaczone"), KA(["set", "E", 1, "4242424242424242"], ["set", "E", 2, "05/30"], click("Zapisz")), ["shot", "pek_jedna"], ["files"]]
S["pek_z_ustawien"] = [["reset", 1], ["open", "settings"], ["page", "passwords"], click(PK, [["shot", "pek_z_ustawien"], ["row", 0, 1], click("Usuń zaznaczone", [click("Usuń")]), ESC]), ["shot", "ust_hasla_po_peku"], ["flush"]]
S["pek_adresy_w_ustawieniach"] = [["reset", 1], ["open", "settings"], ["page", "passwords"], click(PK, [["row", 0, 10], click("Usuń zaznaczone", [click("Usuń")]), ESC]), ["files"]]
S["raport"] = [["reset", c] if k == 0 else ["open", "report"] if k == 1 else click("Zamknij") for c in range(4) for k in range(3)] + [["open", "news"], click("Świetnie")]
S["profile"] = [["icons"]]
S["zz_filtry"] = [["reset", 1], ["open", "settings"], ["page", "privacy"], ["type", "P", 0, "||nowa.example^\n"], click("Zapisz i zastosuj"), ["flush"]]   # ostatni: po 1,5 s zaczyna pobierać listy
json.dump({"cfg": [P0, P1, P2, P3], "seqs": S, "news": "a1\x1f2 stycznia 2026\x1fNowe widgety i żółte łódki\x1fWstęp\n- pierwszy punkt\n  ciąg dalszy\r\n- drugi, bardzo długi punkt, który musi się zawinąć do następnego wiersza, bo okno jest za wąskie na tyle słów naraz\n\nCo-Authored-By: X\n\x1e\nb2\x1f1 stycznia 2026\x1f \x1fnic\x1e\nc3\x1f1 stycznia 2026\x1fBez punktów\x1f  opis\nkoniec opisu\x1e" + "".join(f"\nd{i}\x1f31 grudnia 2025\x1fZmiana {i}\x1f- a\n- b\x1e" for i in range(9))}, open(sys.argv[1], "w", encoding="utf-8"), ensure_ascii=False)
print("ciągów:", len(S), "kroków:", sum(map(len, S.values())), "obrazów:", sum(1 for v in S.values() for x in v if x[0] == "shot"))
