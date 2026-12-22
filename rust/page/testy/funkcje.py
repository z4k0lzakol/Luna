# Porównanie różnicowe zwykłych funkcji: losowe wejścia → oryginał i examples/funkcje.   python funkcje.py KATALOG funkcje.exe [ile]
import json, os, random, subprocess, sys
D, EXE, N = sys.argv[1], sys.argv[2], int(sys.argv[3]) if len(sys.argv) > 3 else 6000; sys.argv = ["luna.py"]
assert "scratchpad" in os.path.expanduser("~").replace("\\", "/"), "tylko tymczasowy katalog domowy"
sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..")))
import luna
from luna import *
from pathlib import PureWindowsPath
R = random.Random(int(os.environ.get("ZIARNO", 7))); pick = R.choice
class Psl:   # prosta lista sufiksów, taka sama w examples/funkcje.rs
    data = 1; S = {"pl", "com", "com.pl", "github.io", "co.uk", "uk", "io"}
    def public_suffix(self, h):
        l = h.split(".")
        for i in range(len(l)):
            if ".".join(l[i:]) in self.S: return ".".join(l[i:])
        return l[-1]
    def registrable(self, h): s = self.public_suffix(h); return h if h == s else h[:-len(s) - 1].split(".")[-1] + "." + s
SHIELD.append(type("X", (), {"psl": Psl()}))
HOSTS = ["a.pl", "www.a.pl", "x.y.a.com.pl", "jan.github.io", "ewa.github.io", "github.io", "127.0.0.1", "127.0.0.1:81", "[::1]:8", "[v1.a]", "[v1.]", "[::1", "a]b[", "u:h@b.co.uk", "żółw.pl", "ＡＢ.pl", "a℀b.pl", "a:80", "", "YouTube.com", "m.youtube.com", "youtu.be", "notyoutube.com", "[fe80::1%eth0]", "[1.2.3.4]", "[::1]x", "a@[::1]", "x[::1]", "[::ffff:1.2.3.4]", "[1::2::3]", "[fe80::1%]"]
SCH = ["http://", "https://", "HTTP://", "ftp://", "file:///", "file://", "//", "", "mailto:", "javascript:", "data:", "about:", "x+y.z-1://", "1a://", "ż://", "http:", "http:/", "ws://", "  \x01https://", "blob:https://", ":"]
KEYS = ["utm_source", "UTM_Medium", "utm_", "utm_ż", "utm_a-b", "fbclid", "gclid", "si", "SI", "\u017fi", "spm", "_ga", "q", "a b", "%75tm_x", "utm%5Fx", "a+b", "ref_src", "refx", "igsh", "igshid ", "si%0A", "si%0A%0A", "%", "%zz", "%C5%BC", "%C5", "oly_1", "v", "ż", "", "a%00"]
VALS = ["1", "", "a=b", "%C5%BC%F0%9F", "zażółć", "a b", "+", "%2B", "dQw4w9WgXcQ", "x" * 11, "ąąąąąąąąąąą", "?", "/", "\t", "\n1", "é%E9"]
PATHS = ["", "/", "//", "///x", "/a/b", "a/b", "/watch", "/shorts/dQw4w9WgXcQ", "/live/abc-_defghi/x", "/embed/short", "/dQw4w9WgXcQ/", "/dQw4w9WgXcQxx", "/ż;a=1", "/a%2Fb/", "/x/y/z/"]
def url():
    if R.random() < .06: return "".join(pick("ab:/?#[]@%&=. żß\t\n\x00;+\\'\"<>") for _ in range(R.randrange(18)))
    s = pick(SCH) + pick(HOSTS) + pick(PATHS)
    if R.random() < .8: s += "?" + pick(["&", "&", "&&", ";"]).join(pick(KEYS) + pick(["=", "=", "=", ""]) + pick(VALS) for _ in range(R.randrange(5)))
    if R.random() < .3: s += "#" + pick(["x", "", "?utm_source=1", "a#b", "ż"])
    return s
def word(a, n): return "".join(pick(a) for _ in range(R.randrange(n)))
LC = list(LANGS) + list(luna._LANG_ALIAS) + ["pl-PL", "PL", "zh_TW", "zh-Hans-CN", "en_us", "ZH-cn", " de ", "", "xx", "mni-Mtei", "x-default", "İ", "nb-NO", "he-IL", "-", "_"]
NAMES = ["a.pdf", "a.tar.gz", "A.TAR.GZ", ".tar.gz", ".bashrc", ".a.b", "a.", "a..", "..a", "brak", "ż.x.y.z", "a.tar.gz.txt", "a. b", "tar.gz", "x.gz", "...a.b", "a .", "a.b.", ".x."]
def freen(name, k):   # treść DownloadManager._free_name
    class Q:
        def __init__(s, n): s.n = n
        def downloadDirectory(s): return "C:/zz/nie ma"
        def downloadFileName(s): return s.n
        def state(s): return QWebEngineDownloadRequest.DownloadState.DownloadInProgress
        def setDownloadFileName(s, n): s.n = n
    m = type("M", (), {"path": luna.DownloadManager.path, "_free_name": luna.DownloadManager._free_name})(); m.items = [Q(name)]
    for _ in range(k): q = Q(name); m._free_name(q); m.items.append(q)
    return m.items[-1].n
def dark(on, ex, u): DARK["on"] = on; DARK["except"] = set(ex); return luna.dark_for(u)
F = {"clean_url": clean_url, "clean_url_old": luna._clean_url_old, "key": Highlights.key, "origin_of": origin_of, "same_site": same_site, "youtube_id": luna.youtube_id, "lang_code": luna.lang_code, "lang_name": luna.lang_name, "fold": luna.fold,
     "error_page_js": luna.error_page_js, "net_error_text": lambda *a: list(luna.net_error_text(*a)), "error_icon": luna.error_icon_svg, "perm": lambda n: perm_name(QWebEnginePermission.PermissionType(n)), "free_name": freen, "dark": dark, "js_str": json.dumps, "unquote": urllib.parse.unquote, "qsl": lambda q, b: [list(x) for x in urllib.parse.parse_qsl(q, b)], "base_domain": luna.base_domain,
     "langs": lambda: [list(x) for x in sorted(LANGS.items(), key=lambda kv: luna.fold(kv[1]))]}
T = [["langs"]] + [["perm", i] for i in range(11)] + [["free_name", n, k] for n in NAMES for k in (1, 2, 3)]
for _ in range(N):
    u = url(); T += [["clean_url", u], ["clean_url_old", u], ["key", u], ["origin_of", u], ["youtube_id", u], ["same_site", u, pick([url(), u, pick(SCH[:2]) + pick(HOSTS)])]]
for _ in range(N // 3):
    T += [["same_site", pick(SCH[:3]) + pick(HOSTS[:8]), pick(SCH[:3]) + pick(HOSTS[:8])], ["lang_code", pick(LC)], ["lang_name", pick(LC)], ["unquote", word("ab%C5BC+ż2F", 12)], ["qsl", word("a=&%2+ż;", 12), pick([True, False])],
        ["fold", word("ŁłÓóżŻéÉẞßİıΣςÅ①ﬁ가 aZ", 9)], ["error_page_js", pick(["K", "a'\"</script>", "ż\u2028"]), url(), pick([-105, -106, -137, -102, -7, -118, -21, -100, -101, -109, -324, -20, -310, -107, -113, -150, -200, -202, -299, -300, -199, -1, 0, 5]), pick(["", "net::ERR_X", "<b>&'\""]), pick([True, False])],
        ["net_error_text", R.randrange(-340, 5), pick(["", "a.pl"]), pick([True, False])], ["error_icon", pick(["lock", "plug", "nie", "", "crash"]), "#fff"], ["dark", pick([True, True, False]), pick([[], ["a.pl"], ["a.com.pl", "github.io"]]), pick(SCH[:2]) + pick(HOSTS)], ["js_str", word("a\"\\/\n\t\x01\x7f<ż😀\u2028", 9)], ["base_domain", pick(HOSTS)]]
def call(t):
    try: return F[t[0]](*t[1:])
    except Exception as e: return "WYJĄTEK " + type(e).__name__
want = [call(t) for t in T]; i, o = os.path.join(D, "we.json"), os.path.join(D, "wy.json"); json.dump(T, open(i, "w", encoding="utf-8"), ensure_ascii=False)
subprocess.run([EXE, i, o], check=True); got = json.load(open(o, encoding="utf-8")); bad = {}
for t, a, b in zip(T, want, got):
    if a != b: bad.setdefault(t[0], []).append((t[1:], a, b))
for k, v in bad.items(): print(f"{k}: {len(v)} różnic"); [print("   ", repr(t)[:200], "\n      py  ", repr(a)[:300], "\n      rust", repr(b)[:300]) for t, a, b in v[:5]]
print(f"RAZEM: {len(T)} wywołań, {len(F)} funkcji, różnic {sum(map(len, bad.values()))}"); sys.stdout.flush(); os._exit(bool(bad))
