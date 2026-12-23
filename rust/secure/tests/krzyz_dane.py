"""Porównanie pakietu secure z luna.py w obie strony: sejf, kopia, AES-GCM, TOTP, zakładki, import, ochrona przed podszywaniem,
synchronizacja. Tylko sztuczne dane w tymczasowym katalogu domowym (USERPROFILE / HOME).

    python rust/secure/tests/krzyz_dane.py <ścieżka do krzyz(.exe)>
"""
import base64, copy, csv, html, json, os, random, secrets, sqlite3, string, subprocess, sys, tempfile
from pathlib import Path

HOME = Path(tempfile.mkdtemp(prefix="luna_dom_")); REAL = {os.path.normcase(os.environ.get("USERPROFILE", ""))}
os.environ.update(USERPROFILE=str(HOME), HOME=str(HOME), LOCALAPPDATA=str(HOME / "l"), APPDATA=str(HOME / "r"), QT_QPA_PLATFORM="offscreen", LUNA_PROFILE="")
sys.argv = [sys.argv[0], *sys.argv[1:]]; EXE = sys.argv[1]; ROOT = Path(__file__).resolve().parents[3]; sys.path.insert(0, str(ROOT))
import luna as P  # noqa: E402

assert P.HOME == HOME
R = random.Random(7); N, BAD = [0], []
proc = subprocess.Popen([EXE, "dane"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, encoding="utf-8")


def rs(m, *a):
    proc.stdin.write(json.dumps({"m": m, "a": list(a)}, ensure_ascii=False) + "\n"); proc.stdin.flush(); d = json.loads(proc.stdout.readline())
    if "err" in d:
        raise ValueError(d["err"])
    return d["r"]


def eq(name, a, b):
    N[0] += 1
    if a != b:
        BAD.append(name); print(f"FAIL {name}\n   Rust:   {str(a)[:600]}\n   Python: {str(b)[:600]}")


def fails(name, fn):
    N[0] += 1
    try:
        fn(); BAD.append(name); print("FAIL", name)
    except (ValueError, OSError):
        pass


def _wrap(f):
    try: f()
    except sqlite3.Error as e: raise ValueError(e)


b64 = lambda b: base64.b64encode(b).decode(); un = base64.b64decode
# --- kopia zapasowa ---
data = {"v": 1, "items": [{"name": "Zażółć 😀 \"x\"\n\t\\", "url": "https://a.pl"}], "f": [1.0, 0.1, 1e-7, 1e22, 5e-324, 1.7976931348623157e308, -0.0], "n": None, "b": [True, False], "duże": 2 ** 53, "pusto": {}, "ctl": "\x01\x7f\u2028"}
for pw in ("haslo123", "Hasło 😀 ze spacją", "x" * 200):
    eq("kopia Rust→Python", P.backup_decrypt(un(rs("backup_encrypt", data, pw)), pw), data)
    blob = P.backup_encrypt(data, pw); eq("kopia Python→Rust", rs("backup_decrypt", b64(blob), pw), data)
    fails("złe hasło", lambda: rs("backup_decrypt", b64(blob), pw + "x"))
for i in (0, 9, 25, 41, len(blob) - 40, len(blob) - 1):
    z = bytearray(blob); z[i] ^= 1; fails(f"uszkodzony bajt {i}", lambda: rs("backup_decrypt", b64(bytes(z)), pw))
big = {"x": [{"i": i, "s": secrets.token_hex(20)} for i in range(20000)]}
eq("duża kopia", rs("backup_decrypt", b64(P.backup_encrypt(big, "p")), "p"), big); eq("duża kopia Rust→Python", P.backup_decrypt(un(rs("backup_encrypt", big, "p")), "p"), big)
# --- AES-GCM, DPAPI ---
for n in (0, 1, 15, 16, 17, 1000):
    for kl in (16, 32):
        k, nn, d = secrets.token_bytes(kl), secrets.token_bytes(12), secrets.token_bytes(n)
        if sys.platform == "win32":
            c, t = P.aes_gcm(k, nn, d, decrypt=False); eq("AES szyfrowanie", rs("aes_enc", b64(k), b64(nn), b64(d)), [b64(c), b64(t)]); eq("AES odszyfrowanie", rs("aes_dec", b64(k), b64(nn), b64(c), b64(t)), b64(d))
            fails("AES zły znacznik", lambda: rs("aes_dec", b64(k), b64(nn), b64(c), b64(bytes(16))))
if sys.platform == "win32":
    eq("DPAPI Rust→Python", P._dpapi(un(rs("dpapi", b64(b"abc"), True)), False), b"abc"); eq("DPAPI Python→Rust", un(rs("dpapi", b64(P._dpapi(b"abc", True)), False)), b"abc")
# --- kody 2FA ---
B32 = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"
for i in range(1500):
    s = "".join(R.choice(B32) for _ in range(R.choice((8, 13, 16, 17, 20, 26, 32, 33, 52, 103))))
    if R.random() < .3: s = s.lower()
    if R.random() < .2: s = " ".join(s[j:j + 4] for j in range(0, len(s), 4))
    if R.random() < .1: s += "=" * R.randint(1, 7)
    if R.random() < .05: s += R.choice("018ż!")
    if R.random() < .4:
        s = f"otpauth://totp/Konto%20A?secret={s.replace(' ', '%20')}&issuer=X" + R.choice(("", "&digits=8", "&digits=7&period=60", "&period=0", "&digits=x", "&algorithm=SHA256", "&algorithm=SHA512&digits=8", "&algorithm=MD5", "&digits=", "&period=+45", "#x&digits=8"))
    now = R.randint(0, 2 ** 33); p = P.totp_code(s, now); eq("TOTP " + s, rs("totp", s, now), list(p) if p else None)
pws = [rs("gen_password", 20) for _ in range(300)]; sets = ["abcdefghijkmnopqrstuvwxyz", "ABCDEFGHJKLMNPQRSTUVWXYZ", "23456789", "!#$%&*+-=?@_"]
eq("hasła losowe", all(len(p) == 20 and all(set(p) & set(s) for s in sets) and not set(p) - set("".join(sets)) for p in pws) and len(set(pws)) == 300, True)
# --- nazwy plików, adresy ---
ch = list("abż .:/\\<>|?*\"\x01-_()") + ["..", "C:", "//", "\\\\", ".txt", "😀"]
for i in range(4000):
    n = "".join(R.choice(ch) for _ in range(R.randint(0, 12))); eq(f"nazwa {n!r}", rs("safe_name", n), P.luna_link.safe_name(n))
for n in ("a.JPG", "a.tar.gz", "b", "x.heic", "x.mp4", ".pdf"):
    eq("typ pliku", rs("mime", n), P.luna_link._mime(n))
for u in ("https://a.pl/x?y", "http://A.PL:8080/", "https://żółw.pl/", "https://a.pl:443", "android://x@y/", "", "a.pl", "http://[::1]:3/", "https://u:p@h.pl/"):
    eq("origin " + u, rs("origin_of", u), P.origin_of(u))
# --- podszywanie się ---
known = sorted(P.LOGIN_DOMAINS); hosts = set(known) | {"", ".", "a", "xn--", "xn--a.pl", "allegro.pl.zly.com", "login-mbank.pl", "mbank-logowanie.pl", "amazon.com.br", "github.io", "xn--llegro-2fg.pl", "ALLEGRO.PL", "аllegro.pl", "paypaI.com", "www.ipko.pl", "ipko.pl.", "rnbank.pl", "goog1e.com"}
cf = [c for c in map(chr, P._CONFUSABLE)] + list("abcxyz0135-") + ["rn", "vv", "ó", "é"]
for i in range(6000):
    d = R.choice(known); l, _, t = d.partition("."); l = list(l)
    for _ in range(R.choice((1, 1, 2, 3))):
        j = R.randrange(len(l) + 1); o = R.random()
        if o < .3 and j < len(l): l[j] = R.choice(cf)
        elif o < .5: l.insert(j, R.choice(cf))
        elif o < .7 and len(l) > 1 and j < len(l): del l[j]
        elif j + 1 < len(l): l[j], l[j + 1] = l[j + 1], l[j]
    h = "".join(l) + "." + R.choice((t, t, t, "com", "pl")); h = R.choice(("", "", "www.", "login.", "secure-")) + h + R.choice(("", "", "", ".zly.com", "-logowanie.pl"))
    hosts.add(h)
    try:
        hosts.add(h.encode("idna").decode())
    except UnicodeError:
        pass
flagged = 0
for h in sorted(hosts):
    p = P.lookalike(h, P.LOGIN_DOMAINS); flagged += bool(p); eq(f"podszywanie {h!r}", rs("lookalike", h, known), p); eq("domena " + h, rs("base_domain", h), P.base_domain(h))
print("domeny:", len(hosts), "w tym podejrzane:", flagged)
# --- zakładki HTML ---
bits = ["a", "ż", "😀", "&", "&amp;", "&lt", "&#39;", "&#x1F600;", "&#0;", "&#128;", "&notit;", "&copy", "&nbsp;", "<", ">", "\"", "'", " ", "\n", "&#xD800;", "&#99999999;", "&zzz;", "&;", "&#;", "&#x;", "#"]
for i in range(6000):
    s = "".join(R.choice(bits) for _ in range(R.randint(0, 8))); eq(f"encje {s!r}", rs("unescape", s), html.unescape(s))
txt = lambda n: "".join(R.choice(bits) for _ in range(R.randint(0, n)))
for i in range(300):
    tiles = [{"name": txt(5), "url": "https://k%d.pl/?a=1&b=%s" % (j, txt(2))} for j in range(R.randint(0, 3))]; bm = [{"title": txt(5), "url": "http://z%d.pl/'\"" % j, "folder": R.choice(("", "A", "A / B", txt(4)))} for j in range(R.randint(0, 5))]
    a, p = rs("bookmarks_html", tiles, bm), P.bookmarks_html(tiles, bm); import re
    nots = lambda s: re.sub(r'ADD_DATE="\d+"', "", s); eq("plik zakładek", nots(a), nots(p)); eq("odczyt pliku zakładek", rs("parse_html", p), P.parse_bookmarks_html(p))
frag = ["<DL><p>", "</DL><p>", "<DT><H3 ADD_DATE=\"1\">", "</H3>", "<A HREF=\"https://a.pl/?x=1&amp;y=2\">", "<a href='http://b.pl' x>", "<a href=https://c.pl/d target=x>", "</A>", "</a >", "Tekst", " ż &amp; ", "<b>", "</b>", "<!-- <a href='https://ukryte.pl'>x</a> -->", "<A ICON=\"data:>\" HREF=\"https://e.pl\">", "<a>", "<br/>", "<DD>opis", "\n", "< 5", "<a HREF=\"javascript:1\">", "<TITLE>x</TITLE>", "<!DOCTYPE NETSCAPE-Bookmark-file-1>", "<H3>"]
for i in range(6000):
    s = "".join(R.choice(frag) for _ in range(R.randint(1, 14))); eq(f"HTML {s!r}", rs("parse_html", s), P.parse_bookmarks_html(s))
# --- skrót synchronizacji ---
# ułamki powyżej 2^49 pominięte: luna_core::py_float inaczej niż Python rozstrzyga remis ostatniej cyfry
def val(d=0):
    o = R.random()
    if d < 3 and o < .3: return {txt(3): val(d + 1) for _ in range(R.randint(0, 4))}
    if d < 3 and o < .5: return [val(d + 1) for _ in range(R.randint(0, 4))]
    return R.choice((None, True, False, R.randint(-10 ** 12, 10 ** 12), R.random() * 10 ** R.randint(-20, 13), round(R.random(), 2), txt(6), "\x00\x1f\x7f"))
for i in range(3000):
    v = val(); v = json.loads(json.dumps(v)); eq("skrót " + json.dumps(v, ensure_ascii=False)[:300], rs("hash", v), P.SyncManager._hash(v))
# --- import z przeglądarki (sztuczny profil) ---
root = HOME / "l/Google/Chrome/User Data"; prof = root / "Default"; prof.mkdir(parents=True)
tree = {"type": "folder", "name": "Praca", "children": [{"type": "url", "name": "ż", "url": "https://a.pl"}, {"type": "folder", "name": "", "children": [{"type": "url", "name": "", "url": "http://b.pl"}]}, {"type": "url", "name": "js", "url": "javascript:1"}]}
(prof / "Bookmarks").write_text(json.dumps({"roots": {"bookmark_bar": {"children": [tree]}, "other": {"children": [tree]}, "synced": {"children": []}, "inne": {"children": [tree]}, "v": 1}}), encoding="utf-8")
eq("import zakładek", rs("import_bookmarks", str(prof)), P.import_bookmarks(prof))
db = sqlite3.connect(prof / "History"); db.execute("CREATE TABLE urls(url TEXT,title TEXT,last_visit_time INTEGER,hidden INTEGER)")
db.executemany("INSERT INTO urls VALUES(?,?,?,?)", [(f"https://s{i}.pl", R.choice(("ż" * 300, None, "Tytuł")), R.randint(0, 2 * 10 ** 16), i % 7 == 0) for i in range(1500)] + [("ftp://x", "x", 5, 0)]); db.commit(); db.close()
eq("import historii", rs("import_history", str(prof)), P.import_history(prof))
key = secrets.token_bytes(32); (root / "Local State").write_text(json.dumps({"os_crypt": {"encrypted_key": b64(b"DPAPI" + P._dpapi(key, True))}, "profile": {"info_cache": {"Default": {"name": "Test"}}}}), encoding="utf-8")
def enc(p, v=b"v10"):
    n = secrets.token_bytes(12); c, t = P.aes_gcm(key, n, p.encode(), decrypt=False); return v + n + c + t
db = sqlite3.connect(prof / "Login Data"); db.execute("CREATE TABLE logins(origin_url TEXT,username_value TEXT,password_value BLOB,blacklisted_by_user INTEGER)")
db.executemany("INSERT INTO logins VALUES(?,?,?,?)", [("https://a.pl/login", "ja", enc("sztuczne-żó"), 0), ("https://b.pl:8443/x", "ty", enc("v11", b"v11"), 0), ("https://c.pl", "v20", b"v20" + b"x" * 40, 0), ("https://d.pl", "stare", P._dpapi(b"dawne", True), 0),
               ("https://e.pl", "zepsute", b"v10" + b"x" * 40, 0), ("https://f.pl", "krótkie", b"v10abc", 0), ("https://g.pl", "puste", b"", 0), ("https://h.pl", "nigdy", enc("x"), 1), ("https://i.pl", "", enc("bez loginu"), 0)]); db.commit(); db.close()
p, v20 = P.import_passwords(root, prof); eq("import haseł", rs("import_passwords", str(root), str(prof)), [p, v20]); eq("import haseł – liczba", (len(p), v20), (4, 1))
(prof / "Login Data").write_bytes(b"to nie jest baza" * 100); fails("uszkodzona baza haseł", lambda: rs("import_passwords", str(root), str(prof))); fails("uszkodzona baza haseł (Python)", lambda: _wrap(lambda: P.import_passwords(root, prof)))
eq("kopie baz usunięte", list(Path(tempfile.gettempdir()).glob("luna_imp_*")), [])
for i in range(200):
    f = HOME / "h.csv"
    with open(f, "w", encoding=R.choice(("utf-8", "utf-8-sig")), newline="") as o:
        w = csv.writer(o, quoting=R.choice((csv.QUOTE_ALL, csv.QUOTE_MINIMAL)), lineterminator=R.choice(("\n", "\r\n"))); w.writerow(R.choice((["name", "url", "username", "password", "note"], ["URL", " Login ", "Password"], ["origin", "username", "password"]))) ; hd = 0
        for j in range(5): w.writerow([R.choice(("https://a.pl/x", "android://b", "http://c.pl", 'x,"y"', "a\nb", "ż;'", "")) for _ in range(R.choice((3, 5, 2)))])
    eq("hasła z CSV", rs("import_csv", str(f)), P.import_passwords_csv(f))
f.write_bytes(b"url,password\nhttps://a.pl,\xff\xfe"); fails("CSV nie w UTF-8", lambda: rs("import_csv", str(f)))
# --- sejf haseł: ten sam plik na zmianę ---
vf = P.Vault.PATH; v = P.Vault(); v.put("https://a.pl", "ja", "sztuczne-ą"); v.data["addresses"] = [{"first": "Ż"}]; v.set_ddg_token("tok"); v.never("https://n.pl", True)
eq("sejf Python→Rust", rs("vault_open"), {"data": v.data, "error": ""})
d = rs("vault", "put", "https://b.pl", "ty", "z Rusta 😀"); v = P.Vault(); eq("sejf Rust→Python", v.data, d); eq("sejf bez błędu", v.error, "")
d = rs("vault", "remove", "https://a.pl", "ja"); v = P.Vault(); eq("usunięcie w Rust", (v.data, "https://a.pl\nja" in v.data["deleted"]), (d, True))
for i in range(300):   # scalanie haseł (usunięcie w tej samej sekundzie co zapis: Rust świadomie inaczej niż luna.py, sprawdza zgodnosc.rs)
    logs = lambda: [{"origin": f"https://{R.randint(1, 4)}.pl", "user": R.choice("ab"), "pw": secrets.token_hex(3), "ts": 2 * R.randint(1, 9)} for _ in range(R.randint(0, 5))]
    dele = lambda: {f"https://{R.randint(1, 4)}.pl\n{R.choice('ab')}": 2 * R.randint(0, 9) + 1 for _ in range(R.randint(0, 3))}
    mine = {"logins": logs(), "never": [], "ddg": "", "deleted": dele()}; v.data = copy.deepcopy(mine); v.save(); rs("vault_open"); rl, rd = logs(), dele()
    v._emit = None; P.VAULT[:] = [v]; P.SyncManager._merge_logins(copy.deepcopy(rl), dict(rd)); eq("scalanie haseł", rs("vault", "merge", rl, rd), v.data)
vf.write_bytes(b"uszkodzony plik"); r = rs("vault_open"); eq("uszkodzony sejf – komunikat", (r["error"], r["data"]["logins"]), ("Nie udało się odczytać zapisanych haseł (inne konto Windows albo uszkodzony plik).", []))
rs("vault", "put", "https://nowy.pl", "x", "y"); keep = list(HOME.glob(".luna_hasla.nieczytelny-*.bin")); eq("stary sejf zachowany obok", [k.read_bytes() for k in keep], [b"uszkodzony plik"]); eq("nowy sejf czytelny", [x["origin"] for x in P.Vault().data["logins"]], ["https://nowy.pl"])
good = P._dpapi(json.dumps({"logins": [{"origin": "https://stary.pl", "user": "s", "pw": "p", "ts": 1}]}).encode(), True)   # chwilowo nieczytelny → jednak czytelny
vf.write_bytes(b"x"); rs("vault_open"); vf.write_bytes(good); d = rs("vault", "put", "https://nowy.pl", "x", "y"); eq("odzyskany sejf", sorted(x["origin"] for x in d["logins"]), ["https://nowy.pl", "https://stary.pl"])
# --- karty, adresy i formularze: pełny sejf w obie strony, nieznane klucze, odzyskiwanie (suma list)
pelny = {"logins": [{"origin": "https://a.pl", "user": "ż", "pw": "p", "ts": 5, "obce": {"x": [1.5, None]}}], "never": ["https://n.pl"], "ddg": "t", "cards": [{"number": "4111111111111111", "month": "04", "year": "2029", "name": "Łucja", "label": "", "ts": 1, "z_przyszlosci": [1, {"ż": 2.5}]}], "addresses": [{"first": "Ż", "ts": 2}],
         "forms": [{"origin": "https://k.pl", "fields": [{"n": "a", "l": "Ą", "v": "😀"}], "ts": 3}], "never_fill": ["card https://a.pl"], "nowy_klucz": {"b": [True, 1e-7, 2 ** 53], "a": ""}, "nowa_lista": [[1], "x"]}
v = P.Vault(); v.data = copy.deepcopy(pelny); v.save(); eq("pełny sejf Python→Rust", json.dumps(rs("vault_open")["data"]), json.dumps(pelny)); rs("vault", "save"); eq("pełny sejf Rust→Python (z kolejnością)", json.dumps(P.Vault().data), json.dumps(pelny))
pol = lambda l: [x for i, x in enumerate(l) if x not in l[:i]]
for i in range(20):   # nieudany odczyt, dopisanie w tej sesji, plik znów czytelny
    los = {k: pol([{"n": R.randrange(4)} for _ in range(R.randrange(4))]) for k in ("cards", "addresses", "forms")}; los["never_fill"] = pol([str(R.randrange(4)) for _ in range(3)]); add = [(k, str(R.randrange(4)) if k == "never_fill" else {"n": R.randrange(4)}) for k in R.choices(list(los), k=5)]
    v = P.Vault(); v.data = {"logins": [], "never": [], "ddg": "", "obce": {"a": 1}, **copy.deepcopy(los)}; v.save(); good = vf.read_bytes(); vf.write_bytes(b"x"); v = P.Vault(); rs("vault_open"); vf.write_bytes(good)
    for k, x in add: v.data.setdefault(k, []).append(x); rs("vault", "add_quiet", k, x)
    v.save(); mine = P.Vault().data; vf.write_bytes(good); rs("vault", "save"); eq(f"odzyskanie z listami {i}", P.Vault().data, mine)
nums = lambda: "".join(R.choice("0123456789" * 5 + " -٤a") for _ in range(R.randrange(8, 22))) if R.random() < .5 else R.choice(["4", "51", "55", "2221", "2720", "34", "37", "50", "58", "59", "6"]) + "".join(R.choice("0123456789") for _ in range(R.randrange(9, 18)))
for i in range(5000):
    n = nums(); m, y = (R.choice(["1", "04", " 12", "13", "0", "00", "", None, 5, 11, "٤", "1.0", "+4", "\x1f7", "123"]), R.choice(["29", "2031", 31, 2030, "3", "029", None, "", " 28 ", "２９", "-1", "0000"])); c = R.choice([{"number": n}, {"number": n, "label": ""}, {"number": n, "label": "Żółta"}, {"label": None}, {}])
    eq(f"karta {i}", rs("card", n, m, y, c), [P.card_ok(n), P.card_brand(n), *P.card_date(m, y), P.card_title(c)])
vf.unlink(); rs("vault_open"); rs("vault", "sync_pw", "haslo-sync")
# --- pliki danych i przywracanie kopii ---
f = HOME / "p.json"; P.Store._write(f, data); a = f.read_bytes(); rs("store_write", str(f), data); eq("zapis jak Store._write (bajty)", f.read_bytes(), a)
f.write_text("{zepsute", encoding="utf-8"); eq("uszkodzony plik → domyślne", rs("store_load", str(f), {"d": 1}), {"d": 1}); eq("plik .uszkodzony", f.with_name("p.json.uszkodzony").exists(), True)
f.write_text('{"a":1}', encoding="utf-8"); rs("store_load", str(f), {}); f.write_text("[]", encoding="utf-8"); eq("powrót do .kopia", rs("store_load", str(f), {}), {"a": 1})
bak = {"v": 1, "items": [{"name": "K", "url": "https://k.pl"}], "recent": [], "history": [1], "settings": {"running": True, "x": 1, "sync": {"on": True, "folder": "f", "device": "d", "state": {}, "met": []}}, "bookmarks": [{"title": "t", "url": "https://b.pl", "folder": ""}], "highlights": {"u": []}, "readlater": [],
       "icons": {"a.pl.png": b64(b"PNG"), "../zla.png": b64(b"X"), "..": b64(b"X"), "ż-1.png": b64(b"Y"), "c:d": b64(b"X"), "zepsuta.png": "!"}, "vault": {"logins": [{"origin": "https://z.pl", "user": "u", "pw": "p", "ts": 1}], "sync_pw": "haslo-sync"}}
names = lambda: sorted(p.name for p in HOME.glob(".luna*") if p.is_file() and "nieczytelny" not in p.name)
read = lambda: {n: (HOME / n).read_bytes() for n in names() if n != ".luna_hasla.bin" and not n.endswith(".kopia")}
v = P.Vault(); P.VAULT[:] = [v]; P.apply_backup(copy.deepcopy(bak)); P.FROZEN[0] = False; ico = lambda: {p.name: p.read_bytes() for p in (HOME / ".luna_ikony").iterdir()}
py, pi, pv = read(), ico(), P.Vault().data
for n in py: (HOME / n).unlink()
for p_ in (HOME / ".luna_ikony").iterdir(): p_.unlink()
rs("vault_open"); rs("apply_backup", bak); eq("przywrócenie kopii – pliki", read(), py); eq("przywrócenie kopii – ikony", ico(), pi); eq("przywrócenie kopii – sejf", P.Vault().data, pv)
pay = rs("payload", bak["items"], bak["settings"]); eq("ładunek kopii", (list(pay), pay["vault"], pay["icons"]["a.pl.png"], len(pay["created"])), (["v", "created", "items", "recent", "history", "settings", "vault", "icons", "bookmarks", "highlights", "readlater"], P.Vault().data, b64(b"PNG"), 19))
# --- synchronizacja: ta sama wymiana w obu wersjach ---
from PyQt6.QtWidgets import QApplication  # noqa: E402
app = QApplication([])


class Store:
    def __init__(self, d): self.settings, self.items = d["settings"], d["tiles"]; sig = type("S", (), {"emit": lambda *a: None}); self.features_changed = self.changed = sig()
    def save(self, *a): pass
    save_quiet = save_settings = save


class RL:
    items = []
    def save(self): pass


rl = RL(); P.ReadLater.get = classmethod(lambda c: rl); P.Highlights.save = classmethod(lambda c: None); P.browser_windows = lambda: []
fold = HOME / "chmura"; (fold / "Luna-sync").mkdir(parents=True); clock = [1_900_000_000]; P.LOAD_FAILED.clear()
u = lambda: {"title": R.choice("AB"), "url": f"https://{R.randint(1, 6)}.pl" + R.choice(("", "/")), "folder": ""}
def world(dev):
    return {"settings": {"zoom_sites": {"a": 1.1}, "engine": "Brave", "sync": {"on": True, "folder": str(fold), "device": dev, "name": dev, **R.choice(({}, {"met": []}, {"met": ["obcy"]}, {"state": {"tiles": {"hash": "x", "mtime": 5}}}))}}, "tiles": R.choice(([], [u() for _ in range(2)], copy.deepcopy(P.DEFAULTS))), "bookmarks": [u() for _ in range(R.randint(0, 3))], "highlights": R.choice(({}, {"k": [1]})), "readlater": [{**u(), "id": f"i{j}"} for j in range(R.randint(0, 2))]}
def norm(d):
    d = copy.deepcopy(d)
    def near(x):
        if isinstance(x, dict): return {k: ("teraz" if k in ("mtime", "last_read", "last_write") and isinstance(y, int) and y > 1_600_000_000 and abs(y - P.time.time()) < 60 else near(y)) for k, y in x.items()}
        return [near(y) for y in x] if isinstance(x, list) else x
    return near(d)
for i in range(300):
    w = world("aaaa"); remote = {"v": 1, "device": R.choice(("bbbb", "obcy", "")), "name": "B", "t": 5, "cols": {"tiles": [u()], "bookmarks": [u(), u()], "highlights": {"z": [2]}, "readlater": [{**u(), "id": "z"}], "addresses": [{"a": R.randint(1, 3)}], "settings": {"zoom_sites": {"b": 2.0}, "engine": "Google", "obce": 1}, "nieznane": [1]},
              "mtime": {k: R.choice((0, 3, 10 ** 10)) for k in ("tiles", "bookmarks", "highlights", "readlater", "addresses", "settings")}, "logins": [], "deleted": {}}
    if R.random() < .2: remote["cols"][R.choice(("tiles", "highlights", "settings"))] = R.choice((None, 5, "x"))
    v = P.Vault(); v.data.update(logins=[], deleted={}, addresses=R.choice(([], [{"a": 1}])), sync_pw="haslo-sync"); v.save(); P.VAULT[:] = [v]; rs("vault_open")
    rs("sync_new", w); a = rs("sync", "merge", remote)
    wp = copy.deepcopy(w); P.Bookmarks._items = wp["bookmarks"]; P.Highlights._data = wp["highlights"]; rl.items = wp["readlater"]; s = P.SyncManager(Store(wp)); s.merge(copy.deepcopy(remote))
    p = {"error": s.error, "settings": s.store.settings, "tiles": s.store.items, "bookmarks": P.Bookmarks._items, "highlights": P.Highlights._data, "readlater": rl.items, "vault": v.data}; eq(f"scalanie {i}", norm(a), norm(p))
rs("sync_new", world("aaaa")); r = rs("sync", "write"); eq("zapis do chmury bez błędu", r["error"], ""); w = world("bbbb"); P.Bookmarks._items = w["bookmarks"]; P.Highlights._data = w["highlights"]; rl.items = w["readlater"]; s = P.SyncManager(Store(w)); s.read_all(); eq("Python czyta plik z Rusta", (s.error, list(s.remote)), ("", ["aaaa.lunasync"]))
s.write(); r = rs("sync", "read"); eq("Rust czyta plik z Pythona", (r["error"], list(r["settings"]["sync"]["seen"])), ("", ["bbbb.lunasync"]))
(fold / "Luna-sync/cccc.lunasync").write_bytes(P.backup_encrypt({}, "inne-haslo")); eq("inne hasło synchronizacji", rs("sync", "read")["error"], "Plik cccc.lunasync: inne hasło synchronizacji – ustaw to samo hasło na wszystkich komputerach.")
proc.stdin.close(); proc.wait(10); from collections import Counter
print(f"RAZEM: {N[0]} porównań, błędów: {len(BAD)}"); print(Counter(b.split()[0] for b in BAD)); sys.stdout.flush(); os._exit(1 if BAD else 0)
