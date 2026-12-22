"""Porównanie połączenia z Qt: oryginalny AdBlock (adblock/__init__.py) i examples/klej.exe --zrodla na tych samych skompilowanych listach.
Użycie: klej_roznicowy.py <katalog z roznicowy.py: py-build, rs-build, zapytania.json> <pusty katalog tymczasowy> [liczba hostów]
Porównuje: skrypty hosta (świat i pełna treść), decyzje o zapytaniach (przepuść/zablokuj/przekieruj dokąd), liczniki i podział na domeny."""
import json, os, random, re, shutil, sqlite3, subprocess, sys, time
D, TMP = map(os.path.abspath, sys.argv[1:3]); N = int(sys.argv[3]) if len(sys.argv) > 3 else 6000; H = os.path.dirname(os.path.abspath(__file__)); REPO = os.path.abspath(os.path.join(H, "..", "..", "..", ".."))
hp, hr = os.path.join(TMP, "py"), os.path.join(TMP, "rs")
for h, s, n in ((hp, "py-build", "build-1"), (hr, "rs-build", "rust-build-1")): shutil.copytree(os.path.join(D, s), os.path.join(h, ".luna_adblock", n))
os.environ.update(USERPROFILE=TMP, HOME=TMP, QT_QPA_PLATFORM="offscreen"); sys.path.insert(0, REPO)
import adblock
from adblock import scriptlets
from urllib.parse import unquote
from PyQt6.QtCore import QUrl
from PyQt6.QtWidgets import QApplication
from PyQt6.QtWebEngineCore import QWebEngineProfile, QWebEngineUrlRequestInfo as I
app = QApplication([sys.argv[0], "--webEngineArgs", "--disable-gpu"]); rnd = random.Random(7); ENC = QUrl.ComponentFormattingOption.EncodeUnicode
q = json.load(open(os.path.join(D, "zapytania.json"))); con = sqlite3.connect(os.path.join(D, "py-build", "site.db")); keys = [k for k, in con.execute("SELECT key FROM site") if re.fullmatch(r"(>>)?[a-z0-9.-]+\.[a-z*]+", k)]
hosts = ["www.youtube.com", "m.youtube.com", "www.google.co.uk", "localhost", "192.168.0.1", "www.wp.pl"]
while len(hosts) < N: k = rnd.choice(keys).removeprefix(">>").replace(".*", rnd.choice([".com", ".co.uk", ".pl", ".de"])); hosts.append(rnd.choice(["", "", "www.", "a.b."]) + k if rnd.random() < .8 else rnd.choice(q)[1])
hosts = [[h, "https://%s/%s" % (h, rnd.choice(["", "sklep/", "search?q=1"]))] for h in hosts if h]
sites = [adblock.base_domain(r[2]) for r in q]; allow = sorted(set(rnd.sample(sites, 40))); exc = {rnd.choice(sites): sorted({adblock.base_domain(rnd.choice(q)[1]) for _ in range(30)}) for _ in range(300)}
for r in rnd.sample(q, 300): exc.setdefault(adblock.base_domain(r[2]), []).append(adblock.base_domain(r[1]))
T = I.ResourceType; qt = {}   # numer RT -> typy Qt
for v, rt in adblock._RT.items(): qt.setdefault(rt, []).append(v)
reqs, infos = [], []
class Info:
    def __init__(s, u, fp, ini, m, t, dl): s.u, s.fp, s.i, s.m, s.t, s.dl, s.r = u, fp, ini, m, t, dl, ""
    def requestUrl(s): return s.u
    def firstPartyUrl(s): return s.fp
    def initiator(s): return s.i
    def requestMethod(s): return s.m.encode()
    def resourceType(s): return T(s.t)
    def isDownload(s): return s.dl
    def block(s, x): s.r = "blok"
    def redirect(s, u): s.r = bytes(u.toEncoded()).decode()
for url, host, fp, rt, m in q:
    if rt == 13: rt = rnd.choice([1, 2, 9])
    if rnd.random() < .05: m = "HEAD"; rt = 9
    u = QUrl(url); f = QUrl("https://" + fp + "/"); ini = "SCHEMAT" if rnd.random() < .003 else "https"; t = rnd.choice(qt[rt]); dl = rnd.random() < .05
    if not u.isValid(): continue
    infos.append(Info(u, f, QUrl((adblock.SCHEME if ini == "SCHEMAT" else ini) + "://l/"), m, t, dl)); reqs.append([bytes(u.toEncoded()).decode(), u.scheme(), u.host(ENC), f.host(ENC), ini, m, rt, t in adblock._WORKERS, dl])
json.dump({"allow": allow, "exc": exc, "hosts": hosts, "req": reqs}, open(os.path.join(TMP, "we.json"), "w"))
exe = os.environ.get("LUNA_KLEJ") or os.path.join(REPO, "rust", "target", "luna-adblock", "release", "examples", "klej.exe"); t0 = time.time()
subprocess.run([exe, "--zrodla", hr, os.path.join(TMP, "we.json"), os.path.join(TMP, "wy.json")], check=True, stderr=subprocess.DEVNULL); R = json.load(open(os.path.join(TMP, "wy.json"), encoding="utf-8")); print("Rust: %.1f s, decyzja z obsługą (mediana, średnia, p99 ns): %s" % (time.time() - t0, R["ns"]))
class Store:
    settings = {"shield_allow": allow, "shield_exc": exc}
    def feature(self, n): return True
    def save_soon(self): pass
ab = adblock.AdBlock(Store(), home=hp); assert ab.net is not None; prof = QWebEngineProfile(app); ab.install(prof)
norm = lambda s: s.replace(adblock.SR, "SR/").replace(adblock.SCHEME, "SCHEMAT").replace(scriptlets.SECRET, "SEKRET"); bad = {}; n = {}
def eq(k, a, b, c): 
    n[k] = n.get(k, 0) + 1
    if a != b: bad.setdefault(k, []).append((c, a, b))
for (h, u), r in zip(hosts, R["hosts"]): eq("skrypty hosta", [[w, norm(s)] for w, s in ab._host_sources(h, u)], r, h)
ts, kinds, texts = [], {}, 0
for i, x, r in zip(infos, reqs, R["req"]):
    t = time.perf_counter_ns(); ab._intercept(i, prof); ts.append(time.perf_counter_ns() - t); a = norm(i.r); k = "przepuść" if not a else "blok" if a == "blok" else "strona blokady" if "/blocked?" in a else "zasób" if a.startswith("SR/") else "usunięty parametr"; kinds[k] = kinds.get(k, 0) + 1
    if k == "strona blokady" and a != r: texts += 1; a, r = a.split("&f=")[0], r.split("&f=")[0]   # inny z kilku pasujących filtrów (kolejność w Pythonie jest losowa)
    eq("decyzja", a, r, x)
eq("liczniki", ab.blocked, R["blocked"], ""); eq("podział na domeny", ab.by_domain, R["by"], ""); eq("suma", ab.total, R["total"], ""); ts.sort()
print("Python: decyzja z obsługą (mediana, średnia, p99 ns):", [ts[len(ts) // 2], sum(ts) // len(ts), ts[len(ts) * 99 // 100]]); print("skryptów:", sum(len(x) for x in R["hosts"]), "| decyzje:", kinds, "| inny tekst filtra:", texts)
print("zgodne:", sum(n.values()) - sum(map(len, bad.values())), n); print("RÓŻNICE:", sum(map(len, bad.values())), {k: len(v) for k, v in bad.items()})
for k, v in bad.items():
    for x in v[:4]: print(k, *(str(y)[:700] for y in x), sep="\n   ")
sys.stdout.flush(); os._exit(bool(bad))
