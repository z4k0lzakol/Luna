import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _rpc import call
sys.path.pop(0)

class RT: DOCUMENT, SUBDOCUMENT, STYLESHEET, SCRIPT, IMAGE, FONT, OBJECT, MEDIA, XHR, PING, WEBSOCKET, OTHER, POPUP = range(1, 14)
GHIDE, SHIDE, EHIDE, DOC, JS_OFF = 1, 2, 4, 8, 16
def compile_network(items, known_redirects=None):
    d = call("nf.compile", [[i[0], i[1], bool(i[2])] for i in items], sorted(known_redirects) if known_redirects is not None else None)
    d["sets"] = {k: tuple(v) for k, v in d["sets"].items()}
    return d
class NetEngine:
    @classmethod
    def from_dict(cls, d):
        e = cls(); e.i = d["id"]; e.st = d["stats"]; return e
    def match(self, url, host, fp_host, rtype, method="GET", fp_url=""):
        r = call("nf.match", self.i, url, host, fp_host, rtype, method, fp_url); return tuple(r) if r else None
    def page_flags(self, u, h): return call("nf.flags", self.i, u, h)
    def popup(self, u, h, o): return call("nf.popup", self.i, u, h, o)
    def stats(self):
        f, h = call("nf.stats", self.i); return dict(self.st, filters=f, hashed_hosts=h)
def _host_of(u): return call("nf.host_of", u)
def _host_span(u): return tuple(call("nf.host_span", u))
def _regex_tokens(s): return call("nf.regex_tokens", s)
