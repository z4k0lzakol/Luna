# Wyniki funkcji z luna.py na wielu danych → wzorce.json; sprawdza je `cargo test -p luna-base`.   python -I wzorce.py
import json, os, random, sys, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from wspolne import luna
home = tempfile.mkdtemp(prefix="luna_wzorce_"); L = luna(home); R = random.Random(7)
out = {}
def tab(name, fn, args):
    rows = []
    for a in args:
        try: rows.append([a, fn(*a) if isinstance(a, list) else fn(a)])
        except Exception as e: print("  pominięte (wyjątek w Pythonie):", name, repr(a)[:80], type(e).__name__)
    out[name] = rows; print(name, len(rows))

W = ["yt", "YT", "ig", "tt", "sp", "fb", "x", "tw", "rd", "nf", "gh", "ytm", "wiki", "kot", "Żółw", "#morze", "@ktoś", "@", "#", "a b", "50%", "a&b=c", "{p}", "{q}", "ąę/ć?", "\u2003", "\x1c", "\t", "ß", "c++", "~x_-."]
texts = [" ".join(R.choices(W, k=R.randint(1, 4))) for _ in range(600)] + W + ["", " ", "\n", "onet.pl", "http://a.pl", "HTTPS://A.PL/ż ź", "ftp://x", "localhost", "LOCALHOST:80", "localhost:123456", "localhost:80/x y",
    "127.0.0.1", "127.0.0.1:8000/a?b#c", "[::1]:80", "[::1]", "nas:5000", "nas:5", "NAS:5000/x", "żuk:5000", "a-b_c:8080/", "9a:8080", "data:text/html,<b>x", "data:text/html;base64,AAA=", "data:,x", "DATA:a/b,x y", "blob:https://x", "BLOB:http:",
    "about:blank", "about:", "view-source:https://a.pl", "view-source:", "javascript:alert(1)", "mailto:a@b.pl", "a.b c", "kot.", ".", "..", "C:\\x.txt", "x.pl/ścieżka?q=ż", "xn--a.pl", "1.2.3.4", "yt\u00a0kot", "  yt   kot  pies ", "yt://x", "żółć", "a\nb", "e\u0301", "😀", "yt 😀"]
tab("app_match", lambda t: (lambda r: r and list(r))(L.app_match(t)), texts)
out["normalize"] = []
for e in L.ENGINES:
    L.CURRENT[0] = e; out["normalize"] += [[[e, t], L.normalize(t)] for t in (texts if e == "Brave" else texts[-70:])]
print("normalize", len(out["normalize"]))
urls = ["", "x", "https://www.onet.pl/a/b/?q=1#z", "https://WWW.Onet.PL/", "http://www.www.pl", "https://żółw.pl/ąę//", "http://a.pl:80/x%20y/", "file:///C:/a b.txt", "about:blank", "https://a.pl", "https://user:p@a.pl/%C5%BC", "http://[::1]:8/x/", "https://xn--w-uga1v8h.pl/", "data:text/html,x", "https://a.pl/%2F/", "https://a.pl/a%25b/", "//a.pl/x", "http://a b.pl/"]
tab("host_of", L.host_of, urls); tab("note_key", L.note_key, urls)
tab("thumb", lambda u: L.thumb_path(u).name, urls); tab("icon", lambda u: L.icon_path(u).name, [u for u in urls if "::1" not in u])   # „::1.png” to niedozwolona nazwa w Windows
tab("quote", lambda s, k: L.quote(s, safe=k), [[t, k] for t in texts[-90:] for k in ("", "/", "._-", "é")]); tab("quote_plus", L.quote_plus, texts[-120:])
regs = ["", None, "Województwo śląskie", "województwo x", "Województwo warmińsko-mazurskie", " Bawaria ", "-a--b-", "ß-x", "ŁÓDZKIE", "Województwo ", "ǆ"]
tab("short_region", L.short_region, regs)
def city():
    pick = lambda *a: R.choice(a); c = {}
    for k, v in (("name", pick("Olsztyn", "Łódź", "", None, "a")), ("admin1", pick(*regs)), ("admin2", pick("Powiat olsztyński", "bielsko-biała", "", None, "Olsztyn", "a  b\tc")), ("country", pick("Polska", None, "")),
                 ("country_code", pick("pl", "PL", None, "de")), ("latitude", pick(53.77, 53.7, 50, "50.1", " 1_0.5 ", None, "x", -3.005, 0.125, -0.0, True, "nan")), ("longitude", pick(20.4, 20.5, 0.375, -7, "12", [], 2.675, "1e2")), ("population", pick(0, None, 171000, 1.5))):
        if R.random() < .93: c[k] = v
    return c
js = [None, [], {}, {"results": None}, {"results": []}, "x", 5] + [{"results": [city() for _ in range(R.randint(1, 10))]} for _ in range(400)]
clean = lambda v: json.loads(json.dumps(v).replace("NaN", "null"))
tab("city_results", lambda j: clean([[c, L.city_title(c), L.city_details(c)] for c in L.city_results(j)]), js)
tab("odm", lambda n: [L.odm(n, "a", "b", "c"), L.plural(n)], list(range(-130, 260)) + [1002, 1012, 10**9 + 3])
tab("version", lambda s: list(L.version_tuple(s)), ["", "v1.0.20", "1.0.20-beta3", "2", "x", "1.2.3.4", "v01.002", "1..2", "wersja 3 z 4"])

# JSON: poprawne, uszkodzone i losowo popsute
base = ['{"a": 1, "b": [1.0, -0, -0.0, 1e5, 1E-7, 123456789.123456789, 1e16, 1e15, 0.1, 1e999, -1e999]}', '{"ż": "zażółć \\u0107 \\ud83d\\ude00 \\n\\t\\b\\f\\r\\/ \\\\ \\"", "a": {"x": [], "y": {}}}', "[NaN, Infinity, -Infinity, null, true, false]", '{"a":1,"b":2,"a":3}',
        '[[[[1]]], {"": ""}]', ' \r\n\t[1 , 2 ]\n ', '"tekst"', "5", "", " ", "{", "[1,]", "{\"a\":1,}", "{'a':1}", "[01]", "[1.]", "[.5]", "[+1]", "[1e]", "[-]", '["\x01"]', '["\x7f\x80"]', '["\\x"]', '["\\u12"]', '["\\u12G4"]', '["\\u+123"]', "\ufeff{}", "[1] x", "nul", "[tru]", "[9223372036854775807, -9223372036854775808]", "[-01]", "\u00a0[]", "[1\x0c]", '{"a"}', '{"a":}', '{1:2}', "[-Infinit]", '["\u2028"]', '["a\nb"]', "[1_0]", "[0x1]", '"abc', "[" * 200 + "]" * 200, '["\\ud83d\\ude0"]']
for _ in range(900):
    s = list(R.choice(base[:7]))
    for _ in range(R.randint(1, 3)):
        i = R.randrange(len(s)) if s else 0; o = R.random()
        if o < .4 and s: del s[i]
        elif o < .8: s.insert(i, R.choice('{}[],:"\\0123456789.eE+-ntfu żN\n\t\x00'))
        elif s: s[i:i + 2] = s[i:i + 2][::-1]
    base.append("".join(s))
def J(s):
    try: v = json.loads(s)
    except ValueError: return None
    a = json.dumps(v, ensure_ascii=False); a.encode("utf-8")   # samotne połówki par: bez odpowiednika w Rust
    return [a, json.dumps(v, ensure_ascii=False, indent=1), json.dumps(v)]
import re
tab("json", J, [s for s in dict.fromkeys(base) if not re.search(r"\d{19}", s) or "9223372036854775807," in s])

# polecenia i pogoda
A = ["--luna-profile=Praca", "--luna-wait=5", "--luna-new-tab", "--luna-private", "https://a.pl", "plik.txt", "", "--x", "-y", "WWW.a.pl", "HTTP:x", "file:///c:/a", "ftp:/b", "javascript:x", "nie ma"]
av = [["luna.exe"] + R.sample(A, R.randint(0, 6)) for _ in range(150)]
def args(a):
    sys.argv = a; sys.frozen = True
    try: return [L.luna_command(p)[1] for p in (None, "", "Dom ż")]
    finally: del sys.frozen
tab("luna_args", lambda *a: args(list(a)), av); tab("startup", lambda *a: [L.startup_urls(list(a)), L.startup_cmd(list(a))], av)
class Rep:
    def __init__(s, j): s.j = j
    def readAll(s): return json.dumps(s.j).encode()
    def deleteLater(s): pass
class Fake:
    _json = L.Store._json
    weather_changed = type("S", (), {"emit": lambda s: None})()
def fc(j): f = Fake(); L.Store._forecast_done(f, Rep(j), "Łódź"); return f.weather
def forecast():
    n = R.randint(0, 8); j = {"current": {k: R.choice([1, -2.5, None]) for k in ("temperature_2m", "apparent_temperature", "relative_humidity_2m", "weather_code", "wind_speed_10m", "is_day")},
        "daily": {k: [R.choice([1, 2.5, None]) for _ in range(max(0, n - (R.random() < .1)))] for k in ("time", "weather_code", "temperature_2m_max", "temperature_2m_min")}}
    if R.random() < .2: del j["current"][R.choice(list(j["current"]))]
    if R.random() < .1: del j["daily"][R.choice(list(j["daily"]))]
    return j
tab("forecast", fc, [None, {}, {"current": {}}, []] + [forecast() for _ in range(300)])
tab("color", L.profile_color, ["", "Praca", "Dom", "żółć", "😀", "a"])
import shutil; shutil.rmtree(home, ignore_errors=True)
json.dump(out, open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "wzorce.json"), "w", encoding="utf-8", newline="\n"), ensure_ascii=False, separators=(",", ":"))
print("razem", sum(map(len, out.values())))
