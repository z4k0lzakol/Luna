"""Tworzy src/tabele.rs z tabel oryginału w Pythonie (adblock/*.py) i src/nameprep.rs (stringprep, IDNA 2003).
Uruchamiać po zmianie tabel w Pythonie: python rust/adblock/tools/tabele.py"""
import json, os, stringprep, sys, types
HERE = os.path.dirname(os.path.abspath(__file__)); REPO = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
m = types.ModuleType("adblock"); m.__path__ = [os.path.join(REPO, "adblock")]; sys.modules["adblock"] = m
sys.dont_write_bytecode = True
from adblock import catalog, netfilter, resources, scriptlet_names as sn
def q(s):
    return "None" if s is None else json.dumps(s, ensure_ascii=False).replace("\\/", "/")
def opt(s): return "None" if s is None else "Some(%s)" % q(s)
def pairs(name, d, doc):
    return "/// %s\npub static %s: &[(&str, &str)] = &[\n%s\n];\n" % (doc, name, "\n".join("    (%s, %s)," % (q(a), q(b)) for a, b in d))
def names(name, s, doc):
    return "/// %s\npub static %s: &[&str] = &[\n%s\n];\n" % (doc, name, "\n".join("    %s," % q(a) for a in s))
o = ["// Plik tworzy tools/tabele.py z tabel adblock/*.py – nie zmieniać ręcznie.\n"]
o.append(pairs("REDIRECTS", netfilter.REDIRECT_ALIASES.items(), "alias (i nazwa kanoniczna) zasobu z filtrów → nazwa kanoniczna (netfilter.REDIRECT_ALIASES)"))
o.append(pairs("RES_ALIASES", resources.ALIASES.items(), "alias zasobu → nazwa kanoniczna (resources.ALIASES)"))
rows = []
for n, (mime, src) in resources._TABLE.items():
    body = "Src::Bytes(b\"%s\")" % "".join(chr(c) if 32 <= c < 127 and c not in (34, 92) else "\\x%02x" % c for c in src) if isinstance(src, bytes) else "Src::File(%s)" % q(src)
    rows.append("    (%s, %s, %s)," % (q(n), q(mime), body))
o.append("pub enum Src { Bytes(&'static [u8]), File(&'static str) }\n/// nazwa kanoniczna → typ MIME i treść albo plik z adblock/res (resources._TABLE)\npub static RES: &[(&str, &str, Src)] = &[\n%s\n];\n" % "\n".join(rows))
o.append("/// nazwa pliku biblioteki → [(sufiks hosta, fragment ścieżki, zasób)] (resources._LIBS)\n#[allow(clippy::type_complexity)]\npub static LIBS: &[(&str, &[(Option<&str>, Option<&str>, &str)])] = &[\n%s\n];\n" % "\n".join(
    "    (%s, &[%s])," % (q(f), ", ".join("(%s, %s, %s)" % (opt(a), opt(b), q(c)) for a, b, c in v)) for f, v in resources._LIBS.items()))
o.append(pairs("SN_ALIASES", sn.ALIASES.items(), "alias scriptletu → nazwa kanoniczna"))
o.append(names("SN_KNOWN", sorted(sn.KNOWN), "wszystkie nazwy kanoniczne scriptletów"))
o.append(names("SN_SUPPORTED", sorted(sn.SUPPORTED), "nazwy, które mają plik w adblock/js/scriptlets"))
o.append(names("SN_TRUSTED_ONLY", sorted(sn.TRUSTED_ONLY), "tylko z list zaufanych (nazwy i aliasy)"))
o.append("use crate::catalog::List;\npub static LISTS: &[List] = &[\n%s\n];\n" % "\n".join(
    "    List { id: %s, title: %s, desc: %s, url: %s, fallback: %s, homepage: %s, license: %s, expires_h: %d, trusted: %s, default_on: %s, includes: &[%s], kind: %s }," % (
        q(l["id"]), q(l["title"]), q(l["desc"]), q(l["url"]), opt(l["fallback"]), q(l["homepage"]), q(l["license"]), l["expires_h"], str(l["trusted"]).lower(),
        str(l["default_on"]).lower(), ", ".join(q(i) for i in l["includes"]), q(l["kind"])) for l in catalog.LISTS))
open(os.path.join(HERE, "..", "src", "tabele.rs"), "w", encoding="utf-8", newline="\n").write("\n".join(o))
# ---- nameprep
import warnings
def ranges(f):
    r = []; a = None
    for c in range(0x110001):
        v = c < 0x110000 and f(chr(c))
        if v and a is None: a = c
        if not v and a is not None: r.append((a, c - 1)); a = None
    return r
proh = lambda c: any(getattr(stringprep, "in_table_" + t)(c) for t in ("c12", "c22", "c3", "c4", "c5", "c6", "c7", "c8", "c9"))
mp = []
for c in range(0x80, 0x110000):
    ch = chr(c)
    v = "" if stringprep.in_table_b1(ch) else stringprep.map_table_b2(ch)
    if v != ch: mp.append((c, v))
def rr(n, r): return "pub static %s: &[(u32, u32)] = &[%s];\n" % (n, ", ".join("(0x%x, 0x%x)" % x for x in r))
o = ["// Tablice nameprep (RFC 3454) – plik tworzy tools/tabele.py.\n", rr("PROHIBITED", ranges(proh)), rr("RANDAL", ranges(stringprep.in_table_d1)), rr("LCAT", ranges(stringprep.in_table_d2)),
     "pub static MAP: &[(u32, &str)] = &[%s];\n" % ", ".join('(0x%x, "%s")' % (c, "".join("\\u{%x}" % ord(x) for x in v)) for c, v in mp)]
open(os.path.join(HERE, "..", "src", "nameprep.rs"), "w", encoding="utf-8", newline="\n").write("\n".join(o))
