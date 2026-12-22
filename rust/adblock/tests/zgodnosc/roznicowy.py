"""Test różnicowy: oryginał w Pythonie i wersja w Rust na tych samych prawdziwych listach dają te same dane, decyzje, selektory i skrypty.
Użycie: python -B roznicowy.py <katalog domowy z .luna_adblock/lists (kopia!)> <katalog tymczasowy> [liczba zapytań]"""
import warnings; warnings.simplefilter("ignore")
import importlib.util, json, marshal, os, random, re, shutil, sqlite3, statistics, subprocess, sys, time, types
HERE = os.path.dirname(os.path.abspath(__file__)); REPO = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
HOME, TMP = sys.argv[1], sys.argv[2]; N = int(sys.argv[3]) if len(sys.argv) > 3 else 60000
m = types.ModuleType("adblock"); m.__path__ = [os.path.join(REPO, "adblock")]; sys.modules["adblock"] = m   # bez __init__ (Qt)
from adblock import catalog, compiler, cosmetic, netfilter as nf, psl, resources, scriptlets, scriptlet_names as sn
from adblock.netfilter import RT
sp = importlib.util.spec_from_file_location("rust_rpc", os.path.join(HERE, "adblock", "_rpc.py")); rp = importlib.util.module_from_spec(sp); sp.loader.exec_module(rp); call = rp.call
rnd = random.Random(20261222); OK, BAD = {}, {}
def eq(g, a, b, info=""):
    if a == b: OK[g] = OK.get(g, 0) + 1; return True
    BAD[g] = BAD.get(g, 0) + 1
    if BAD[g] <= 6: print("RÓŻNICA", g, str(info)[:300], "\n   py:", repr(a)[:400], "\n   rs:", repr(b)[:400])
    return False
os.makedirs(TMP, exist_ok=True); ids = [l["id"] for l in catalog.filter_lists()]; user = "||wlasny.example^\nwlasny.example##.x\n@@||wlasny.example/ok$script\n"
# ---------------------------------------------------------------- kompilacja
cfg = catalog.build_config(ids, user, HOME); rcfg = call("cat.config", ids, user, HOME)
eq("konfiguracja", [dict(l, path="") if l["id"] == "luna" else l for l in cfg["lists"]], [dict(l, path="") if l["id"] == "luna" else l for l in rcfg["lists"]])
po, ro = os.path.join(TMP, "py-build"), os.path.join(TMP, "rs-build")
if not os.path.isfile(os.path.join(po, "info.json")):
    t = time.time(); compiler.compile_lists(cfg, po, cfg["lists_dir"]); print("kompilacja Python: %.2f s" % (time.time() - t))
json.dump(rcfg, open(os.path.join(TMP, "rs.json"), "w", encoding="utf-8")); t = time.time()
r = subprocess.run([rp.EXE, "--luna-adblock-compile", rcfg["lists_dir"], ro, os.path.join(TMP, "rs.json")], capture_output=True, text=True); eq("kod wyjścia", 0, r.returncode, r.stderr)
print("kompilacja Rust: %.2f s" % (time.time() - t), {f: os.path.getsize(os.path.join(ro, f)) for f in os.listdir(ro)})
a, b = (json.load(open(os.path.join(d, "info.json"), encoding="utf-8")) for d in (po, ro))
for k in ("format", "counts", "total", "errors", "detail", "dropped", "preprocessor", "sizes"): eq("info.json", a[k], b[k], k)
print("reguł:", b["total"], "| czas podany w info:", a["ms"], b["ms"], "ms")
con = sqlite3.connect(os.path.join(po, "site.db")); pr = dict(con.execute("SELECT key, data FROM site")); rb = call("c.read_build", ro); rr = dict(rb["rows"])
eq("klucze stron", sorted(pr), sorted(rr))
for k, v in pr.items(): eq("reguły strony", json.loads(v), json.loads(rr.get(k, "0")), k)
cos = marshal.loads(open(os.path.join(po, "cos.bin"), "rb").read())
eq("kosmetyka high", sorted(cos["high"]), sorted(rb["cos"]["high"])); eq("kosmetyka unhide", sorted(cos["unhide"]), sorted(rb["cos"]["unhide"])); eq("kosmetyka lowly", {k: sorted(v) for k, v in cos["lowly"].items()}, {k: sorted(v) for k, v in rb["cos"]["lowly"].items()})
eq("kosmetyka kolejność", (list(cos["high"]), {k: list(v) for k, v in cos["lowly"].items()}), (rb["cos"]["high"], rb["cos"]["lowly"]))
net = marshal.loads(open(os.path.join(po, "net.bin"), "rb").read()); e = nf.NetEngine.from_dict(net)
t = time.perf_counter(); i = call("nf.load", os.path.join(ro, "net.luna")); print("wczytanie net: Rust %.1f ms" % ((time.perf_counter() - t) * 1000))
P = psl.PSL.load(os.path.join(po, "psl.bin")); p = call("psl.load", os.path.join(ro, "psl.luna"))[0]; e.set_registrable(P.registrable); call("nf.psl", i, p)
st = e.stats(); eq("statystyki sieci", [st["filters"], st["hashed_hosts"]], call("nf.stats", i))
# ---------------------------------------------------------------- adresy z filtrów i losowe
lines = [l.strip() for x in cfg["lists"] for l in open(x["path"], encoding="utf-8", errors="replace")]
netl = [l for l in lines if l and l[0] not in "![#" and "##" not in l and "#@#" not in l and "#?#" not in l and not l.startswith(("0.0.0.0", "127."))]
sites = [k for k in pr if re.fullmatch(r"[a-z0-9.-]+\.[a-z]+", k)] + ["www.wp.pl", "www.onet.pl", "www.youtube.com", "www.google.co.uk", "allegro.pl", "a.b.github.io", "192.168.0.1", "localhost"]
W = ["ads", "banner", "img", "js", "track", "pixel", "x", "utm_source", "api", "v2", "300x250", "a", "gtm", "collect", "%2Fad", "Ad_Unit", "index.html", "analytics.js", "~", "é", "Ż"]
TY = {"script": 4, "image": 5, "stylesheet": 3, "css": 3, "xmlhttprequest": 9, "xhr": 9, "subdocument": 2, "frame": 2, "media": 8, "font": 6, "object": 7, "ping": 10, "websocket": 11, "other": 12, "document": 1, "doc": 1, "popup": 13, "removeparam": 1, "all": 1}
word = lambda: "".join(rnd.choice("abcdefghijklmnopqrstuvwxyz0123456789") for _ in range(rnd.randint(1, 8)))
def sub(s): return "".join(rnd.choice(["", word(), "/" + word() + "/", word() + "."]) if c == "*" else rnd.choice("/?&=:/") if c == "^" else c for c in s)
def req(l):
    ex = l.startswith("@@"); x = l[2:] if ex else l; k = x.rfind("$"); o = x[k + 1:] if k > 0 else ""; x = x[:k] if k > 0 else x; fp = None; rt = rnd.randint(1, 12)
    for z in o.split(","):
        n, _, v = z.partition("=")
        if n in TY and rnd.random() < .9: rt = TY[n]
        if n in ("domain", "from") and rnd.random() < .85: fp = rnd.choice(v.split("|")).lstrip("~").replace(".*", rnd.choice([".com", ".pl", ".co.uk"]))
    if x.startswith("/") and x.endswith("/") and len(x) > 2: u = "https://" + rnd.choice(sites) + "/" + re.sub(r"\\(.)", r"\1", re.sub(r"\[[^\]]*\][*+?]?(\{[^}]*\})?|\(\?[:=!]|[()^$|]", lambda m: word() if m[0][0] == "[" else "", x[1:-1])).split("//", 1)[-1]
    elif x.startswith("||"): u = "https://" + rnd.choice(["", "", "www.", word() + "."]) + sub(x[2:].rstrip("|"))
    elif x.startswith("|"): u = sub(x[1:].rstrip("|"))
    else: u = "https://" + rnd.choice(sites) + rnd.choice(["/", "/" + word(), "/" + word() + "/"]) + sub(x)
    if "://" not in u: u = "https://" + u
    if u.count("/") < 3: u += "/"
    if rnd.random() < .5: u += rnd.choice(["", rnd.choice(W), "/" + rnd.choice(W) + ".js", "?" + rnd.choice(W) + "=" + word(), "&utm_source=x&id=1#f", "?fbclid=1&gclid=2&a=b"])
    if rnd.random() < .1: u = u.swapcase() if rnd.random() < .3 else u.replace("a", "b", 1)
    if o.find("removeparam=") >= 0 and rnd.random() < .8:
        v = o.split("removeparam=", 1)[1].split(",")[0]; u = u.split("#")[0] + ("&" if "?" in u else "?") + re.sub(r"[\^$/\\]", "", v) + "=1&z=2"
    u = "".join(c if c.isascii() else nf.quote(c, safe="") for c in u) if hasattr(nf, "quote") else u.encode("ascii", "replace").decode()
    host = nf._host_of(u)
    if not host: return None
    if not fp or fp.startswith("/"): fp = rnd.choice([host, rnd.choice(sites), "www." + rnd.choice(sites), rnd.choice(sites)])
    if rt == 1: fp = host
    return u, host, fp.lower(), rt, rnd.choice(["GET"] * 8 + ["POST", "HEAD", "PUT", "xyz"])
cat = [netl] + [[l for l in netl if re.search(r, l)] for r in (r"^@@", r"^@@.*(redirect|removeparam|popup)", r"^@@.*(hide|document|doc\\b)", r"redirect", r"removeparam", r"popup", r"^(@@)?/.*/(\\$|$)", r"(domain|from)=", r"important|denyallow|to=|method=|strict", r"\\*|\\^.")]
print("filtrów w grupach:", [len(c) for c in cat]); cat = [c for c in cat if c]; reqs = []
while len(reqs) < N:
    q = req(rnd.choice(rnd.choice(cat))) if rnd.random() < .9 else (lambda h: ("https://%s/%s?%s=%s" % (h, "/".join(rnd.choice(W[:19]) for _ in range(rnd.randint(0, 4))), rnd.choice(W[:19]), word()), h, rnd.choice(sites), rnd.randint(1, 13), "GET"))(rnd.choice(sites))
    if q: reqs.append(q)
kinds = {}; sets = {"B": 0, "E": 0, "R": 0, "RE": 0, "P": 0, "PE": 0}; pt = []; nz = [0, 0]
for j, q in enumerate(reqs):
    t = time.perf_counter_ns(); x = e.match(*q); pt.append(time.perf_counter_ns() - t); y = call("nf.match", i, *q, ""); kinds[x[0] if x else "przepuść"] = kinds.get(x[0] if x else "przepuść", 0) + 1
    if eq("decyzja", list(x[:-1]) if x else None, y[:-1] if y else None, q) and x and x[-1] != y[-1]:   # tekst: dowolny z filtrów, które pasują (kolejność tokenów w Pythonie jest losowa)
        s = {"block": "B", "redirect": "R", "removeparam": "P"}[x[0]]; al = call("nf.all", i, s, *q); eq("tekst filtra", True, x[-1] in al and y[-1] in al, (q, x, y))
    fl = e.page_flags(q[0], q[1]); pp = bool(e.popup(q[0], q[1], q[2])); nz[0] += fl != 0; nz[1] += pp
    eq("flagi strony", fl, call("nf.flags", i, q[0], q[1]), q); eq("popup", pp, bool(call("nf.popup", i, q[0], q[1], q[2])), q)
    if j % 3 == 0:
        Q = e._query(*q)
        for s in sets: z = sorted(f[9] for f in (e._scan(e._sets[s], Q, 2) or ())); sets[s] += len(z); eq("zbiór pasujących " + s, z, sorted(call("nf.all", i, s, *q)), q)
print("decyzje:", kinds, "| trafień w zbiorach:", sets, "| stron z flagami, popupów:", nz); json.dump(reqs, open(os.path.join(TMP, "zapytania.json"), "w"))
print("czas decyzji Python: mediana %.1f us, średnia %.1f, p99 %.1f" % (statistics.median(pt) / 1e3, statistics.mean(pt) / 1e3, sorted(pt)[int(len(pt) * .99)] / 1e3))
# ---------------------------------------------------------------- hosty: PSL, kosmetyka, scriptlety
hosts = sorted({q[1] for q in reqs} | {q[2] for q in reqs}); hosts = rnd.sample(hosts, min(len(hosts), 15000)) + ["", "com", "co.uk", "1.2.3.4", "[::1]", "a..b", ".a.pl", "żółć.pl", "x.kawasaki.jp"]
for h in hosts: eq("PSL", [P.registrable(h), P.public_suffix(h), P.entity_keys(h)], [call("psl.registrable", p, h), call("psl.suffix", p, h), call("psl.keys", p, h)], h); eq("domena bez PSL", nf._default_registrable(h), call("nf.registrable", h), h)
eq("wczytanie kosmetyki", cosmetic.load(cos), call("cos.load_file", os.path.join(ro, "cos.luna"))); eq("skrypt statyczny", cosmetic.static_script({"sr": "xab://l/t/", "allow": ["Wp.PL", ".onet.pl"]}), call("cos.static", {"sr": "xab://l/t/", "allow": ["Wp.PL", ".onet.pl"]}))
keys = list(cos["lowly"]); 
for _ in range(3000):
    tk = rnd.sample(keys, rnd.randint(1, 30)) + [".nic", "x", "."]; un = [s for k in tk[:3] for s in cos["lowly"].get(k, [])[:1]]; q = "t=" + nf.quote(" ".join(tk), safe="") if hasattr(nf, "quote") else "t=" + __import__("urllib.parse").parse.quote(" ".join(tk), safe="")
    eq("ogólne selektory", json.loads(cosmetic.lookup_json(q, un)), json.loads(call("cos.lookup_json", q, un)))
site = call("site.open", os.path.join(ro, "site.luna")); scriptlets.SECRET = "SEKRET"; hk = [k for k in pr if k != "/"]
def bundle(rows):   # jak AdBlock._scriptlet_bundle
    un = {(x[0], tuple(x[1])) for r in rows for x in r.get("unjs") or () if len(x) > 1}
    return [x for r in rows for x in r.get("js") or () if (x[0], tuple(x[1])) not in un]
for k in hk:
    rows = [json.loads(pr[k])] + ([json.loads(pr[rnd.choice(hk)])] if rnd.random() < .3 else []); eq("odczyt reguł z dysku", rows[0], call("site.get", site, k), k); f = rnd.choice([0, 0, 0, 1, 2, 4, 8, 16, 3])
    d = cosmetic.host_data(rows, f); rd = call("cos.host_data", rows, f); eq("dane hosta", d, rd, k); eq("skrypt hosta", cosmetic.host_script(k, d), call("cos.host_script", k, d), k)
    ru = bundle(rows)
    if ru: eq("paczka scriptletów", scriptlets.build(ru, k, "xs://l/t/"), call("sl.build", ru, "xs://l/t/", True), k)
# ---------------------------------------------------------------- pojedyncze wiersze list i psute wiersze
cosl = [l for l in lines if "##" in l or "#@#" in l or "#?#" in l or "#$#" in l]
def mut(l):
    l = list(l)
    for _ in range(rnd.randint(1, 3)): k = rnd.randrange(len(l) + 1); l[k:k + rnd.randint(0, 2)] = rnd.choice(["", "(", ")", "[", "]", "'", '"', "\\", "/", ",", "|", "~", "*", "^", ":has(", ":not(", ":has-text(", ":upward(2)", "$", "$script", ",domain=", "=", "#", "ż", " ", "{", "}", ":style(", "+js(", "@@", "||", "\u2028", "\x1f"])
    return "".join(l)
def pyb(ls, tr):
    b = compiler.Builder()
    for l in ls:
        try: b.add(l, "t", tr)
        except Exception: b.errors += 1
    c = b.cos_dict(); return {"net": [x[0] for x in b.net], "site": [[k, json.loads(v)] for k, v in b.site_rows()], "cos": c, "dropped": b.dropped, "counts": b.counts, "detail": b.detail, "errors": b.errors}
for _ in range(30000): l = mut(rnd.choice(cosl)); tr = rnd.random() < .5; eq("zepsuty wiersz (kompilator)", pyb([l], tr), call("c.build", [l], "t", tr), l)
def pyn(ls):
    d = nf.compile_network([(l, "t", True) for l in ls]); return {"stats": d["stats"], "sets": {k: [{str(a): len(b) for a, b in x.items()} for x in v] for k, v in d["sets"].items()}}, nf.NetEngine.from_dict(d)
for _ in range(30000):
    l = mut(rnd.choice(netl)); d, x = pyn([l]); r = call("nf.compile", [[l, "t", True]], None)
    if eq("zepsuty wiersz (sieć)", d, {"stats": r["stats"], "sets": r["sets"]}, l) and (q := req(l)): eq("zepsuty wiersz (decyzja)", list(x.match(*q) or []), call("nf.match", r["id"], *q, "") or [], (l, q))
# ---------------------------------------------------------------- wyrażenia regularne, IDNA, drobne funkcje
rx = [l[1:l.rfind("/")] for l in (x.split("$")[0] if "/$" in x else x for x in netl if x.startswith("/")) if len(l) > 2 and l.endswith("/")]; print("wyrażeń regularnych z list:", len(rx))
AT = ["a", "b", ".", "\\d", "\\w", "\\W", "\\s", "\\b", "\\/", "[a-z]", "[^/]", "[]a]", "(", ")", "(?:", "(?=", "(?!", "(?<=", "(?<!", "(?<n>", "\\1", "|", "*", "+", "?", "{2}", "{1,3}", "{,2}", "{3,1}", "^", "$", "\\x41", "\\u0041", "[a", "\\", "ż", "[\\w-]", "\\Z", "\\z", "*?", "++", "(?i)", "(?i:", "(?P<x>", "(?P=x)", "[[a]", "\\-", "&", " ", "#", "[z-a]", "\\p"]
for n in range(40000):
    s = rnd.choice(rx) if n < 4000 else "".join(rnd.choice(AT) for _ in range(rnd.randint(1, 8))); s = mut(s) if n < 4000 and rnd.random() < .5 else s; ic = rnd.random() < .7; tx = [rnd.choice(reqs)[0][:200], word() + "/" + word(), "aab/ba1", "AbżaA\n", "a", ""]
    try: c = re.compile(s, re.I if ic else 0); w = [bool(c.search(z)) for z in tx]
    except Exception: w = "err"
    eq("wyrażenie regularne", w, call("re.search", s, ic, tx), (s, tx))
AL = "aZ0-_.żółćéßאבaا中文İıſ\u200d\u00ad\u3002ＡＢσςǅ٠१😀\u0301"
def idna(s):
    try: return s.encode("idna").decode()
    except UnicodeError: return None
for _ in range(40000): s = "".join(rnd.choice(AL) for _ in range(rnd.randint(1, 12))); eq("IDNA", idna(s), call("py.idna", s), ascii(s)); eq("host", compiler.norm_host(s), call("c.norm_host", s), ascii(s))
import base64
for _ in range(20000):
    s = base64.urlsafe_b64encode(json.dumps(rnd.choice([{"t": "text/html; charset=utf-8", "b": word() + "ż"}, {"b": word()}, {"t": word()}, {"t": "a/b\n", "b": 5}, {"t": "a/b", "n": -1}, [1]])).encode()).decode().rstrip("=")
    if rnd.random() < .6: k = rnd.randrange(len(s)); s = s[:k] + rnd.choice(["=", "==", "!", "-", "_", "+", "/", "?", "#", "", "A", "ż"]) + s[k + rnd.randint(0, 1):]
    x = scriptlets.fake_body(s, "GET"); y = call("sl.fake", s, "GET"); eq("udawana odpowiedź", [x[0], x[1].hex()] if x else None, y, s)
for u in [q[0] for q in reqs[:20000]] + ["https://x.pl/a/ima3.js", "http://u:p@googletagmanager.com:80/gtm.js?x", "gpt.js", ""]:
    for rt in (None, 4): eq("znana biblioteka", resources.known_library(u, rt), call("res.lib", u, rt), u)
    for rt in range(1, 13): eq("zasób domyślny", resources.default_for(rt, u), call("res.default", rt, u), u)
for s in ["ext_ublock", "!a", "a||ext_ublock", "(", ")", "!", "(ext_ublock", "a b", "!!ext_ublock&&(env_chromium||x)", "&&", "ż"] + ["".join(rnd.choice(["ext_ublock", "x", "!", "&&", "||", "(", ")", " ", "&"]) for _ in range(rnd.randint(1, 9))) for _ in range(5000)]: eq("warunek !#if", compiler.eval_cond(s), call("c.eval_cond", s), s)
print("\nzgodne:", sum(OK.values()), json.dumps(OK, ensure_ascii=False)); print("RÓŻNICE:", sum(BAD.values()), json.dumps(BAD, ensure_ascii=False)); sys.exit(bool(BAD))
