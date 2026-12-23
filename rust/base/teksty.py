# Przepisuje stałe z luna.py (style, skrypty stron, teksty, listy, słowniki) do base/src/txt.rs – co do znaku.
#   python teksty.py      (uruchamiać po każdej zmianie stałych w luna.py)
import ast, json, os, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
t = tempfile.mkdtemp(); os.environ["USERPROFILE"] = os.environ["HOME"] = t; os.environ["QT_QPA_PLATFORM"] = "offscreen"
sys.path.insert(0, ROOT); sys.argv = ["luna.py"]
import luna
names = []
for n in ast.parse(open(os.path.join(ROOT, "luna.py"), encoding="utf-8").read()).body:
    if isinstance(n, ast.Assign): names += [x.id for x in n.targets if isinstance(x, ast.Name)]
def raw(s):
    h = "#"
    while '"' + h in s: h += "#"
    return f'r{h}"{s}"{h}'
def tup(o):
    if isinstance(o, dict): return {str(k) if not isinstance(k, str) else k: tup(v) for k, v in o.items()}
    if isinstance(o, (set, frozenset)): return sorted(tup(x) for x in o)
    if isinstance(o, (list, tuple)): return [tup(x) for x in o]
    if o is None or isinstance(o, (str, int, float, bool)): return o
    raise TypeError(type(o))
out, js, skip = [], [], []
# Funkcje, które ma tylko wersja w Rust: po której funkcji, nazwa, opis, domyślnie. luna.py pomija nieznane wpisy w ustawieniach.
TYLKO_RUST = {"animations": {"window_animations": ("Animacje okien", "Płynne otwieranie i zamykanie okien, przejścia między stronami ustawień i ruch przełączników. Działa, gdy animacje interfejsu są włączone.", True)}}
for n in dict.fromkeys(names):
    v = getattr(luna, n, None)
    if n == "FEATURES": v = {k: x for f, w in v.items() for k, x in {f: w, **TYLKO_RUST.get(f, {})}.items()}
    if n in ("PW_KEY", "PROFILE") or n.startswith("_") and not isinstance(v, (str, dict, list, tuple, set)): skip.append(n); continue
    if isinstance(v, bool): out.append(f"pub const {n}: bool = {str(v).lower()};")
    elif isinstance(v, str):
        if t.replace("\\", "/") in v.replace("\\", "/") or luna.PW_KEY in v: skip.append(n); continue
        assert "\r" not in v, n; out.append(f"pub const {n}: &str = {raw(v)};")
    elif isinstance(v, int): out.append(f"pub const {n}: i64 = {v};")
    elif isinstance(v, float): out.append(f"pub const {n}: f64 = {v!r};")
    elif isinstance(v, (dict, list, tuple, set, frozenset)) and v:
        try: js.append(f"    /// Dane `{n}` z luna.py.\n    pub fn {n}() = {raw(json.dumps(tup(v), ensure_ascii=False))};")
        except TypeError: skip.append(n)
    else: skip.append(n)
open(os.path.join(HERE, "src", "txt.rs"), "w", encoding="utf-8", newline="\n").write(
    "//! Wygenerowane przez teksty.py z luna.py – nie edytować.\n#![allow(non_snake_case)]\nuse luna_core::V;\n"
    "macro_rules! dane { ($($(#[$m:meta])* pub fn $n:ident() = $s:expr;)*) => { $($(#[$m])* pub fn $n() -> V { thread_local! { static D: V = V::parse($s).unwrap(); } D.with(|d| d.clone()) })* } }\n"
    + "\n".join(out) + "\ndane! {\n" + "\n".join(js) + "\n}\n")
print(len(out), "stałych,", len(js), "danych; pominięte:", " ".join(skip))
