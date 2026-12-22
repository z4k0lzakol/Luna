# Porównuje obliczenia widgetów z oryginałem (luna.py) na losowych i wybranych przypadkach.
#   python roznice.py KATALOG_ROBOCZY PROGRAM_ROZNICE [ziarno]     (USERPROFILE i HOME → katalog tymczasowy)
import collections, json, math, os, random, subprocess, sys
T, EXE = sys.argv[1:3]; R = random.Random(int(sys.argv[3]) if len(sys.argv) > 3 else 7); sys.argv = ["luna.py"]
assert "Temp" in os.path.expanduser("~"), "tylko tymczasowy katalog domowy"
sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..")))
import luna
from luna import *
import warnings; warnings.simplefilter("ignore")
from types import SimpleNamespace as NS
from PyQt6.QtCore import QLocale, QTimeZone
from PyQt6.QtNetwork import QNetworkProxy
app = QApplication(["luna"]); QNetworkProxy.setApplicationProxy(QNetworkProxy(QNetworkProxy.ProxyType.HttpProxy, "127.0.0.1", 1))
store = Store(); host = NS(app_active=True, browser=NS(open_url_new_tab=lambda u: OPEN.append(u), web=lambda: None), media=None); OPEN = []
W = {k: make_widget(k, store, host) for k in ("convert", "currency", "textstat", "rss", "parcels")}
cases, want = [], []
def add(f, *a, w): cases.append([f, *a]); want.append(w)
def attempt(f, *e):
    try: return f()
    except Exception: return None

# --- kalkulator
def ev(t):
    def go():
        r = CalcWidget.fmt(safe_eval(t)); return r
    add("eval", t, w=attempt(go))
for t in """1+1|2*(3+4)|sqrt(81)|12%5|-7%3|-7//2|7//-2|7.5//2|-7.5%2|2^10|2**-1|0**0|0.0**-1|0**-1|1/0|1%0|1//0|1.0//0|10/4|10/5|1e400|1e16+1|1e15|1e14|123456789*987654321|2**64|2^1000|2^1001|9**999|(9**999)**9|((9**999)**999)**9|
sqrt(-1)|(-8)**(1/3)|(-1)**0.5|abs(-3)|abs((-1)**0.5)|round(2.5)|round(3.5)|round(-2.5)|round(2.675,2)|round(1234,-2)|round(1250,-2)|round(1350,-2)|round(1.5,0)|round(1,2,3)|round()|log(1000)|log(0)|log(-1)|ln(e)|ln(10)|ln(10,10)|sin(pi/2)|cos(pi)|tan(pi/4)|pi|e|pi*2|2pi|
0x10|0b101|0o17|017|1_000|1__0|.5|5.|1e3|1e+3|1E-3|5j|1+2j|True|True+True|False|None|"a"|'a'*3|a|abs|abs(1)(2)|(1)(2)|1 2|(1|1)|()|(1,2)|1,5+2,5|1,2,3|×|2×3|8÷2|3 × ( 4 − 1 )|+-+5|--5|- - 5|not 1|1<2|1 if 1 else 2|[1]|1;2|1#2|#|1 # komentarz|\\|1\\|1+|*1|1**|1***2|2***3|1//|1///2|2^^3|2^-1|-2^2|-2**2|(-2)**2|2**3**2|2**-2**2|sqrt(x=1)|sqrt(*1)|sqrt(4,)|sqrt(4,5)|sqrt()|sqrt (4)|SQRT(4)|Sqrt(4)|lambda:1|1if 1else 2|0xg|1e|1e5.5|1.2.3|..5|5..|1._5|1_.5|00|00.5|007.5|08|09.0|0_0|1e1_0|1e_1|0x_f|0xF_F|1.e2|.e2|٣+٤|３+４|ｐｉ|𝑒|ﬁ|½|²|2²|1 +2| 1|\t1|\n1|1\n|1\n+2|(1\n+2)|(1\r\n+2)|1\r|1\f+1|\x0c1|1\x00|\ufeff1|1\u00a0+1|1\u200b|round(5e-324,400)|round(1e308,-308)|round(1.7e308,-308)|round(15,-1)|round(25,-1)|round(10**30,-29)|round(1.5,True)|round(1.5,1.0)|round(1e300)|round(1e400)|round(1e400-1e400)|1e400-1e400|1e308*10|-1e400|10**400|10**400*1.0|10**400/10**399|10**400/3|10**309/1|1.0*10**309|float(1)|2**0.5|4**0.5|10**-400|10**-300|10.0**400|10.0**308|1e200*1e200|1e200**2|(1e200)**2|5%-3|5.5%-3|-5.5%3|1e300%7|7%1e300|-1e-20%1|0.1+0.2|1/3|2/3|100/3|1e22|1e21+0.0|123456789012345678|123456789012345678.0|0.0001|0.00001|1e-5|-0.0|0*-1.0|-0|2**53+1.0|9007199254740993|999999999999999.0|1000000000000000.0|100000000000000000000.0|True/2|-True|abs(True)|round(True)|sqrt(True)|True**2|2**True|log(10**400)|ln(10**400)|log(2**1000)|ln(2**1000)|log(8)|sqrt(10**400)|sin(10**400)|sin(1e22)|tan(1.5707963267948966)|cos(1e400)|sin(e)|1j**2|(1j)**2|1j*1j|0j|round(1j)|1e999j""".split("|"): ev(t)
for t in ("#a\n1", "#a\n 1", "#a\n\n1", "#a\n  #b\n1", "#a\n \x0c1", "#a\n\x0c 1", "#a\r\n1", "#a\r1", "#a\n(\n1)", "#", "#a\n", "#a\n\t2", "#a\n\\\n1", "\\\n1", "1#a\n#b\n", "1#a\n#b\n2"): ev(t)
ev("(" * 90 + "1" + ")" * 90); ev("(" * 250 + "1" + ")" * 250); ev("-" * 500 + "1"); ev("1" * 4300); ev("1" * 4301); ev("+".join("1" for _ in range(900))); ev("10**4299"); ev("10**4300"); ev("2**100*2**99999"); ev("")
def num():
    k = R.randrange(9)
    if k < 3: return str(R.randrange(0, 20))
    if k == 3: return str(R.randrange(0, 10 ** R.randrange(1, 30)))
    if k == 4: return f"{R.random() * 10 ** R.randrange(-3, 8):.{R.randrange(0, 8)}f}"
    if k == 5: return f"{R.randrange(1, 99)}e{R.randrange(-12, 20)}"
    if k == 6: return R.choice(["pi", "e", "True", "0", "1", "0.5", "2.5", "1e3"])
    if k == 7: return repr(R.random())
    return str(R.randrange(0, 1000)).replace("1", "1,5", 1)
def expr(d):
    k = R.randrange(10)
    if d <= 0 or k < 2: return num()
    if k < 7: return expr(d - 1) + R.choice(["", " "]) + R.choice(["+", "-", "*", "/", "//", "%", "+", "-", "*", "/", "^", "**", "×", "÷"]) + R.choice(["", " "]) + expr(d - 1)
    if k == 7: return "(" + expr(d - 1) + ")"
    if k == 8: return R.choice("+-") + expr(d - 1)
    return R.choice(["sqrt", "sin", "cos", "tan", "log", "ln", "abs", "round"]) + "(" + expr(d - 1) + ("," + str(R.randrange(-3, 6)) if R.random() < .0 else "") + ")"
for _ in range(30000): ev(expr(R.randrange(0, 5)))
AL = "0123456789+-*/%^().,e pisqrtlnabsround_xX\n\t#'jJTrue"
for _ in range(60000): ev("".join(R.choice(AL) for _ in range(R.randrange(1, 9))))
for _ in range(10000):   # psucie poprawnych wyrażeń
    t = list(expr(2)); i = R.randrange(len(t)); R.choice([lambda: t.insert(i, R.choice(AL)), lambda: t.pop(i), lambda: t.__setitem__(i, R.choice(AL))])(); ev("".join(t))

# --- kody QR
def qr(t, m=None): add("qr", t, m, w=attempt(lambda: "\n".join("".join("1" if v else "0" for v in r) for r in qr_matrix(t, m))))
for t in ("", "a", "https://wp.pl", "zażółć gęślą jaźń", "日本語 🦊", "x" * 2331, "x" * 2332, "ż" * 1165, "ż" * 1166): qr(t)
ALP = "abcdefghijklmnopqrstuvwxyz0123456789-._~:/?#[]@!$&'()*+,;=%ąćęł"
for v in range(1, 41):   # każda wersja: tuż poniżej i tuż powyżej granicy
    n = luna._qr_data_codewords(v) - (2 if v < 10 else 3); qr("".join(R.choice("abcXYZ019/") for _ in range(n))); qr("q" * (n + 1)) if v < 12 else None
for _ in range(120): qr("https://" + "".join(R.choice(ALP) for _ in range(int(3 * 1.05 ** R.randrange(0, 110)))))
for m in range(8):
    for n in (5, 60, 150, 400): qr("".join(R.choice(ALP) for _ in range(n)), m)

# --- jednostki i strefy
c = W["convert"]
def unit(cat, val, a, b):
    c.cat.setCurrentText(cat); c.a.setCurrentText(a); c.b.setCurrentText(b); c.val.setText(""); c.val.setText(val); add("unit", cat, c.val.text(), a, b, w=c.res.text())
for cat, us in UNITS.items():
    for a in us:
        for b in us:
            for v in ("1", "0", "-3,5", "1234567,891", "0.000123", "1e30", "99999.95", "100000", "1 000"): unit(cat, v, a, b)
for _ in range(4000):
    cat = R.choice(list(UNITS)); a, b = R.choice(list(UNITS[cat])), R.choice(list(UNITS[cat])); unit(cat, R.choice([f"{R.uniform(-1, 1) * 10 ** R.randrange(-8, 15):.{R.randrange(0, 9)}f}", num(), repr(R.random() * 10 ** R.randrange(-20, 20)), " 5", "1_0", "nan", "inf", "-inf", "1e400", "٣", "abc", "", "+7", "1e", "--1"]), a, b)
c.cat.setCurrentText("Strefy czasowe")
for _ in range(6000):
    dt = QDateTime.fromString(f"{R.randrange(1950, 2060)}-{R.randrange(1, 13):02d}-{R.randrange(1, 29):02d}T{R.randrange(24):02d}:{R.randrange(60):02d}:00", Qt.DateFormat.ISODate)
    if R.random() < .4: dt = QDateTime.fromString(f"{R.randrange(2020, 2030)}-{R.choice(['03', '10', '11', '04'])}-{R.choice([25, 26, 27, 28, 29, 30, 1, 2, 3, 4, 5, 6, 7]):02d}T{R.randrange(0, 4):02d}:{R.randrange(60):02d}:00", Qt.DateFormat.ISODate)   # okolice zmiany czasu
    a, b = R.randrange(len(ZONES)), R.randrange(len(ZONES)); c.za.setCurrentIndex(a); c.zb.setCurrentIndex(b); c.when.setDateTime(dt); c.calc(); add("zone", c.when.dateTime().toString(Qt.DateFormat.ISODate), a, b, w=[c.zres.text(), c.zall.text()])

# --- tekst
ts = W["textstat"]; WS = ["Ala", "ma", "kota", "don't", "biało-czerwony", "żółć", "x_y", "3,14", "…", ".", "!?", "\n", "\n\n", "\n \n", "\t", " ", "  ", "’", "日本語", "e\u0301", "½", "²", "🦊", "\u00a0", "\u2028", "\x1c", "\x85", "-", "_", "Ⅷ", "٣"]
for t in ["", " ", "\n", "Ala ma kota.", "a.b.c", "...", "Jeden\n\nDwa\n \nTrzy", "x" * 5000] + ["".join(R.choice(WS) + R.choice(["", " ", " "]) for _ in range(R.randrange(1, 60))) for _ in range(3000)] + ["słowo " * n for n in (199, 200, 201, 1000, 5555)]:
    ts.edit.setPlainText(t); ts.count(); add("stats", ts.edit.toPlainText(), w=[ts.vals[k].text() for k in ("chars", "nospace", "words", "sent", "para", "read", "speak", "avg")])
for _ in range(500): m = R.random() * 10 ** R.randrange(-2, 4); add("mmss", repr(m), w=ts.mmss(m))

# --- paczki
p = W["parcels"]
def digits(n): return "".join(R.choice("0123456789") for _ in range(n))
for _ in range(3000):
    n = R.choice([lambda: digits(24), lambda: digits(20), lambda: digits(13), lambda: digits(14), lambda: digits(13) + R.choice("ABZ"), lambda: "RR" + digits(9) + "PL", lambda: "1Z" + digits(16), lambda: "1z" + digits(5), lambda: digits(R.randrange(1, 30)), lambda: digits(5) + "ż/ ?&", lambda: digits(24) + "\n", lambda: "٣" * 24, lambda: "rr" + digits(9) + "pl"])()
    add("detect", n, w=p.detect(n)); k = R.choice(list(p.LINKS) + ["Inny"]); add("link", k, n, w=p.LINKS.get(k, p.LINKS["InPost"]).format(quote(n)))
for _ in range(1500):
    j = R.choice([None, [], "x", {}, {"status": R.choice(["ready_to_pickup", "delivered", "out_for_delivery", "sent_from_source_branch", "", None]), "tracking_details": R.choice([None, [], [{"datetime": R.choice(["2026-03-04T05:06:07.000+01:00", "", None, "2026-03-04", "2026-03-04T05:0"])}], [{}]]), "updated_at": R.choice([None, "2025-12-31T23:59:59Z", ""])}])
    s = R.choice([200, 404, None, 500]); it = {"n": "1", "c": "InPost", "st": "stary", "code": "x", "when": "y"}; store.settings["parcels"] = [it]; before = json.loads(json.dumps(it)); p._got("1", j, s); add("parcel", before, j, s, w=json.loads(json.dumps(it)))
store.settings["parcels"] = []

# --- RSS
r = W["rss"]
def rss(d):
    OPEN.clear(); r.got(d, None, 200); out = []; n = r.rows.count(); btns = [r.rows.itemAt(i).widget() for i in range(n)]
    if n and not isinstance(btns[-1], ElideButton) and n == 1: ok = None
    else: ok = 1
    try: root = ET.fromstring(d); ns = "{http://www.w3.org/2005/Atom}"; parsed = True
    except Exception: parsed = False
    for b in btns:
        if isinstance(b, ElideButton): k = len(OPEN); b.click(); out.append([None, OPEN[k] if len(OPEN) > k else "", b.full if hasattr(b, "full") else None])
    return parsed, out
import inspect
def rss_case(d):
    parsed, out = rss(d)
    if not parsed: add("rss", d.hex(), w=None); return
    root = ET.fromstring(d); ns = "{http://www.w3.org/2005/Atom}"; items = (root.findall(".//item") or root.findall(f".//{ns}entry"))[:5]
    ti = [(i.findtext("title") or i.findtext(f"{ns}title") or "").strip() for i in items]; assert len(ti) == len(out), (len(ti), len(out)); add("rss", d.hex(), w=[[t, o[1]] for t, o in zip(ti, out)])
ITEM = "<item><title>{}</title><link>{}</link></item>"
bodies = [f"<rss><channel>{''.join(ITEM.format(f'Tytuł {i}', f'https://x.pl/{i}') for i in range(n))}</channel></rss>" for n in (0, 1, 5, 9)]
bodies += ["<rss><item><title><![CDATA[A <b> & B]]></title><link> https://a.pl/?a=1&amp;b=2 </link></item></rss>", "<rss><item><title>A<b>x</b>C</title></item></rss>", "<rss><item><title></title><link/></item></rss>", "<rss><item><title><b>x</b>po</title></item></rss>", "<rss><item/><item><title>&#x105;&lt;&#65;</title></item></rss>", "<item><title>sam</title></item>",
 '<feed xmlns="http://www.w3.org/2005/Atom"><entry><title>T1</title><link rel="edit" href="https://e"/><link href=" https://a "/></entry><entry><title type="html">T2 &amp;amp;</title><link rel="self" href="https://s"/></entry><entry><link rel="alternate"/></entry><entry/></feed>',
 '<a:feed xmlns:a="http://www.w3.org/2005/Atom"><a:entry><a:title>pref</a:title><a:link rel="alternate" href="https://p"/></a:entry></a:feed>', '<rdf:RDF xmlns:rdf="r" xmlns="http://purl.org/rss/1.0/"><item><title>RDF</title></item></rdf:RDF>', '<rss xmlns:media="m"><item><media:title>zła</media:title><title>dobra</title></item></rss>', '<rss xmlns:atom="http://www.w3.org/2005/Atom"><item><title>mix</title><atom:link href="https://atom"/></item></rss>',
 '<!DOCTYPE rss [<!ENTITY x "wewn">]><rss><item><title>&x;!</title></item></rss>', '<!DOCTYPE rss [<!ENTITY x SYSTEM "file:///c:/windows/win.ini">]><rss><item><title>a&x;b</title></item></rss>', '<!DOCTYPE rss SYSTEM "http://x/y.dtd"><rss><item><title>dtd</title></item></rss>', '<rss><item><title>&nieznana;</title></item></rss>', '<rss><item><title>&nbsp;</title></item></rss>',
 "<rss><item></rss>", "", "nie xml", "<rss/>", "<rss/> ", "<rss/>x", " <rss/>", "<rss a='1' a='2'/>", "<rss><x:y/></rss>", "<rss><!-- a -- b --></rss>", "<rss><!-- ok --><item><title>k<!-- w środku -->om</title></item></rss>", "<rss><item><title>a<?pi x?>b</title></item></rss>", "<rss>&#0;</rss>", "<rss>&#x1F98A;<item><title>&#x1F98A;</title></item></rss>", "<rss>\x01</rss>", "<rss><item><title>a\r\nb\tc</title></item></rss>", "<rss><item><title>\u00a0x\u00a0</title><link>\nhttps://l\n</link></item></rss>", "<rss><item><title>]]></title></item></rss>", '<?xml version="1.0"?>\n<rss/>', ' <?xml version="1.0"?><rss/>', '<?xml version="1.1"?><rss/>', '<rss><item><title>1</title><title>2</title></item><x><item><title>głęboki</title></item></x></rss>', '<rss><item><title>wiersz</title><item><title>zagn</title></item></item></rss>', "<rss b=\"&lt;\"/>", "<rss b=\"<\"/>", "<RSS><ITEM><TITLE>x</TITLE></ITEM></RSS>"]
for b in bodies: rss_case(b.encode())
for enc in ("utf-8", "iso-8859-2", "windows-1250", "iso-8859-1", "windows-1252", "utf-16", "us-ascii", "koi8-r", "nieznane", "UTF-8", "ISO-8859-2", "iso-8859-15", "windows-1251", "cp1250", "latin1", "latin2"):
    for q in "\"'":
        s = f"<?xml version={q}1.0{q} encoding={q}{enc}{q}?><rss><item><title>Zażółć</title><link>https://a.pl</link></item></rss>"
        for real in {enc, "utf-8", "iso-8859-2"}:
            try: rss_case(s.encode(real))
            except LookupError: pass
            except UnicodeEncodeError: rss_case(s.encode(real, "replace"))
rss_case(b"\xef\xbb\xbf<rss><item><title>BOM</title></item></rss>"); rss_case("<rss><item><title>ż</title></item></rss>".encode("utf-16")); rss_case("<rss><item><title>ż</title></item></rss>".encode("utf-16-le")); rss_case("<rss><item><title>ż</title></item></rss>".encode("utf-16-be")); rss_case(b"<rss>\xff</rss>")
for _ in range(1500):   # uszkodzone kanały
    b = bytearray(R.choice(bodies[1:12]).encode()); i = R.randrange(len(b)); R.choice([lambda: b.__delitem__(i), lambda: b.insert(i, R.choice(b"<>&;/\"' a")), lambda: b.__setitem__(i, R.choice(b"<>&;/\"' a]"))])(); rss_case(bytes(b))

# --- kwoty, liczby, kolory, nazwy
cu = W["currency"]; rp = lambda v: None if v is None else repr(v)
for _ in range(5000):
    cu.rates = {k: v for k, v in {"PLN": R.uniform(3, 5), "USD": R.uniform(.9, 1.3), "GBP": .85, "EUR": 1.0, "BTC": 1 / R.uniform(1e4, 1e5)}.items() if R.random() < .93}
    if R.random() < .03: cu.rates["USD"] = 0.0
    a, b = R.choice(cu.CODES), R.choice(cu.CODES); cu.a.setCurrentText(a); cu.b.setCurrentText(b); cu.amount.setText(""); cu.amount.setText(R.choice([num(), f"{R.random() * 10 ** R.randrange(-4, 12):.2f}", "1 000,50", "", "x", "-5", "1e20", "nan", "inf", "0", "1,2,3"])); add("currency", cu.amount.text(), rp(cu.rates.get(a)), rp(cu.rates.get(b)), b, w=cu.res.text())
for _ in range(3000): v = R.choice([None, R.random() * 10 ** R.randrange(-5, 9), R.randrange(0, 2000), 0.99995, 999.995]); add("money", rp(v), "$", w=money(v, "$"))
for a in ["SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "Spotify.exe", "MSEdge", "C:\\x\\Vlc.EXE", "308046B0AF4A39CB", "chrome", "", "exe", ".exe", "a.exe", "żółw.exe", "Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic", "foo!bar\\baz.exe", "x.spotify.y", "ßeta", "ǆx", "łódź", "ab", "python.exe", "🦊a.exe"]: add("app", a, w=app_label(a))
def codes(h):
    q = QColor(h); hh, s, l, _ = q.getHslF(); return [q.name().upper(), f"rgb({q.red()}, {q.green()}, {q.blue()})", f"hsl({round(max(hh, 0) * 360)}, {round(s * 100)}%, {round(l * 100)}%)"]
for _ in range(20000): h = f"#{R.randrange(1 << 24):06x}"; add("color", h, w=codes(h))
for h in ("#000000", "#ffffff", "#808080", "red", "zły"): add("color", h, w=codes(h))
ENT = ["&amp;", "&lt;", "&quot", "&#39;", "&#x27;", "&nbsp;", "&notit;", "&notin;", "&", "&;", "&#;", "&#x;", "&#xZ", "&#128;", "&#0;", "&#1;", "&#xD800;", "&#x110000;", "&#13;", "&#99999999999;", "&copy", "&copyx", "&COPY;", "&acE;", "&fjlig;", "&lt", "&#65", "&#x41g", "&bogus;", "x", " ", "ż", "&#xFFFE;", "&#1234", "&CounterClockwiseContourIntegral;", "&amp;amp;"]
for _ in range(4000): t = "".join(R.choice(ENT) for _ in range(R.randrange(1, 6))); add("unescape", t, w=html.unescape(t))
for _ in range(8000):
    x = R.choice([R.uniform(-1, 1) * 10 ** R.randrange(-320, 308), R.randrange(-10 ** 6, 10 ** 6) / 8, float(R.randrange(-10 ** 17, 10 ** 17))]); k = R.randrange(1, 18); add("g", repr(x), k, w=f"{x:.{k}g}"); k = R.randrange(0, 9)
    if abs(x) < 1e30: add("f", repr(x), k, w=f"{x:.{k}f}"); add("group", repr(x), k, w=f"{x:,.{k}f}".replace(",", " "))
for t in ["1", " 1 ", "1_0", "_1", "1_", "1__0", "0x1", "1e5", "1E+5", ".5", "5.", ".", "", "nan", "-NaN", "Infinity", "-inf", "+INF", "infinit", "٣٫٥", "٣", "۴.۵", "１２", "1\n", "\x1c1", "1\u00a0", "\x1c1\u00a0", "1 2", "1e400", "1e-400", "--1", "+-1", "1e1_0", "1e_1", "0_0", "1.e5", "1._5", "1f", "𝟛", "½"]:
    v = attempt(lambda: float(t)); add("float", t, w=None if v is None else f"{v:.17g}")
for k in list(range(-2, 105)) + [None, 1.5, 3.0, True, "0"]: add("wmo", k, w=list(WMO[k]) if k in WMO else None)
for k in (0, 1, 2, 5, 21, -1): add("dni", k, w=dni(k))
days = {(date.today() - timedelta(days=i)).isoformat(): R.randrange(0, 30) for i in range(0, 120) if R.random() < .7}; store.settings["days"] = days; hm = Heatmap(store); pts = [[R.uniform(-10, 260), R.uniform(-5, 140)] for _ in range(1500)]; tips = []
for x, y in pts:
    hm.mouseMoveEvent(NS(position=lambda: QPointF(x, y), pos=lambda: QPoint(int(x), int(y)))); tips.append(hm.toolTip())
add("tip", days, pts, w=tips)

ci, co = os.path.join(T, "przypadki.json"), os.path.join(T, "wyniki.json"); json.dump(cases, open(ci, "w", encoding="utf-8"), ensure_ascii=True); subprocess.run([EXE, ci, co], check=True)
got = json.load(open(co, encoding="utf-8")); assert len(got) == len(cases); n, bad = collections.Counter(), collections.Counter()
for c_, w, g in zip(cases, want, got):
    n[c_[0]] += 1
    if w != g:
        bad[c_[0]] += 1
        if bad[c_[0]] <= 12: print(f"{c_[0]} {str(c_[1:])[:200]!r}\n   python {str(w)[:160]!r}\n   rust   {str(g)[:160]!r}")
print("RAZEM:", ", ".join(f"{k} {n[k]} (różnych {bad[k]})" for k in n))
