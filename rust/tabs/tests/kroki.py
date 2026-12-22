# Kroki testów kart – te same dla luna.py i wersji w Rust.   python kroki.py PLIK.json [losowe N ZIARNO]
import json, random, sys
R = random.Random(int(sys.argv[4]) if len(sys.argv) > 4 else 7); K = []
def k(*a): K.append(list(a))
def s(t, c="222222", **q): return f"http://127.0.0.1:{{P}}/s?t={t}&c={c}" + "".join(f"&{a}={b}" for a, b in q.items())
KOL = ["1c2b4a", "4a1c1c", "1c4a2b", "4a431c", "3a1c4a"]
KON = [{"id": "praca-1", "name": "Praca", "color": "#7aa2ff"}, {"id": "zakupy", "name": "Żółte zakupy", "color": "#ff8a8a"}]
def losowe(n):
    ile = 1; k("nowa", {"aktywna": True})
    for _ in range(n):
        x = R.random(); i = R.randrange(40)
        k("los", R.choice(["nowa", "nowa", "czeka", "idz", "zamknij", "zamknij", "przywroc", "przypnij", "aktywuj", "uspij", "ekran", "przestrzen", "podziel", "podziel", "strona", "przycisk", "przycisk", "przycisk", "naglowek", "wybierz", "adres", "zamien", "koniec", "razem", "tab", "krzyzyk", "przeciagnij", "nastrone", "nawidok", "upusc", "upusc"]), i, R.randrange(40), R.randrange(6), R.random(), R.random())
        if R.random() < .3: k("gotowe")
    k("gotowe"); k("plik")
def staly():
    k("tlo", "stars"); k("obraz", "bar_0", "pasek"); k("rogi_brak"); k("ikony", ["rgb(1,2,3)", "rgba(255,255,255,0.5)", "rgba(0, 0, 0, 0)", "transparent", "rgba(10.5,20.5,30.5,.3)", ""])
    k("kursor"); k("menu", "menu")
    k("nowa", {}); k("obraz", "bar_1", "pasek"); k("obraz", "dom_stars", "okno"); k("tlo", "night"); k("obraz", "dom_night", "okno"); k("tlo", "solid"); k("obraz", "dom_solid", "okno"); k("tlo", "stars")
    k("idz", 0, s("Pierwsza strona", KOL[0], i="ff8800")); k("gotowe"); k("obraz", "strona_stars", "stos"); k("rogi", 0); k("tlo", "solid"); k("obraz", "strona_solid", "stos"); k("tlo", "stars")
    for i in range(6): k("nowa", {"aktywna": i == 3, "grupa": ["", "Projekt", "Projekt", "Żółty", "", "Projekt"][i], "kontener": ["", "praca-1", "", "zakupy", "nieznany", ""][i], "tytul": f"Karta {i} z dłuższym tytułem – ąęł", "czeka": s(f"Karta{i}", KOL[i % 5], h=3000) if i != 3 else ""})
    k("nowa", {"ws": "Praca", "aktywna": False, "tytul": "Inna przestrzeń", "czeka": s("Praca", h=10)}); k("obraz", "bar_8", "pasek"); k("panel", True); k("obraz", "panel", "panel"); k("obraz", "okno_panel", "okno")
    for r, a in ((0, 1), (1, 2), (3, 1), (2, 2), (1, 3), (1, 4), (4, 1), (4, 2)): k("wpanelu", r, a)
    k("gotowe"); k("obraz", "panel_2", "panel"); k("wpaneluprzycisk", 0, 1); k("wpaneluprzycisk", 1, 2); k("wpaneluprzycisk", 1, 1); k("przestrzen", "Praca"); k("panel", True); k("obraz", "panel_ws", "panel"); k("cecha", "workspaces", False); k("panel", True); k("obraz", "panel_bez_ws", "panel"); k("cecha", "workspaces", True); k("przestrzen", "Główna"); k("panel", False)
    k("aktywuj", 0); k("przypnij", 2, True); k("przypnij", 4, True); k("obraz", "bar_przypiete", "pasek"); k("tab", 0, 4); k("tab", 3, 4); k("przypnij", 0, False); k("przypnij", 1, True); k("tab", 2, 1); k("gotowe"); k("krzyzyk", 3); k("obraz", "bar_po", "pasek")
    k("najedz", 0); k("obraz", "podglad", "podgląd"); k("miniatura", 1, "#335577"); k("zjedz"); k("najedz", 1); k("obraz", "podglad_obraz", "podgląd"); k("zjedz"); k("pusto", 1); k("pusto", 4); k("nalogo", 1)
    # przesuwanie karty myszą: w pasku, do skraju i poza pasek
    k("aktywuj", 1); k("ruch", 2, 60, 15, 1); k("ruch", 5, 80, 15, 1); k("ruch", 5, 300, 15, 1); k("czekaj", 400); k("obraz", "bar_przesuwanie", "pasek"); k("ruch", 5, 5000, 15, 1); k("czekaj", 400); k("obraz", "bar_skraj", "pasek"); k("ruch", 3, 5000, 15, 1); k("czekaj", 400); k("obraz", "bar_przesuniete", "pasek")
    k("tab", 1, 1); k("ruch", 2, 100, 15, 1); k("ruch", 5, 130, 15, 1); k("ruch", 5, 130, 80, 1); k("czekaj", 400); k("ruch", 3, 130, 80, 1); k("ruch", 2, 100, 15, 1); k("ruch", 5, 100, -40, 1); k("ruch", 3, 100, -40, 1)
    for n, (i, c, d) in enumerate(((0, "", 1), (1, "#336699", 1), (1, "#336699", 1.5), (0, "", 2))): k("duch", i, c, d, f"duch_{n}")
    k("uspij", 1); k("uspij", 2); k("obraz", "bar_uspione", "pasek"); k("aktywuj", 0); k("gotowe")
    k("cecha", "workspaces", False)
    for _ in range(9): k("zamknij", 0, True)
    # uśpienie i wybudzenie: historia i przewinięcie zostają
    k("aktywuj", 0); k("idz", 0, s("A", KOL[0], h=4000)); k("gotowe"); k("idz", 0, s("B", KOL[1], h=5000)); k("gotowe"); k("przewin", 0, 0, 1234); k("czekaj", 2500); k("nowa", {}); k("idz", 1, s("C", KOL[2])); k("gotowe"); k("uspij", 0); k("aktywuj", 0); k("gotowe"); k("czekaj", 400); k("gdzie", 0); k("wstecz", 0); k("gotowe")
    k("ekran", 0, True); k("ekran", 0, False); k("post", 1, "http://127.0.0.1:{P}/p", "x=1"); k("gotowe"); k("idz", 1, s("C", KOL[2], i="00ff88")); k("gotowe")
    # podział ekranu
    k("aktywuj", 0); k("podziel", 0, "", None); k("obraz", "podzial_pusty", "stos"); k("adres", 0, 1, s("Prawa", KOL[3], h=6000)); k("gotowe"); k("obraz", "podzial_2", "stos"); k("obraz", "okno_podzial", "okno"); k("naglowek", 0, 0); k("naglowek", 0, 1)
    k("przycisk", 0, 0, 2); k("przewin", 0, 1, 1500); k("gdzie", 0); k("przycisk", 0, 1, 2); k("przycisk", 0, 1, 1); k("uchwyt", 0, 60); k("obraz", "podzial_uchwyt", "stos"); k("uchwyt", 0, 0); k("przycisk", 0, 0, 3); k("obraz", "podzial_pion", "stos"); k("przycisk", 0, 1, 0); k("obraz", "podzial_3_pion", "stos"); k("przycisk", 0, 2, 3); k("wybierz", 0, 2, 0); k("gotowe"); k("obraz", "podzial_3", "stos")
    k("przycisk", 0, 1, 1); k("przycisk", 0, 2, 1); k("rozmiar", 1500, 900); k("obraz", "podzial_3_duzy", "stos"); k("rozmiar", 1100, 760); k("nowa", {"aktywna": False}); k("idz", 1, s("Nowa", KOL[4])); k("gotowe"); k("aktywuj", 0)
    k("nakladka", 0, 1); k("nad", 60, .2, .3); k("nad", 61, .5, .5); k("obraz", "nakladka_3", "nakładka"); k("nad", 63, .5, .5); k("gotowe"); k("przycisk", 0, 1, 4); k("gotowe"); k("nakladka", 0, 1); k("obraz", "nakladka_2", "nakładka"); k("nad", 60, .95, .5); k("obraz", "nakladka_dodaj", "nakładka"); k("nad", 61, .1, .5); k("obraz", "nakladka_zastap", "nakładka"); k("obok"); k("nad", 60, .95, .5); k("nad", 63, .95, .5); k("gotowe"); k("przycisk", 0, 2, 5); k("przycisk", 0, 1, 3); k("nakladka", 0, 1); k("nad", 60, .5, .95); k("obraz", "nakladka_pion", "nakładka"); k("schowaj")
    k("przycisk", 0, 0, 5); k("gotowe"); k("nakladka", 0, 0); k("obraz", "nakladka_ta_sama", "nakładka"); k("schowaj"); k("nowa", {"aktywna": False}); k("nakladka", 0, 2); k("obraz", "nakladka_bez_strony", "nakładka"); k("nakladka", 2, 0); k("nakladka", None, 1); k("nakladka", 0, 1); k("obraz", "nakladka_polowy", "nakładka"); k("nad", 60, .1, .1); k("obraz", "nakladka_lewa", "nakładka"); k("nad", 61, .9, .9); k("obraz", "nakladka_prawa", "nakładka"); k("nad", 63, .1, .9); k("gotowe"); k("obraz", "po_upuszczeniu", "stos")
    k("koniec", 0); k("gotowe"); k("rozmiar", 700, 900); k("idz", 1, s("Druga", KOL[4])); k("gotowe"); k("aktywuj", 0); k("nakladka", 0, 1); k("nad", 60, .5, .9); k("obraz", "nakladka_gora_dol", "nakładka"); k("schowaj"); k("podziel", 0, "", None); k("obraz", "podzial_waski", "stos"); k("nastrone", 0, 0, 1); k("gotowe"); k("koniec", 0); k("koniec", 0); k("rozmiar", 1100, 760); k("nawidok", 0, 1); k("gotowe"); k("koniec", 0)
    # zapisany podział, przywrócenie, kontenery
    k("nowa", {"aktywna": False}); k("nowa", {"aktywna": False, "czeka": s("Zapis"), "tytul": "Zapis", "podzial": {"url": s("Zapis2"), "more": [s("Zapis3"), s("Zapis4")], "v": True}}); k("plik"); k("aktywuj", 1); k("aktywuj", 2); k("gotowe"); k("obraz", "przywrocony", "stos"); k("uspij", 2); k("zamknij", 2, True); k("przywroc", None); k("gotowe"); k("koniec", 2); k("koniec", 2); k("gotowe"); k("zamknij", 2, True); k("przywroc", None); k("gotowe"); k("zamknij", 2, True); k("nowa", {"kontener": "praca-1"}); k("idz", 2, s("Kontener")); k("gotowe"); k("aktywuj", 0); k("podziel", 0, "", False); k("wybierz", 0, 1, 0); k("gotowe"); k("koniec", 0)
    k("cecha", "animations", True); k("podziel", 0, s("Ruch"), None); k("czekaj", 700); k("strona", 0, ""); k("czekaj", 700); k("obraz", "po_animacji", "stos"); k("koniec", 0); k("koniec", 0); k("cecha", "animations", False)
    k("nowa", {}); k("idz", 1, s("Gra", a=1)); k("gotowe"); k("dzwiek", 1, True); k("uspij", 1); k("obraz", "bar_dzwiek", "pasek"); k("swobodnie", True); k("idz", 1, "http://127.0.0.1:{P}/wolna?s=1&t=Wolna"); k("czekaj", 200); k("obraz", "bar_wczytywanie", "pasek"); k("swobodnie", False); k("gotowe")
    k("cecha", "tab_preview", False); k("najedz", 0); k("zjedz"); k("cecha", "tab_preview", True)
    k("nowa", {"kontener": "praca-1", "grupa": "Linki"}); k("idz", -1, s("Linki", l=1)); k("gotowe"); k("czekaj", 500); k("klikstrona", -1, 1, False); k("gotowe"); k("aktywuj", -2); k("klikstrona", -2, 4, False); k("klikstrona", -2, 1, True); k("gotowe"); k("zamknij", -1, False); k("zamknij", -1, False)
    k("prywatne", True); k("nowa", {"kontener": "praca-1"}); k("idz", -1, s("Tajna")); k("gotowe"); k("podziel", -1, s("Tajna2"), None); k("gotowe"); k("prywatne", False); k("koniec", -1); k("zamknij", -1, False)
    # panel AI i komunikatory
    k("aktywuj", 0); k("ai", "asystent", True); k("obraz", "asystent_pusty", "asystent"); k("aistan", "asystent", "https://sub.claude.ai/x"); k("aiwybor", "asystent", "Claude"); k("obraz", "asystent", "asystent"); k("aiwybor", "asystent", "ChatGPT"); k("aiwybor", "asystent", "Claude"); k("aistan", "asystent", "https://x.pl"); k("aimenu", "asystent", 0); k("aimenu", "asystent", 5); k("aimenu", "asystent", 6)
    k("aikopiuj"); k("aiotworz", "asystent", "http://127.0.0.1:{P}/s?t=Login"); k("ekran", 0, True); k("ai", "asystent", True); k("obraz", "asystent_dom", "asystent"); k("ekran", 0, False); k("przelacznik", "asystent", 300, 1); k("obraz", "asystent_przelacznik", "asystent")
    k("ai", "komunikatory", True); k("ailista"); k("obraz", "komunikatory", "komunikatory"); k("ainajazd", 1, True); k("ailicznik", 0, 7); k("ailicznik", 2, 250); k("obraz", "komunikatory_licznik", "komunikatory"); k("ainajazd", 1, False); k("aiwiersz", 1); k("obraz", "komunikator", "komunikatory"); k("aistan", "komunikatory", "http://127.0.0.1/"); k("ailista"); k("aimenu", "komunikatory", 0); k("aiwybor", "komunikatory", "Dom"); k("aimenu", "komunikatory", 2); k("aidodaj", ["127.0.0.1:{P}/s?t=(3) Czat", "  Mój czat  "]); k("aidodaj", [s("X"), None]); k("aidodaj", [None]); k("ailista"); k("obraz", "komunikatory_dodany", "komunikatory"); k("aizamknij", "komunikatory", "Mój czat"); k("aiusun", "komunikatory", "Dom"); k("aistan", "komunikatory", "x"); k("przelacznik", "komunikatory", 20, 0); k("zwolnij", "komunikatory"); k("zwolnij", "asystent"); k("ai", "komunikatory", False)
    # okna
    T0 = 1767441845; L = [{"id": f"{'o' if i % 2 else 'n'}{i}", "url": f"https://strona{i}.example.com/a", "title": f"Artykuł {i}: żółć <b>x</b>" if i != 3 else "", "t": T0 - i * 90000, "read": i % 3 == 2} for i in range(9)]
    k("czytaj", L, "czytaj", [[1, 0], [2, 1], [1, 2], [3, 3], [7, 2]]); k("czytaj", [], "czytaj_puste", []); k("dodajdoczytania", 0)
    Z = {f"https://z{i}.example.com/x": [{"id": f"a{i}{j}", "text": "Zakreślony tekst\n" * (1 + 9 * (j == 1)), "color": ["#fff176", "#a5d6a7", "#90caf9"][j % 3], "note": "notatka – ż" if j % 2 else "", "t": T0 + i * 10 + j, "title": f"Strona {i}" if i else ""} for j in range(n)] for i, n in enumerate([1, 3, 5, 12])}
    k("zakreslenia", Z, "zakreslenia", [[1, 1], [0, 1], [0, 0]]); k("zakreslenia", {}, "zakreslenia_puste", [])
    for i in range(38): k("nowa", {"aktywna": False, "tytul": f"Nr {i}", "czeka": s(f"N{i}"), "grupa": ["", "G1", "G2"][i % 3]}); 
    k("obraz", "bar_40", "pasek"); k("panel", True); k("obraz", "panel_40", "panel"); k("aktywuj", 38); k("gotowe"); k("obraz", "bar_40_koniec", "pasek"); k("plik")
K_ = losowe(int(sys.argv[3])) if len(sys.argv) > 3 else staly()
W = [[n, s(n, "102030", i=c)] for n, c in (("WhatsApp", "25d366"), ("Messenger", "0a7cff"), ("Slack", "611f69"), ("Dom", "888888"))]
json.dump({"kroki": K, "kontenery": KON, "okno": [1100, 760], "ai": {n: s(n, "202020") for n in ("ChatGPT", "Claude", "Gemini", "DeepSeek")}, "ustawienia": {"features": {"animations": False, "workspaces": True}, "bg": "stars", "webapps": W, "webapps_known": ["Discord"]}}, open(sys.argv[1], "w", encoding="utf-8"), ensure_ascii=False)
print("kroków", len(K))
