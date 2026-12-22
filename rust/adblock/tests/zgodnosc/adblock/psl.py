import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _rpc import call
sys.path.pop(0)

import marshal
def parse(t): return call("psl.parse", t)
class PSL:
    def __init__(self, data=None): self.data = data or None; self.i = call("psl.new", data)
    @classmethod
    def load(cls, path):
        try: return cls(marshal.loads(open(path, "rb").read()))   # psl.bin zapisany przez test
        except Exception: pass
        p = cls.__new__(cls); p.i, ok = call("psl.load", str(path)); p.data = {} if ok else None; return p
    def public_suffix(self, h): return call("psl.suffix", self.i, h)
    def registrable(self, h): return call("psl.registrable", self.i, h)
    def entity_keys(self, h): return call("psl.keys", self.i, h)
