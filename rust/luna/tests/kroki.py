# Scenariusze całego okna.   python kroki.py KATALOG NAZWA [ZIARNO]   → KATALOG/kroki.json i ustawienia początkowe w dom_py, dom_rs
import json, os, random, sys
kat, nazwa = sys.argv[1:3]; Z = int(sys.argv[3]) if len(sys.argv) > 3 else 1
B = "http://127.0.0.1:{P}"; S = lambda t, c="203040", i="cc4444", **k: f"{B}/s?t={t}&c={c}" + (f"&i={i}" if i else "") + "".join(f"&{a}={b}" for a, b in k.items())
U = {"look_stars": True, "bg": "stars", "tour_seen": True, "onboarded": True, "default_asked": True, "install_never": True, "features": {"updates": False, "auto_update": False, "spellcheck": False, "suggest_net": False, "ui_sounds": False, "translate_offer": False}, "containers": [{"id": "k1", "name": "Praca", "color": "#4aa3ff"}, {"id": "k2", "name": "Bank", "color": "#55cc77"}], "workspaces": ["Główna", "Praca", "Hobby"]}
KAFELKI = [{"name": "Alfa", "url": "http://127.0.0.1:1/a"}, {"name": "Beta", "url": "http://localhost:1/b"}]
def odp(*a, **k): return {"odp": [list(x) for x in a], **k}
strony = [["nowa", S("Pierwsza"), {}], ["nowa", S("Druga", "402020", "44cc44"), {"container": "k1"}], ["nowa", S("Trzecia", "204020", ""), {}]]
K = {}
K["start"] = [["skroty"], ["paleta_lista"], ["czekaj", 10]]
K["menu"] = [["guzik", "Menu Luny"], *strony, ["guzik", "Menu Luny"], ["guzik", "Blokada"], ["guzik", "Hasła"], ["menu_karty", 1], ["menu_karty", 2], ["menu_plus", odp(["wybierz", "Praca"])], ["menu_plus", odp(["wybierz", "Nowy kontener"], ["wpisz", "Szkoła"], ["guzik", "OK"], ["zamknij"])],
    ["guzik", "Menu Luny", odp(["wybierz", "Historia"])], ["guzik", "Menu Luny", odp(["wybierz", "Zakładki", "Menedżer"])], ["guzik", "Menu Luny", odp(["wybierz", "Narzędzia"])], ["guzik", "Menu Luny", odp(["wybierz", "Pomoc", "O programie"])], ["guzik", "Menu Luny", odp(["wybierz", "Ustawienia"])],
    ["karta", 2], ["menu_strony", {}], ["menu_strony", {"link": "https://example.com/?utm_source=x&a=1"}], ["menu_strony", {"sel": "zaznaczony tekst dłuższy niż dwadzieścia osiem znaków"}], ["menu_strony", {"edit": True, "miss": "blad", "sugg": ["błąd", "bład"]}], ["menu_strony", {"edit": True, "miss": "zzz"}],
    ["menu_strony", {"image": True, "media_url": "https://example.com/a.png"}], ["menu_strony", {"image": True, "media_url": "data:image/png;base64,AAAA"}], ["menu_strony", {"video": True}], ["menu_strony", {"sel": "abc", "link": "https://example.com/"}, "h1"],
    ["guzik", "Podziel ekran"], ["guzik", "Podziel ekran"], ["guzik", "Podziel ekran"], ["guzik", "Zakończ podział"], ["guzik", "Karty i grupy"], ["guzik", "Menu Luny"]]
K["wyglad"] = [["skrot", "Ctrl+K"], ["skrot", "Ctrl+K"], *strony, ["skrot", "Ctrl+Shift+A"], ["skrot", "Ctrl+Shift+Space"], ["guzik", "Widgety"], ["guzik", "Widgety"], ["skrot", "Ctrl+J"], ["skrot", "Ctrl+J"], ["skrot", "Ctrl+Shift+K"], ["skrot", "Ctrl+Shift+K"],
    ["funkcja", "vertical_tabs", True], ["karta", 1], ["funkcja", "vertical_tabs", False], ["skrot", "Ctrl+Shift+F"], ["mysz", "pasek", "m", 400, 10], ["skrot", "Ctrl+Shift+F"], ["skrot", "F11"], ["skrot", "F11"], ["skrot", "Ctrl+F"], ["skrot", "Ctrl+="], ["skrot", "Ctrl+="], ["skrot", "Ctrl+0"], ["guzik", "Maksymalizuj"], ["guzik", "Przywróć"], ["rozmiar", 700, 520], ["rozmiar", 1100, 700],
    ["ustawienia", "features"], ["ustawienia", "sync"], ["ustawienia", "devices"], ["ustawienia", "look"], ["ustawienia", "privacy"], ["ustawienia", "passwords"], ["ustawienia", "keys"], ["ustawienia", "tabs"], ["skrot", "Ctrl+Alt+F"], ["skrot", "Ctrl+Alt+F", odp(["zamknij"])], ["funkcja", "shortcuts", False], ["skrot", "Ctrl+T"], ["funkcja", "shortcuts", True], ["funkcja", "assistant", False], ["funkcja", "webapps", False], ["funkcja", "workspaces", False], ["guzik", "Ekran główny"], ["guzik", "Dalej"]]
K["prywatne"] = [["nowa", S("Zwykła"), {}], ["skrot", "Ctrl+Shift+N"], ["przelacz_okno", 1], ["nowa", S("Tajna", "301030"), {}], ["guzik", "Menu Luny"], ["menu_karty", 1], ["guzik", "Hasła"], ["skrot", "Ctrl+K"], ["zamknij", 1], ["skrot", "Ctrl+Shift+T"], ["przelacz_okno", 0], ["skrot", "Ctrl+N"], ["przelacz_okno", 2], ["zamknij_okno"], ["przelacz_okno", 1], ["zamknij_okno"], ["czekaj", 100]]
K["karty"] = [*strony, ["przypnij", 1, True], ["uspij", 1], ["karta", 1], ["zamknij", 2], ["skrot", "Ctrl+Shift+T"], ["przesun", 0, 3], ["skrot", "Ctrl+Tab"], ["skrot", "Ctrl+Shift+Tab"], ["przestrzen", "Praca"], ["nowa", S("W pracy"), {}], ["przestrzen", "Główna"], ["na_przestrzen", 1, odp(["wybierz", "Hobby"])], ["upusc", 0, 1, 1, False], ["upusc", 0, 2, 0, True], ["na_logo", 1, odp(["wybierz", "Za godzinę"])], ["skrot", "Ctrl+Shift+G", odp(["wpisz", "Grupa A"], ["guzik", "OK"], ["guzik", "Utwórz"])], ["menu_karty", 1],
    ["wyciagnij", 0], ["menu_karty", 0], ["skrot", "Ctrl+W"], ["skrot", "Ctrl+W"], ["skrot", "Ctrl+Shift+T"], ["guzik", "Ekran główny"], ["guzik", "Dalej"], ["skrot", "Ctrl+D", odp(["guzik", "OK"])], ["adres", S("Wpisana")], ["guzik", "Wstecz"], ["guzik", "Dalej"], ["skrot", "F5"], ["skrot", "Ctrl+U"], ["skrot", "Ctrl+Shift+D"], ["skrot", "Ctrl+H"], ["skrot", "Ctrl+Shift+B"], ["skrot", "Ctrl+Shift+Y"], ["skrot", "Ctrl+Shift+Del"], ["skrot", "Ctrl+Shift+E"]]
K["strona"] = [["nowa", B + "/art?t=Artykuł&c=202020", {}], ["skrot", "F9"], ["skrot", "F9"], ["nowa", B + "/login?t=Logowanie", {}], ["guzik", "Hasła", odp(["wybierz", "Wygeneruj"])], ["guzik", "Hasła", odp(["wybierz", "Wstaw alias"], ["wpisz", "ala@example.com"], ["guzik", "OK"])], ["guzik", "Hasła", odp(["wybierz", "Pęk kluczy"])], ["guzik", "Blokada", odp(["wybierz", "Blokuj na"])], ["guzik", "Blokada"], ["skrot", "Ctrl+Shift+S"], ["skrot", "Ctrl+Shift+P"], ["ai", "compare", ""], ["skrot", "Ctrl+Shift+O"], ["skrot", "Ctrl+Shift+O"], ["paleta", "alfa"], ["link", S("Z linku"), "k2"], ["guzik", "Menu Luny", odp(["wybierz", "Narzędzia", "Menedżer zadań"])]]
def losowe(n=70):
    r = random.Random(Z); k = [*strony]; ile = 4; lit = "ABCDEFGH"
    for i in range(n):
        j = r.randrange(ile); x = r.choice(["nowa", "nowa", "karta", "karta", "zamknij", "wroc", "przesun", "przypnij", "uspij", "ws", "split", "upusc", "z_boku", "adres", "skrot", "home", "vt", "compact", "side", "tabs", "na_ws"])
        if x == "nowa" and ile < 9: o = r.choice([{}, {}, {"container": "k1"}, {"container": "k2"}, {"group": "G1"}, {"activate": False}]); k.append(["nowa", r.choice([S(f"L{i}", r.choice(["203040", "402020"]), r.choice(["cc4444", ""])), ""]), o]); ile += 1
        elif x == "karta": k.append(["karta", j])
        elif x == "zamknij" and ile > 2: k.append(["zamknij", j]); ile -= 1
        elif x == "wroc": k.append(["skrot", "Ctrl+Shift+T"])
        elif x == "przesun": k.append(["przesun", j, r.randrange(ile)])
        elif x == "przypnij": k.append(["przypnij", j, r.random() < .6])
        elif x == "uspij": k.append(["uspij", j])
        elif x == "ws": k.append(["przestrzen", r.choice(["Główna", "Praca", "Hobby"])])
        elif x == "split": k.append(["skrot", "Ctrl+\\"])
        elif x == "upusc" and ile > 2: k.append(["upusc", j, (j + 1) % ile, r.randrange(3), r.random() < .3])
        elif x == "adres": k.append(["adres", S(f"A{i}")])
        elif x == "skrot": k.append(["skrot", r.choice(["Ctrl+Tab", "Ctrl+Shift+Tab", "F5", "Ctrl+=", "Ctrl+0", "Ctrl+F", "Ctrl+W"])])
        elif x == "home": k.append(["guzik", r.choice(["Ekran główny", "Dalej", "Wstecz"])])
        elif x == "vt": k.append(["funkcja", "vertical_tabs", r.random() < .5])
        elif x == "compact": k.append(["skrot", "Ctrl+Shift+F"])
        elif x == "side": k.append(["guzik", "Widgety"])
        elif x == "na_ws": k.append(["na_przestrzen", j, {"odp": [["wybierz", r.choice(["Praca", "Hobby", "Główna"])]]}])
    return k
K["zrodlo"] = [["nowa", S("Wpisana"), {}], ["skrot", "Ctrl+U"], ["czekaj", 1500], ["adres", S("Inna", "402020")], ["czekaj", 1500], ["skrot", "Ctrl+Shift+D"], ["skrot", "Ctrl+Shift+D"]]
wpis = lambda d: "".join(f"{{const e=document.querySelector('[name={k}]');e.focus();e.value='{v}';e.dispatchEvent(new Event('input',{{bubbles:true}}));e.dispatchEvent(new Event('change',{{bubbles:true}}));}}" for k, v in d.items()) + "document.querySelector('button').click()"
K["sejf"] = [["nowa", B + "/login?t=Logowanie", {}], ["js", wpis({"login": "ala", "haslo": "Testowe-1"})], ["czekaj", 600], ["guzik", "Zapisz"], ["adres", B + "/login?t=Logowanie"], ["czekaj", 600], ["guzik", "Hasła"], ["adres", B + "/karta?t=Kasa"], ["formularz", {"k": "card", "number": "4242424242424242", "month": "12", "year": "30", "name": "Ala Testowa"}], ["czekaj", 300], ["guzik", "Zapisz"], ["formularz", {"k": "addr", "full": "Ala Testowa", "street": "Polna 1", "city": "Kraków", "zip": "30-001"}], ["czekaj", 900], ["guzik", "Zapisz"],
    ["adres", B + "/karta?t=Kasa"], ["czekaj", 600], ["guzik", "Hasła"], ["guzik", "Hasła", odp(["wybierz", "Wypełnij kartę"])], ["menu_strony", {"edit": True}], ["guzik", "Hasła", odp(["wybierz", "Pęk kluczy"])], ["paleta_lista"]]
K["sesja1"] = [*strony, ["przypnij", 1, True], ["uspij", 1], ["przestrzen", "Praca"], ["nowa", S("W pracy"), {}], ["upusc", 4, 3, 1, False]]
K["sesja2"] = [["karta", 1], ["czekaj", 900], ["karta", 0]]
k = losowe() if nazwa == "losowe" else K[nazwa]
json.dump({"kroki": k, "koniec": "awaria" if nazwa == "sesja1" and Z == 2 else ""}, open(os.path.join(kat, "kroki.json"), "w", encoding="utf-8"), ensure_ascii=False)
if nazwa in ("sejf", "menu", "paski"): U.update(look_film=True, toolbar_pins=["home", "shield", "key", "split", "reader", "star", "ai", "apps", "widgets", "gear"])   # wszystkie przyciski na pasku
if nazwa != "sesja2":
    for d in ("dom_py", "dom_rs"):
        h = os.path.join(kat, d); os.makedirs(h, exist_ok=True)
        json.dump(U, open(os.path.join(h, ".luna_ustawienia.json"), "w", encoding="utf-8")); json.dump(KAFELKI, open(os.path.join(h, ".luna.json"), "w", encoding="utf-8"))
        os.makedirs(os.path.join(h, ".luna_ikony"), exist_ok=True)
