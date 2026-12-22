# Generator połączenia Rust ↔ Qt: z opisów klas PyQt6 (*.pyi) i listy metod używanych przez luna.py tworzy
# cpp/gen_*.cpp (funkcje extern "C") oraz src/gen.rs (klasy Qt w Rust, z dziedziczeniem przez Deref).
#   python gen.py            – pełne wygenerowanie; funkcje z pliku pomin.txt są pomijane
import ast, collections, glob, importlib, os, re, sys
import PyQt6

HERE = os.path.dirname(os.path.abspath(__file__))
LUNA = os.path.join(HERE, "..", "..", "luna.py")
PQ = os.path.dirname(PyQt6.__file__)
MODS = ["QtCore", "QtGui", "QtWidgets", "QtNetwork", "QtSvg", "QtMultimedia", "QtPrintSupport", "QtWebEngineCore", "QtWebEngineWidgets"]
SKIP = set()
if os.path.exists(os.path.join(HERE, "pomin.txt")):
    SKIP = {l.split("#")[0].strip() for l in open(os.path.join(HERE, "pomin.txt"), encoding="utf-8")} - {""}

src = open(LUNA, encoding="utf-8").read()
tree = ast.parse(src)
used = {n.attr for n in ast.walk(tree) if isinstance(n, ast.Attribute)}
used |= {k.arg for n in ast.walk(tree) if isinstance(n, ast.Call) for k in n.keywords if k.arg}
names = {n.id for n in ast.walk(tree) if isinstance(n, ast.Name)}
EXTRA_M = {"deleteLater", "setParent", "parentWidget", "objectName", "setObjectName", "isValid", "toString", "count", "exec", "quit", "delete"}
used |= EXTRA_M
VIRT = ["eventFilter", "acceptNavigationRequest", "javaScriptConsoleMessage", "resizeEvent", "closeEvent", "showEvent", "contextMenuEvent",
        "createWindow", "paintEvent", "mouseMoveEvent", "hideEvent", "wheelEvent", "sizeHint", "minimumSizeHint", "dragEnterEvent",
        "dragMoveEvent", "dragLeaveEvent", "dropEvent", "enterEvent", "leaveEvent", "mousePressEvent", "keyPressEvent", "mouseReleaseEvent",
        "mouseDoubleClickEvent", "createHandle", "event", "tabSizeHint", "minimumTabSizeHint", "initStyleOption", "moveEvent", "changeEvent",
        "paint", "done", "interceptRequest"]
MANUAL = {"QThread", "QByteArray", "QVariant", "pyqtSignal", "QIODeviceBase", "QStandardPaths"}   # obsługiwane ręcznie

cls, mod_of, enums = {}, {}, {}
for m in MODS:
    for c in ast.parse(open(os.path.join(PQ, m + ".pyi"), encoding="utf-8").read()).body:
        if isinstance(c, ast.ClassDef):
            cls[c.name] = c; mod_of[c.name] = m
def bases(c):
    return [b for b in (ast.unparse(x).split(".")[-1] for x in cls[c].bases) if b in cls]
def chain(c):
    out = [c]
    for b in bases(c):
        out += chain(b)
    return out
for c, n in cls.items():
    for e in n.body:
        if isinstance(e, ast.ClassDef) and any("enum" in ast.unparse(b) for b in e.bases):
            enums[f"{c}.{e.name}"] = c
need = {c for c in cls if c in names} | {"QEvent", "QPaintEvent", "QMouseEvent", "QKeyEvent", "QResizeEvent", "QWheelEvent", "QCloseEvent",
        "QShowEvent", "QHideEvent", "QEnterEvent", "QDragEnterEvent", "QDragMoveEvent", "QDragLeaveEvent", "QDropEvent", "QContextMenuEvent",
        "QMoveEvent", "QStyleOptionViewItem", "QModelIndex", "QStyleOption", "QWebEngineScriptCollection", "QWebEngineCookieStore", "QWebEngineHistory",
        "QWebEngineHistoryItem", "QWebEngineUrlRequestInfo", "QWebEngineFrame", "QScreen", "QClipboard", "QLayout", "QLayoutItem", "QStyle",
        "QHeaderView", "QWebEngineDesktopMediaRequest", "QWebEngineNewWindowRequest", "QWebEngineNotification", "QWebEngineFullScreenRequest",
        "QWebEngineCertificateError", "QWebEngineFindTextResult", "QAbstractItemModel", "QItemSelectionModel", "QTextDocument", "QTextCursor"}
need = {b for c in need for b in chain(c)} - MANUAL - {"Qt"}
order = [c for c in cls if c in need]

def is_obj(c): return "QObject" in chain(c)
def is_val(c):
    if is_obj(c): return False
    for f in cls[c].body:
        if isinstance(f, ast.FunctionDef) and f.name == "__init__" and len(f.args.args) == 2 and f.args.args[1].annotation is not None:
            if ast.unparse(f.args.args[1].annotation).split("|")[0].strip().strip("'").split(".")[-1] == c:
                return True
    return c in {"QIcon", "QModelIndex", "QDateTime", "QBrush", "QCursor", "QKeySequence", "QEasingCurve", "QTextCursor", "QFont", "QPen", "QUrlQuery", "QTextCharFormat", "QWebEngineScript", "QWebEngineHistoryItem", "QWebEngineFindTextResult", "QWebEnginePermission",
                 "QWebEngineFrame", "QWebEngineCertificateError", "QWebEngineFullScreenRequest"}
NOCOPY = {"QLayoutItem", "QPainter", "QListWidgetItem", "QTreeWidgetItem", "QStyleOption", "QStyleOptionViewItem", "QEvent"}
VAL = {c for c in order if is_val(c) and not (set(chain(c)) & {"QEvent"}) and c not in NOCOPY}

class T:   # typ: k = rodzaj, c = klasa / C++
    def __init__(s, k, c=None, a=None): s.k, s.c, s.a = k, c, a
def ty(ann, me):
    a = ann.strip().strip("'").strip()
    a = re.sub(r"\bPyQt6\.", "", a)
    opt = False
    parts = [p.strip().strip("'") for p in re.split(r"\|(?![^\[]*\])", a)]
    if "None" in parts and len(parts) > 1:
        parts.remove("None"); opt = True
    if set(parts) >= {"bytes", "bytearray"}: return T("bytes")
    a = parts[0]
    if a in ("QByteArray", "QtCore.QByteArray", "bytes"): return T("bytes")
    if a in ("int", "float", "bool", "str"): return T(a)
    if a == "None": return T("void")
    if a in ("typing.Any",): return T("any")
    if a in ("PYQT_SLOT", "QtCore.PYQT_SLOT"): return T("cb", a=[])
    m = re.match(r"collections\.abc\.Callable\[\[(.*)\], None\]$", a)
    if m:
        inner = [x for x in re.split(r", (?![^\[]*\])", m[1]) if x]
        ts = [ty(x, me) for x in inner]
        return T("cb", a=ts) if all(ts) else None
    m = re.match(r"(?:list|collections\.abc\.Iterable)\[(.*)\]$", a)
    if m:
        t = ty(m[1], me)
        if t is None: return None
        if t.k == "str": return T("strs")
        if t.k in ("obj", "val", "ptr"): return T("list", a=t)
        return None
    a = a.split(".")
    if a[0] in MODS: a = a[1:]
    n = a[-1]
    if len(a) == 1 and n in cls:
        if n not in need: return None
        if is_obj(n): return T("obj", n)
        if n in VAL: return T("val" if not opt else "ptr", n)
        return T("ptr" if opt else "ref", n)
    for base in ([".".join(a)] if len(a) > 1 else [f"{b}.{n}" for b in chain(me)] if me in cls else []):
        if base in enums: return T("enum", base.replace(".", "::"))
    if len(a) == 2 and a[0] in cls:
        for b in chain(a[0]):
            if f"{b}.{n}" in enums: return T("enum", f"{b}::{n}")
    return None

def cty_sig(s, me):   # typ z sygnatury sygnału C++
    s = s.strip().replace("const ", "").rstrip("&").strip()
    if s in ("int", "qint64", "qlonglong", "uint", "quint64"): return T("int")
    if s in ("double", "qreal", "float"): return T("float")
    if s == "bool": return T("bool")
    if s == "QString": return T("str")
    if s == "QStringList": return T("strs")
    if s == "QByteArray": return T("bytes")
    p = s.endswith("*"); b = s.rstrip("*").strip()
    if not p and b in need and b not in VAL and not is_obj(b): return T("ref", b)
    if b in cls and b in need: return T("obj" if is_obj(b) else "ptr" if p or b not in VAL else "val", b)
    if "::" in b:
        c, n = b.split("::", 1)
        for x in (chain(c) if c in cls else []):
            if f"{x}.{n.rstrip('s')}" in enums or f"{x}.{n}" in enums: return T("enum", b)
    return None

CPP, RS, EXT = collections.defaultdict(list), [], []
def cident(c): return f"L_{c}" if c in SUB else c
SUB = {"QWidget", "QFrame", "QDialog", "QMainWindow", "QLabel", "QPushButton", "QCheckBox", "QScrollArea", "QSplitter",
       "QSplitterHandle", "QTabBar", "QStackedWidget", "QObject", "QStyledItemDelegate", "QWebEnginePage", "QWebEngineView", "QToolButton",
       "QListWidget", "QLineEdit", "QWebEngineUrlRequestInterceptor", "QMenu", "QPlainTextEdit", "QTreeWidget", "QComboBox"} & need

def cin(t, i, soft):   # C++: deklaracja parametru, wyrażenie
    v = f"a{i}"
    k = t.k
    if k == "int": return f"long long {v}", (f"(int){v}" if not soft else f"AnyInt{{{v}}}")
    if k == "enum": return f"long long {v}", f"static_cast<{t.c}>({v})" if not soft else f"AnyInt{{{v}}}"
    if k == "float": return f"double {v}", v
    if k == "bool": return f"int {v}", f"({v}!=0)"
    if k == "str": return f"const char*{v}, size_t n{i}", f"QString::fromUtf8({v},n{i})" if not soft else f"Str{{QByteArray({v},n{i})}}"
    if k == "bytes": return f"const char*{v}, size_t n{i}", f"QByteArray({v},n{i})"
    if k == "strs": return f"const char*{v}, size_t n{i}", f"unlist({v},n{i})"
    if k == "any": return f"const char*{v}, size_t n{i}", f"fromjson({v},n{i})"
    if k == "ptr" and soft and t.c in VAL: return f"void*{v}", f"*({t.c}*){v}"
    if k == "obj" or k == "ptr": return f"void*{v}", (f"({t.c}*){v}")
    if k in ("val", "ref"): return f"void*{v}", f"*({t.c}*){v}"
    if k == "cb": return f"void*{v}, CB f{i}, DR d{i}", f"mk{len(t.a)}<{','.join(cbt(x, soft) for x in t.a)}>({v},f{i},d{i})" if t.a else f"mk0({v},f{i},d{i})"
    return None
def cbt(t, soft=False):
    if soft and t.k == "ptr" and t.c in VAL: return f"const {t.c}&"
    return {"int": "int", "float": "double", "bool": "bool", "str": "const QString&", "bytes": "const QByteArray&", "strs": "const QStringList&", "any": "const QVariant&"}.get(t.k) or \
        (f"{t.c}*" if t.k in ("obj", "ptr") else f"const {t.c}&" if t.k in ("val", "ref") else t.c if t.k == "enum" else "void")
def cout(t, e):
    k = t.k
    if k == "void": return "void", f"{e};"
    if k in ("int", "enum"): return "long long", f"return (long long)({e});"
    if k == "float": return "double", f"return {e};"
    if k == "bool": return "int", f"return {e}?1:0;"
    if k == "str": return "void*", f"return new QString({e});"
    if k == "bytes": return "void*", f"return new QByteArray({e});"
    if k == "strs": return "void*", f"return new QString({e}.join(QChar(0)));"
    if k == "any": return "void*", f"return new QString(tojson({e}));"
    if k == "obj": return "void*", f"return reg((QObject*)({e}));"
    if k == "ptr": return "void*", f"return (void*)({e});"
    if k == "ref": return "void*", f"return (void*)&({e});"
    if k == "val": return "void*", f"return new {t.c}({e});"
    if k == "list":
        return "void*", f"return packlist({e});" if t.a.k != "val" else f"return packvals({e});"
RT = {"int": "i64", "enum": "i64", "float": "f64", "bool": "bool", "str": "String", "bytes": "Vec<u8>", "strs": "Vec<String>", "any": "Json"}
def rin(t, i):   # Rust: parametr, przekazanie, extern
    v = f"a{i}"; k = t.k
    if k in ("int", "enum"): return f"{v}: i64", v, "i64"
    if k == "float": return f"{v}: f64", v, "f64"
    if k == "bool": return f"{v}: bool", f"{v} as i32", "i32"
    if k == "str": return f"{v}: &str", f"{v}.as_ptr(), {v}.len()", "*const u8, usize"
    if k == "bytes": return f"{v}: &[u8]", f"{v}.as_ptr(), {v}.len()", "*const u8, usize"
    if k == "strs": return f"{v}: &[&str]", f"{v}.as_ptr(), {v}.len()", "*const u8, usize"
    if k == "any": return f"{v}: &Json", f"{v}.as_ptr(), {v}.len()", "*const u8, usize"
    if k == "ptr" and t.c in VAL: return f"{v}: &{t.c}", f"{v}.0", "P"
    if k in ("obj", "ptr", "ref"):
        if t.c == "QPaintDevice": return f"{v}: &dyn PaintDevice", f"{v}.device()", "P"
        return f"{v}: impl Ptr<{t.c}>", f"{v}.p()", "P"
    if k == "val": return f"{v}: &{t.c}", f"{v}.0", "P"
    if k == "cb": return f"{v}: impl Fn({', '.join(rout(x) for x in t.a)}) + 'static", None, "P, Cb, Dr"
def rout(t):
    if t.k in RT: return RT[t.k]
    if t.k in ("obj", "ptr", "val", "ref"): return t.c
    if t.k == "list": return f"Vec<{t.a.c}>"
    return "()"
def rret(t, e):
    k = t.k
    if k == "void": return f"unsafe {{ {e}; }}"
    if k in ("int", "enum", "float"): return f"unsafe {{ {e} }}"
    if k == "bool": return f"unsafe {{ {e} != 0 }}"
    if k == "str": return f"take_str(unsafe {{ {e} }})"
    if k == "bytes": return f"take_bytes(unsafe {{ {e} }})"
    if k == "strs": return f"split0(take_str(unsafe {{ {e} }}))"
    if k == "any": return f"parse_json(&take_str(unsafe {{ {e} }}))"
    if k == "ptr" and t.c in VAL: return f"{t.c}(unsafe {{ {e} }}).lend()"
    if k in ("obj", "ptr", "val", "ref"): return f"{t.c}(unsafe {{ {e} }})"
    if k == "list": return f"take_list(unsafe {{ {e} }}).into_iter().map({t.a.c}).collect()"
def rarg(t, i):   # dekodowanie argumentu wywołania zwrotnego z u64
    x = f"a[{i}]"; k = t.k
    if k in ("int", "enum"): return f"{x} as i64"
    if k == "float": return f"f64::from_bits({x})"
    if k == "bool": return f"{x} != 0"
    if k == "str": return f"peek_str({x} as P)"
    if k == "bytes": return f"peek_bytes({x} as P)"
    if k == "strs": return f"split0(take_str({x} as P))"
    if k == "any": return f"parse_json(&take_str({x} as P))"
    if k == "val" or (k == "ptr" and t.c in VAL): return f"{t.c}({x} as P).lend()"
    return f"{t.c}({x} as P)"
DEFR = {"int": "0", "enum": "0", "float": "0.0", "bool": "false", "str": "String::new()", "bytes": "Vec::new()", "strs": "Vec::new()", "any": "Json::Null", "void": "()", "list": "Vec::new()"}

KW = {"type", "move", "match", "final", "box", "ref", "in", "use", "mod", "self", "loop", "where", "yield", "abstract", "do", "become", "override", "priv", "try", "async", "await", "dyn", "static", "const", "enum", "fn", "impl", "let", "mut", "pub", "return", "struct", "super", "trait", "true", "false", "unsafe", "while", "as", "break", "continue", "else", "for", "if", "gen"}
def rname(n): return n + "_" if n in KW and not n.endswith("_") else n
SOFT = {l.split()[0][1:] for l in open(os.path.join(HERE, "pomin.txt"), encoding="utf-8") if l.startswith("~")} if os.path.exists(os.path.join(HERE, "pomin.txt")) else set()
code = {"int": "i", "float": "f", "bool": "b", "str": "s", "bytes": "y", "strs": "ss", "any": "v", "cb": "cb"}
stat = collections.Counter()

def emit(c, f, params, ret, kind, taken):
    """kind: m = metoda, s = statyczna, n = konstruktor. Zwraca kod Rust."""
    base = "new" if kind == "n" else f
    tag = "".join("_" + (code.get(t.k) or (t.c or "x").split("::")[-1].lstrip("Q")) for t in params)
    name = base if base not in taken else base + (tag or "_0")
    if name in taken: return ""
    fid = f"{c}_{name}"; full = f"{c}_{base}{tag}"
    if full in SKIP or fid in SKIP: stat["pomin"] += 1; return ""
    ps = [cin(t, i, fid in SOFT or full in SOFT) for i, t in enumerate(params)]; rs = [rin(t, i) for i, t in enumerate(params)]
    if None in ps or None in rs: return ""
    taken.add(name)
    args = ", ".join(p[1] for p in ps); cc = cident(c)
    if kind == "n":
        rt, body = "void*", f"return {'reg(' if is_obj(c) else ''}new {cc}({args}){')' if is_obj(c) else ''};"; o = None
    elif kind == "s": rt, body = cout(ret, f"{c}::{f}({args})")
    else: rt, body = cout(ret, f"(({c}*)self)->{f.rstrip('_')}({args})")
    decl = ([] if kind != "m" else ["void*self"]) + [p[0] for p in ps]
    CPP[mod_of[c]].append(f'/*@{fid}*/ E {rt} q_{fid}({", ".join(decl)}) {{ {body} }}')
    ert = {"void": "", "long long": " -> i64", "double": " -> f64", "int": " -> i32", "void*": " -> P"}[rt]
    EXT.append(f"fn q_{fid}({', '.join((['_: P'] if kind == 'm' else []) + [f'_: {x}' for r in rs for x in r[2].split(', ')])}){ert};")
    pre, call = "", []
    for i, (t, r) in enumerate(zip(params, rs)):
        if t.k == "cb":
            pre += f"let (d{i}, f{i}, r{i}) = pack_cb(move |a: &[u64]| {{ let _ = a; a{i}({', '.join(rarg(x, j) for j, x in enumerate(t.a))}) }}); "; call.append(f"d{i}, f{i}, r{i}")
        elif t.k == "strs": pre += f"let a{i} = a{i}.join(\"\\0\"); "; call.append(r[1])
        elif t.k == "any": pre += f"let a{i} = a{i}.to_string(); "; call.append(r[1])
        else: call.append(r[1])
    stat[kind] += 1
    if kind == "n":
        return f"    pub fn {rname(name)}({', '.join(r[0] for r in rs)}) -> {c} {{ {pre}{c}(unsafe {{ q_{fid}({', '.join(call)}) }}) }}\n"
    ro = rout(ret); sig = f" -> {ro}" if ret.k != "void" else ""
    if kind == "s": return f"    pub fn {rname(name)}({', '.join(r[0] for r in rs)}){sig} {{ {pre}{rret(ret, f'q_{fid}(' + ', '.join(call) + ')')} }}\n"
    dead = DEFR.get(ret.k) or f"{ret.c}(null_mut())"
    guard = f"if !alive(self.0) {{ return {dead}; }} " if is_obj(c) else f"if self.0.is_null() {{ return {dead}; }} "
    return f"    pub fn {rname(name)}({', '.join(['&self'] + [r[0] for r in rs])}){sig} {{ {guard}{pre}{rret(ret, f'q_{fid}(' + ', '.join(['self.0'] + call) + ')')} }}\n"

for c in order:
    n = cls[c]; taken = set(); out = []
    abstract = c in {"QAbstractButton", "QNetworkReply", "QWebEngineUrlRequestInfo", "QAbstractAnimation", "QVariantAnimation", "QIODevice", "QAbstractItemModel", "QStyle", "QLayout", "QLayoutItem", "QPaintDevice", "QAbstractItemView", "QAbstractSlider"} - SUB
    pub_ctor = c not in {"QClipboard", "QScreen", "QGuiApplication", "QCoreApplication", "QWebEngineHistory", "QWebEngineCookieStore", "QWebEngineScriptCollection"}
    fs = [f for f in n.body if isinstance(f, ast.FunctionDef)]
    if c in ("QApplication",): fs = [f for f in fs if f.name != "__init__"]
    done, todo = set(), []
    for f in fs:
        ctor = f.name == "__init__"
        if ctor and (abstract or not pub_ctor): continue
        if not ctor and (f.name.startswith("__") or f.name not in used): continue
        if not ctor and f.name in VIRT and f.name not in ("sizeHint", "minimumSizeHint", "done"): continue
        static = any(ast.unparse(d) == "staticmethod" for d in f.decorator_list)
        al = f.args.args[0 if static else 1:]; nd = len(f.args.defaults)
        ts = [ty(ast.unparse(a.annotation), c) if a.annotation is not None else None for a in al]
        ret = T("void") if ctor else ty(ast.unparse(f.returns), c)
        if c == "QPainter" and f.name == "drawText": ret = T("void")
        if ret is None: stat["typ"] += 1; continue
        for k in range(nd + 1):
            v = ts[:len(ts) - k]
            if None in v: stat["typ"] += 1; continue
            key = (f.name, tuple((t.k, t.c) for t in v))
            if key not in done: done.add(key); todo.append((f.name, v, ret, "n" if ctor else "s" if static else "m"))
    # wariant z najmniejszą liczbą argumentów dostaje zwykłą nazwę, reszta – dopisek z typami
    for nm, v, ret, kind in sorted(todo, key=lambda x: len(x[1])):
        out.append(emit(c, nm, v, ret, kind, taken))
    pc = getattr(importlib.import_module("PyQt6." + mod_of[c]), c)
    for a in n.body:   # sygnały
        if isinstance(a, ast.AnnAssign) and "pyqtSignal" in ast.unparse(a.annotation) and a.target.id in used:
            s = a.target.id; r = repr(getattr(pc, s)); m = re.search(r"SIGNAL\s+\w+\((.*)\)", r) or re.search(r"\w+\((.*)\)", r)
            if not m: stat["sygnal?"] += 1; continue
            raw = [x for x in m[1].split(",") if x.strip()]
            ts = [cty_sig(x, c) for x in raw]; fid = f"{c}_on_{s}"
            if None in ts or fid in SKIP: stat["sygnal?"] += 1; continue
            CPP[mod_of[c]].append(f'/*@{fid}*/ E void q_{fid}(void*self, void*ctx, void*d, CB f, DR r) {{ sig((({c}*)self), {f"qOverload<{chr(44).join(raw)}>" if fid in SOFT else ""}(&{c}::{s}), ctx, mk{len(ts)}{"<" + ",".join(cbt(t) for t in ts) + ">" if ts else ""}(d,f,r)); }}')
            EXT.append(f"fn q_{fid}(_: P, _: P, _: P, _: Cb, _: Dr);")
            out.append(f"    pub fn on_{s}(&self, f: impl Fn({', '.join(rout(t) for t in ts)}) + 'static) {{ if !alive(self.0) {{ return; }} let (d, c, r) = pack_cb(move |a: &[u64]| {{ let _ = a; f({', '.join(rarg(t, j) for j, t in enumerate(ts))}) }}); unsafe {{ q_{fid}(self.0, null_mut(), d, c, r) }} }}\n")
            stat["sygnaly"] += 1
    # emisja sygnałów własnych i przesłonięcia zdarzeń
    if c in SUB:
        ov, seen = [], set()
        for b in chain(c):
            for f in [x for x in cls[b].body if isinstance(x, ast.FunctionDef) and x.name in VIRT]:
                if f.name in seen or f"{c}_v_{f.name}" in SKIP: continue
                ts = [ty(ast.unparse(a.annotation), b) for a in f.args.args[1:]]; ret = ty(ast.unparse(f.returns), b)
                if None in ts or ret is None: stat["virt?"] += 1; continue
                seen.add(f.name); ov.append((f.name, ts, ret))
        L = [f"class L_{c} : public {c} {{ public: using {c}::{c}; Hooks h;"]
        for i, (vn, ts, ret) in enumerate(ov):
            fid = f"{c}_v_{vn}"
            L.append(f"/*@{fid}*/ LUNA_V_{c}_{vn}")
            par = ", ".join(f"a{j}" for j in range(len(ts)))
            packs = ", ".join(f"enc(a{j})" for j in range(len(ts))) or "0ull"
            rt = {"void": "void", "bool": "bool", "val": ret.c, "obj": f"{ret.c}*", "int": "int"}[ret.k]
            sigp = ", ".join((f"{t.c} *a{j}" if t.k in ("obj", "ptr") else f"{'' if vn == 'interceptRequest' else 'const '}{t.c} &a{j}" if t.k in ("val", "ref") else f"{t.c} a{j}" if t.k == "enum" else f"const QString &a{j}" if t.k == "str" else f"bool a{j}" if t.k == "bool" else f"int a{j}") for j, t in enumerate(ts))
            const = " const" if vn in ("sizeHint", "minimumSizeHint", "tabSizeHint", "minimumTabSizeHint", "initStyleOption", "paint") else ""
            if vn == "initStyleOption" and c == "QStyledItemDelegate": pass
            dec = {"void": "", "bool": "return r!=0;", "int": "return (int)r;", "obj": f"return ({ret.c}*)r;", "val": f"{{ auto*p=({ret.c or 'int'}*)r; {ret.c or 'int'} v=*p; delete p; return v; }}"}[ret.k]
            L[-1] = f"/*@{fid}*/ {rt} {vn}({sigp}){const} override {{ if(auto k=h.get({VIRT.index(vn)})) {{ unsigned long long a[]={{{packs}}}; auto r=k->call(a,{len(ts)}); (void)r; {dec} {'return;' if ret.k == 'void' else ''} }} {'return ' if ret.k != 'void' else ''}{c}::{vn}({par}); }}"
            # wywołanie wersji bazowej (super().zdarzenie)
            ps = [cin(t, j, False) for j, t in enumerate(ts)]; rt2, body = cout(ret, f"{c}::{vn}({', '.join(p[1] for p in ps)})")
            L.append(f"/*@{fid}*/ {rt2} b_{vn}({', '.join(p[0] for p in ps)}) {{ {body} }}")
            CPP[mod_of[c]].append(f'/*@{fid}*/ E {rt2} q_{fid}({", ".join(["void*self"] + [p[0] for p in ps])}) {{ return ((L_{c}*)self)->b_{vn}({", ".join(re.search(r"\w+$", x)[0] for p in ps for x in p[0].split(","))}); }}')
            CPP[mod_of[c]].append(f'/*@{fid}*/ E void q_{fid}_set(void*self, void*d, CR f, DR r) {{ ((L_{c}*)self)->h.set({VIRT.index(vn)}, d, f, r); }}')
            rs = [rin(t, j) for j, t in enumerate(ts)]; ert = {"void": "", "long long": " -> i64", "double": " -> f64", "int": " -> i32", "void*": " -> P"}[rt2]
            EXT.append(f"fn q_{fid}({', '.join(['_: P'] + [f'_: {x}' for r in rs for x in r[2].split(', ')])}){ert};")
            EXT.append(f"fn q_{fid}_set(_: P, _: P, _: Cr, _: Dr);")
            ro = rout(ret); sg = f" -> {ro}" if ret.k != "void" else ""
            enc = {"void": "{ let _ = r; 0 }", "bool": "r as u64", "int": "r as u64", "obj": "r.0 as u64", "val": "{ let p = r.0 as u64; std::mem::forget(r); p }"}[ret.k]
            out.append(f"    /// Przesłonięcie `{vn}` (jak metoda w podklasie w Pythonie).\n    pub fn set_{vn}(&self, f: impl Fn({', '.join(rout(t) for t in ts)}){sg} + 'static) {{ let (d, c, r) = pack_cr(move |a: &[u64]| {{ let _ = a; let r = f({', '.join(rarg(t, j) for j, t in enumerate(ts))}); {enc} }}); unsafe {{ q_{fid}_set(self.0, d, c, r) }} }}\n")
            out.append(f"    /// Wersja Qt: `super().{vn}(…)`.\n    pub fn base_{vn}({', '.join(['&self'] + [r[0] for r in rs])}){sg} {{ {rret(ret, f'q_{fid}(' + ', '.join(['self.0'] + [r[1] for r in rs]) + ')')} }}\n")
            stat["virt"] += 1
        L.append("};"); CPP[mod_of[c] + "#"].append("\n".join(L))
    b = bases(c)
    if c in VAL:
        CPP[mod_of[c]].append(f'/*@{c}_clone*/ E void* q_{c}_clone(void*p) {{ return new {c}(*({c}*)p); }}')
        CPP[mod_of[c]].append(f'/*@{c}_drop*/ E void q_{c}_drop(void*p) {{ delete ({c}*)p; }}')
        EXT += [f"fn q_{c}_clone(_: P) -> P;", f"fn q_{c}_drop(_: P);"]
        RS.append(f"pub struct {c}(pub P);\nimpl Clone for {c} {{ fn clone(&self) -> Self {{ if self.0.is_null() {{ return {c}(null_mut()); }} {c}(unsafe {{ q_{c}_clone(self.0) }}) }} }}\n"
                  f"impl Drop for {c} {{ fn drop(&mut self) {{ if !self.0.is_null() {{ unsafe {{ q_{c}_drop(self.0) }} }} }} }}\nimpl {c} {{ fn lend(self) -> {c} {{ let c = self.clone(); std::mem::forget(self); c }} }}\nimpl Ptr<{c}> for &{c} {{ fn p(&self) -> P {{ self.0 }} }}\n")
    else:
        RS.append(f"#[derive(Clone, Copy, PartialEq, Eq, Hash)]\npub struct {c}(pub P);\n" + "".join(f"impl Ptr<{x}> for {c} {{ fn p(&self) -> P {{ self.0 }} }}\nimpl Ptr<{x}> for &{c} {{ fn p(&self) -> P {{ self.0 }} }}\n" for x in dict.fromkeys(y for y in primary(c)) ) if False else "")
        prim, x = [], c
        while True:
            prim.append(x); bb = bases(x)
            if not bb: break
            x = bb[0]
        RS.append(f"#[derive(Clone, Copy, PartialEq, Eq, Hash)]\npub struct {c}(pub P);\n" + "".join(f"impl Ptr<{x}> for {c} {{ fn p(&self) -> P {{ self.0 }} }}\nimpl Ptr<{x}> for &{c} {{ fn p(&self) -> P {{ self.0 }} }}\n" for x in prim)
                  + f"impl Default for {c} {{ fn default() -> Self {{ {c}(null_mut()) }} }}\n")
        if not is_obj(c) and f"{c}_delete" not in SKIP:
            CPP[mod_of[c]].append(f'/*@{c}_delete*/ E void q_{c}_delete(void*p) {{ delete ({c}*)p; }}'); EXT.append(f"fn q_{c}_delete(_: P);")
            if f"{c}_delete" not in SKIP: out.append(f"    pub fn delete(self) {{ if !self.0.is_null() {{ unsafe {{ q_{c}_delete(self.0) }} }} }}\n")
    if b and not (c in VAL and b[0] not in VAL):
        RS.append(f"impl std::ops::Deref for {c} {{ type Target = {b[0]}; fn deref(&self) -> &{b[0]} {{ unsafe {{ &*(self as *const {c} as *const {b[0]}) }} }} }}\n")
    RS.append(f"impl {c} {{\n    pub fn is_null(&self) -> bool {{ self.0.is_null() }}\n    pub fn null() -> {c} {{ {c}(null_mut()) }}\n{''.join(out)}}}\n")

# wartości wyliczeń prosto z PyQt6
import enum as _e
for owner in ["Qt"] + order:
    pc = getattr(importlib.import_module("PyQt6." + mod_of[owner]), owner, None); inner = []
    for k, v in sorted(vars(pc).items()):
        if isinstance(v, type) and issubclass(v, _e.Enum) and k in used | {"WindowType", "WidgetAttribute"}:
            it = [(n, m.value) for n, m in v.__members__.items() if n in used]
            inner.append(f"    pub mod {k} {{ " + " ".join(f"pub const {rname(n)}: i64 = {x if isinstance(x, int) else x.value};" for n, x in it) + " }\n")
    if inner: RS.append(f"/// Wyliczenia klasy {owner}.\npub mod {owner}E {{\n{''.join(inner)}}}\n".replace("QtE", "Qt"))

os.makedirs(os.path.join(HERE, "cpp"), exist_ok=True)
subs = "\n".join("\n".join(CPP[m + "#"]) for m in MODS)
for m in MODS:
    own = "\n".join(CPP[m + "#"])
    open(os.path.join(HERE, "cpp", f"gen_{m}.cpp"), "w", encoding="utf-8", newline="\n").write(
        '// Wygenerowane przez gen.py – nie edytować.\n#include "most.h"\n' + own + "\n" + "\n".join(CPP[m]) + "\n")
open(os.path.join(HERE, "src", "gen.rs"), "w", encoding="utf-8", newline="\n").write(
    "// Wygenerowane przez gen.py – nie edytować.\nuse crate::*;\nuse std::ptr::null_mut;\nunsafe extern \"C\" {\n" + "\n".join("    " + x for x in EXT) + "\n}\n" + "\n".join(x for x in RS if x))
print(dict(stat), "klasy", len(order), "wartości", len(VAL))
if "-v" in sys.argv: print(sorted(VAL))
