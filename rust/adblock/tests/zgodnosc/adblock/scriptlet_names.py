import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _rpc import call
sys.path.pop(0)

_t = call("sn.tables"); ALIASES = _t["ALIASES"]; KNOWN, SUPPORTED, TRUSTED_ONLY = (frozenset(_t[k]) for k in ("KNOWN", "SUPPORTED", "TRUSTED_ONLY"))
def canonical(n): return call("sn.canonical", n)
def is_trusted_only(n): return call("sn.trusted", n)
