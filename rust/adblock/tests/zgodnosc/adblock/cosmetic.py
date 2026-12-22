import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _rpc import call
sys.path.pop(0)

WORLD_ID = 7; GHIDE, SHIDE, EHIDE, DOC = 1, 2, 4, 8; MAX_TOKENS = 4096
_l = lambda x: sorted(x) if isinstance(x, (set, frozenset)) else list(x or ())
def load(c): return call("cos.load", c)
def generic_lookup(t, un=()): return call("cos.lookup", t, _l(un))
def parse_tokens(v): return call("cos.tokens", v)
def lookup_json(q, un=()): return call("cos.lookup_json", q, _l(un)).encode()
def host_data(rows, flags=0): return call("cos.host_data", [r.decode() if isinstance(r, bytes) else r for r in rows], flags)
def host_script(h, d): return call("cos.host_script", h, d)
def static_script(c=None): return call("cos.static", {k: _l(v) if k != "sr" else v for k, v in (c or {}).items()})
