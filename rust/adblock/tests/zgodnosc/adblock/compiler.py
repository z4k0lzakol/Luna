import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _rpc import call
sys.path.pop(0)

import json, marshal, sqlite3
class Invalid(ValueError): pass
class Unsupported(ValueError): pass
def eval_cond(e): return call("c.eval_cond", e)
def _safe_include_name(n): return call("c.safe_include", n)
def preprocess(text, load_include=None, stats=None):
    inc = {}
    while True:
        r = call("c.preprocess", text, inc); new = [n for n in r["ask"] if n not in inc]
        if not new or load_include is None: break
        for n in new: inc[n] = load_include(n)
    if stats is not None: stats.update(r["stats"])
    return r["lines"]
def split_args(s): return call("c.split_args", s)
def valid_css(s): return call("c.valid_css", s)
def lowly_key(s): return call("c.lowly_key", s)
def split_top(s): return call("c.split_top", s)
def compile_selector(s, forced=False):
    r = call("c.selector", s, forced)
    if isinstance(r, dict): raise (Invalid if r["err"] == "invalid" else Unsupported)(s)
    return tuple(r)
class Builder:
    def __init__(self): self.l = []; self.a = ("t", False); self.r = None
    def add(self, line, list_id, trusted): self.l.append(line); self.a = (list_id, trusted); self.r = None
    def _g(self):
        if self.r is None: self.r = call("c.build", self.l, *self.a)
        return self.r
    net = property(lambda s: [(t, s.a[0], s.a[1]) for t in s._g()["net"]]); dropped = property(lambda s: s._g()["dropped"])
    def site_rows(self): return [(k, json.dumps(v)) for k, v in self._g()["site"]]
    def cos_dict(self): return self._g()["cos"]
def compile_lists(cfg, out, ld=None, netfilter=None): raise NotImplementedError
def main(argv=None):
    a = sys.argv[1:] if argv is None else argv; r = call("c.main", *a)
    if r == 0:   # test czyta pliki w formacie Pythona – dopisz je z danych wersji w Rust
        d = call("c.read_build", a[1]); marshal.dump(d["cos"], open(os.path.join(a[1], "cos.bin"), "wb")); con = sqlite3.connect(os.path.join(a[1], "site.db"))
        con.execute("CREATE TABLE site(key TEXT PRIMARY KEY, data TEXT)"); con.executemany("INSERT INTO site VALUES(?,?)", d["rows"]); con.commit(); con.close()
        for x, y in (("net.luna", "net.bin"), ("psl.luna", "psl.bin")):
            if os.path.isfile(os.path.join(a[1], x)): open(os.path.join(a[1], y), "wb").write(open(os.path.join(a[1], x), "rb").read())
    sys.exit(r)
