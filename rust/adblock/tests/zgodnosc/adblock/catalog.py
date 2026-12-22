import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from _rpc import call
sys.path.pop(0)

LISTS = call("cat.lists"); BY_ID = {l["id"]: l for l in LISTS}; USER_ID, LUNA_ID = "user", "luna"
_h = lambda h: str(h or os.path.expanduser("~"))
def get(i): return BY_ID.get(i)
def include_url(l, n): return call("cat.include_url", l["id"], n)
def enabled_ids(m=None): return call("cat.enabled", m or {})
def lists_dir(home=None): return call("cat.path", "lists", "", "", _h(home))
def list_path(i, home=None): return call("cat.path", "list", i, "", _h(home))
def include_path(i, n, home=None): return call("cat.path", "include", i, n, _h(home))
def load_meta(home=None): return call("cat.load_meta", _h(home))
def save_meta(m, home=None): return call("cat.save_meta", m, _h(home))
def is_expired(i, m, now=None, home=None): return call("cat.expired", i, m, now, _h(home))
def next_expiry(ids, m, now=None): return call("cat.next", ids, m, now)
def build_config(ids, user="", home=None): return call("cat.config", ids, user, _h(home))
