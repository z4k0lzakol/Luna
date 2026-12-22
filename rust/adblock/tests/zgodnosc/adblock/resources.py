import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _rpc import call
sys.path.pop(0)

_TABLE = {k: (v[0], v[2] if v[2] else bytes.fromhex(v[1])) for k, v in call("res.table").items()}; NAMES = frozenset(call("res.names")); NONE = "none"
def canonical(n): return call("res.canonical", n or "")
ALIASES = {n: canonical(n) for n in NAMES if n not in _TABLE and n != NONE}
def get(n):
    r = call("res.get", n or ""); return (r[0], bytes.fromhex(r[1])) if r else None
def script_body(n): return call("res.body", n)
def default_for(rt, url=""): return call("res.default", rt, url)
def known_library(url, rt=None): return call("res.lib", url, rt)
