# Porównuje kroki.json obu wersji (stany okien, dzienniki, pliki danych).   python kroki.py KATALOG_PYTHON KATALOG_RUST
import json, re, sys, time
a, b = (json.load(open(d + "/kroki.json", encoding="utf-8")) for d in sys.argv[1:3]); teraz = time.time(); zle = n = 0
czas = lambda x: abs(x - teraz) < 7200 or int(x) == 1767441845   # prawdziwa albo zamrożona chwila testu
def T(s):   # chwila uruchomienia testu → „T”, kod 2FA → „KOD”
    s = re.sub(r"\b1[78]\d{8}\b(?!\d)", lambda m: "T" if czas(int(m[0])) else m[0], s); return re.sub(r"(Bieżący kod: )\d{3} \d{3} \(ważny \d+ s\)", r"\1KOD", s)
def norm(x):
    if isinstance(x, dict): return {T(k): norm(v) for k, v in x.items()}
    if isinstance(x, list): return [norm(v) for v in x]
    if isinstance(x, str): return T(x)
    return "T" if isinstance(x, (int, float)) and not isinstance(x, bool) and czas(x) else x
def rozne(p, q, sc=""):
    if type(p) != type(q) and not (isinstance(p, (int, float)) and isinstance(q, (int, float))): return [(sc, p, q)]
    if isinstance(p, dict): return [d for k in {**p, **q} for d in rozne(p.get(k, "–brak–"), q.get(k, "–brak–"), f"{sc}.{k}")]
    if isinstance(p, list): return ([(sc + ".len", len(p), len(q))] if len(p) != len(q) else []) + [d for i, (x, y) in enumerate(zip(p, q)) for d in rozne(x, y, f"{sc}[{i}]")]
    return [] if p == q else [(sc, p, q)]
CELOWE = {("animacje", 7), ("animacje", 12)}   # luna.py animuje dalej zamknięty przewodnik, Rust zatrzymuje
for k in {**a, **b}:
    x, y = a.get(k, []), b.get(k, []); ile = 0
    if len(x) != len(y): print(k, "kroków", len(x), len(y)); zle += 1
    for i, (p, q) in enumerate(zip(x, y)):
        n += 1; d = rozne(norm(p), norm(q)); zle += bool(d) and (k, i) not in CELOWE
        for sc, m, r in d[:3]:
            if isinstance(m, str) and isinstance(r, str) and len(m) > 200: j = next((j for j, (x_, y_) in enumerate(zip(m, r)) if x_ != y_), min(len(m), len(r))); m, r = repr(m[max(0, j - 60):j + 90]), repr(r[max(0, j - 60):j + 90])
            ile += 1
            if ile <= 6: print(f"{k}[{i}] {str(p[0])[:80]} {sc}\n  py   {str(m)[:300]}\n  rust {str(r)[:300]}")
wyj = sum(1 for v in a.values() for s in v for l in s[1]["log"] if l and l[0] == "wyjątek"); print(f"KROKI: ciągów {len(a)}, porównanych stanów {n}, różnych {zle}; wyjątków w Pythonie {wyj}")
