"""Tworzy tests/dane/przypadki.json: wywołania z oryginalnych testów (dziennik LUNA_RPC_LOG z uruchom.sh) z wynikami policzonymi przez ORYGINALNY kod w Pythonie.
Użycie: python -B przypadki.py <dziennik.jsonl>. Odtwarza je `cargo test` (tests/przypadki.rs) – bez Pythona i bez Qt."""
import collections, json, os, sys, types, warnings; warnings.simplefilter("ignore")
HERE = os.path.dirname(os.path.abspath(__file__)); REPO = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
m = types.ModuleType("adblock"); m.__path__ = [os.path.join(REPO, "adblock")]; sys.modules["adblock"] = m
from adblock import catalog, compiler as c, cosmetic as cos, netfilter as nf, psl, resources as res, scriptlets as sl, scriptlet_names as sn
sl.SECRET = "SEKRET"; M = (1 << 64) - 1
def h64(b):
    mix = lambda a, x: ((a * x) & M) ^ ((a * x) >> 64); h = 0x9e3779b97f4a7c15 ^ ((len(b) * 0xa0761d6478bd642f) & M); n = len(b) // 8 * 8
    for i in range(0, n, 8): h = mix(h ^ int.from_bytes(b[i:i + 8], "little"), 0xe7037ed1a0b428db)
    return mix(h ^ int.from_bytes(b[n:], "little"), 0x8ebc6af09c88c6e3) ^ (((h << 29) | (h >> 35)) & M)
def short(v): s = json.dumps(v, ensure_ascii=False, separators=(",", ":")).encode("utf-8", "surrogatepass"); return {"h64": "%016x" % h64(s), "len": len(s)} if len(s) > 600 else v
def L(x): return list(x) if x is not None else None
def sel(s, f):
    try: return L(c.compile_selector(s, f))
    except c.Invalid: return {"err": "invalid"}
    except c.Unsupported: return {"err": "unsupported"}
def pre(t, inc):
    ask, st = [], {}
    def load(n):
        if n not in inc: ask.append(n)
        return inc.get(n)
    return {"lines": list(c.preprocess(t, load, st)), "ask": ask, "stats": st}
def build(ls, i, tr):
    b = c.Builder(); [b.add(l, i, tr) for l in ls]; return {"net": [x[0] for x in b.net], "site": [[k, json.loads(v)] for k, v in b.site_rows()], "cos": b.cos_dict(), "dropped": dict(b.dropped), "counts": b.counts, "detail": b.detail, "errors": b.errors}
hx = lambda r: [r[0], r[1].hex()] if r else None
F = {"nf.host_of": nf._host_of, "nf.host_span": lambda u: L(nf._host_span(u)), "nf.regex_tokens": lambda s: L(nf._regex_tokens(s)), "res.lib": lambda u, r=None: res.known_library(u, r), "res.get": lambda n: hx(res.get(n)), "res.canonical": res.canonical, "res.body": res.script_body, "res.default": res.default_for,
     "res.names": lambda: sorted(res.NAMES), "cos.tokens": lambda v: L(cos.parse_tokens(v)), "cos.host_script": cos.host_script, "cos.host_data": lambda e, f=0: cos.host_data(e, f), "c.selector": sel, "c.split_args": lambda s: L(c.split_args(s)), "c.eval_cond": c.eval_cond, "c.lowly_key": c.lowly_key, "c.preprocess": pre, "c.build": build,
     "c.safe_include": lambda n: c._safe_include_name(n), "c.valid_css": c.valid_css, "c.split_top": lambda s: L(c.split_top(s)), "sl.fake": lambda s, m="GET": hx(sl.fake_body(s, m)), "sn.canonical": sn.canonical, "sn.trusted": sn.is_trusted_only, "psl.parse": lambda t: dict(psl.parse(t)),
     "cat.include_url": lambda i, n: catalog.include_url(catalog.get(i), n), "cat.enabled": catalog.enabled_ids, "sl.build": lambda r, sr=None, _=True: sl.build([(a, b, t) for a, b, t in r], None, sr)}
seen, out, nets, wszystkie, stany, skip = set(), collections.OrderedDict(), [], [], [], collections.Counter(); P, C = [], None
def add(k, a, r): out.setdefault(k, []).append([a, short(r)])
for line in open(sys.argv[1], encoding="utf-8"):
    k, a = json.loads(line)
    if k == "#": wszystkie += nets; nets, P, C = [], [], None; stany.append([k, [], None]); continue
    if k == "nf.compile": d = nf.compile_network([tuple(x) for x in a[0]], frozenset(a[1]) if a[1] is not None else None); nets.append([a, d["stats"], nf.NetEngine.from_dict(d), []]); continue
    if k in ("nf.match", "nf.flags", "nf.popup"):
        n = nets[a[0]]; e = n[2]
        r = L(e.match(*a[1:])) if k == "nf.match" else e.page_flags(*a[1:]) if k == "nf.flags" else e.popup(*a[1:]); n[3].append([k, a[1:], r]); continue
    if k == "psl.new": P.append(psl.PSL(a[0])); stany.append([k, a, None]); continue
    if k in ("psl.suffix", "psl.registrable", "psl.keys") and a[0] < len(P): e = P[a[0]]; stany.append([k, a, L(e.entity_keys(a[1])) if k == "psl.keys" else e.public_suffix(a[1]) if k == "psl.suffix" else e.registrable(a[1])]); continue
    if k == "cos.load": cos.load(a[0]); stany.append([k, a, "pomiń"]); C = 1; continue
    if k in ("cos.lookup", "cos.lookup_json") and C: r = cos.generic_lookup(a[0], a[1]) if k == "cos.lookup" else cos.lookup_json(a[0], a[1]).decode(); r = L(r) if k == "cos.lookup" else r; stany.append([k, a, short(r)]); continue
    if k == "sl.build": a = [a[0], a[1], True]
    if k not in F: skip[k] += 1; continue
    s = json.dumps([k, a])
    if s not in seen:
        seen.add(s); r = F[k](*a)
        if k == "sl.fake" and r and r != F[k](*a): out.setdefault(k, []).append([a, {"losowe": [r[0], len(r[1])]}])   # losowa treść: porównujemy typ i długość
        else: add(k, a, r)
N = {}
for a, st, _, q in wszystkie + nets:
    s = json.dumps(a); x = N.setdefault(s, [a, st, []])
    for y in q:
        if y not in x[2]: x[2].append(y)
D = os.path.join(HERE, "..", "dane"); os.makedirs(D, exist_ok=True); json.dump({"proste": out, "silniki": list(N.values()), "stany": stany}, open(os.path.join(D, "przypadki.json"), "w", encoding="utf-8", newline="\n"), ensure_ascii=False, separators=(",", ":"))
print("proste:", {k: len(v) for k, v in out.items()}, sum(map(len, out.values()))); print("silniki:", len(N), "zapytań:", sum(len(x[2]) for x in N.values()), "| stany:", len(stany), "| pominięte (ścieżki plików, sekrety, tabele – sprawdza je uruchom.sh):", dict(skip), "|", os.path.getsize(os.path.join(D, "przypadki.json")) // 1024, "KB")
