import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _rpc import call
sys.path.pop(0)

SECRET = call("sl.secret"); _here = os.path.dirname(os.path.abspath(__file__)); SCRIPTLET_DIR = os.path.join(_here, "js", "scriptlets")
def configure(sr=None):
    if sr is not None: call("sl.configure", sr)
def available(): return set(call("sl.available"))
def _load(n): return (call("sl.strip", open(os.path.join(SCRIPTLET_DIR, n + ".js"), encoding="utf-8").read()), []) if n in available() else None
def build(rules, host=None, sr=None): return call("sl.build", [[r[0], [str(a) for a in r[1] or ()], bool(r[2]) if len(r) > 2 else False] for r in rules], sr)
def fake_body(spec, method="GET"):
    if not isinstance(spec, str): return None
    r = call("sl.fake", spec, method); return (r[0], bytes.fromhex(r[1])) if r else None
