"""Pełne scenariusze tests/test_link.py z jedną stroną (albo obiema) w Rust i przypadki złośliwe.

    python rust/secure/tests/krzyz_link.py <ścieżka do krzyz(.exe)>
"""
import base64, hashlib, http.client, itertools, json, os, socket, ssl, subprocess, sys, tempfile, threading, time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path[:0] = [str(ROOT), str(ROOT / "tests")]
import luna_link as L  # noqa: E402
import test_link as T  # noqa: E402

EXE = sys.argv[1]
PyLink = L.Link
RUST = set()   # nazwy plików stanu, które obsługuje Rust


# tylko 127.0.0.1 – test nie może wywołać pytania zapory systemu
class Local(L.ThreadingHTTPServer):
    def __init__(self, addr, h):
        super().__init__(("127.0.0.1", addr[1]), h)


L.ThreadingHTTPServer = Local


def local_discovery(self):
    import struct
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); lo = socket.inet_aton("127.0.0.1")
    s.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1); s.bind(("127.0.0.1", self.discovery_port))
    s.setsockopt(socket.IPPROTO_IP, socket.IP_MULTICAST_IF, lo); s.setsockopt(socket.IPPROTO_IP, socket.IP_ADD_MEMBERSHIP, struct.pack("4s4s", socket.inet_aton(L.GROUP), lo))
    s.settimeout(1.0); self.udp = s
    for fn in (self._listen, self._announce_loop):
        threading.Thread(target=fn, daemon=True).start()


PyLink._start_discovery = local_discovery


class PeerDict(dict):
    def __init__(self, link, pid, d):
        super().__init__(d); self.link, self.pid = link, pid

    def __setitem__(self, k, v):
        super().__setitem__(k, v); self.link._rpc("set_addr", self.pid, self.get("addr") or "", self.get("port") or 1)


class RustLink:
    """Ten sam interfejs co luna_link.Link, ale pracuje program w Rust."""

    def __init__(self, path, handler=None, name="Komputer", dev_type="desktop", port=0, discovery=True, discovery_port=0):
        self.h = handler or L.Handler()
        o = json.dumps({"name": name, "type": dev_type, "port": port, "discovery": discovery, "discovery_port": discovery_port})
        self.p = subprocess.Popen([EXE, "link", str(path), o], stdin=subprocess.PIPE, stdout=subprocess.PIPE, encoding="utf-8")
        self.n, self.w, self.lock = itertools.count(1), {}, threading.Lock()
        assert json.loads(self.p.stdout.readline())["ready"]
        threading.Thread(target=self._read, daemon=True).start()

    def _send(self, d):
        with self.lock:
            self.p.stdin.write(json.dumps(d) + "\n"); self.p.stdin.flush()

    def _read(self):
        for ln in self.p.stdout:
            d = json.loads(ln)
            if "cb" in d:
                threading.Thread(target=lambda d=d: self._send({"cb": d["cb"], "r": getattr(self.h, d["m"])(*d["a"])}), daemon=True).start()
            else:
                q = self.w.pop(d["id"]); q[1].update(d); q[0].set()

    def _rpc(self, m, *a):
        i = next(self.n); q = (threading.Event(), {}); self.w[i] = q; self._send({"id": i, "m": m, "a": a})
        assert q[0].wait(90), m
        d = q[1]
        if "err" in d:
            raise {"link": L.LinkError, "pin": L.PinError, "os": OSError}[d["kind"]](d["err"])
        return d["r"]

    parse_pair_uri = staticmethod(PyLink.parse_pair_uri)
    _conn = PyLink._conn
    id = property(lambda s: s._rpc("id")); name = property(lambda s: s._rpc("name")); fp = property(lambda s: s._rpc("fp"))
    port = property(lambda s: s._rpc("port")); code = property(lambda s: s._rpc("code")); udp = property(lambda s: s._rpc("udp"))
    nearby = property(lambda s: s._rpc("nearby"))
    state = property(lambda s: {"peers": {k: PeerDict(s, k, v) for k, v in s._rpc("peers").items()}})

    def _call(self, addr, port, fp, method, path, body=None, token=None, timeout=10):
        return self._rpc("_call", addr, port, fp, method, path, body, token, timeout)

    def send_files(self, target, paths, progress=None, cancel=None):
        n, seen = self._rpc("send_files", target, paths)
        for x in seen if progress else ():
            progress(*x)
        return n

    def __getattr__(self, m):
        if m.startswith("_"):
            raise AttributeError(m)
        return lambda *a, **k: self._rpc(m, *a, *k.values())


def make(path, *a, **k):
    return (RustLink if Path(path).name[0] in RUST else PyLink)(path, *a, **k)


def scenarios(names, label):
    RUST.clear(); RUST.update(names); T.FAILS.clear(); T.N[0] = 0; L.Link = make; make.parse_pair_uri = PyLink.parse_pair_uri
    print(f"--- {label}")
    try:
        T.main()
    except SystemExit:
        pass
    finally:
        L.Link = PyLink
    return T.N[0], list(T.FAILS)


def raw(a, data, read=True, timeout=8):
    """Surowe bajty przez TLS → odpowiedź."""
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT); ctx.check_hostname = False; ctx.verify_mode = ssl.CERT_NONE
    with socket.create_connection(("127.0.0.1", a.port), timeout) as s, ctx.wrap_socket(s) as t:
        try:
            t.sendall(data)
        except OSError:
            pass
        out = b""
        try:
            while read and (c := t.recv(65536)):
                out += c
        except OSError:
            pass
        return out


def malicious(server_rust):
    """Złe dane wysyłane do serwera – te same oczekiwania wobec Pythona i Rusta."""
    print(f"--- złośliwe → serwer {'Rust' if server_rust else 'Python'}")
    N, F = [0], []

    def check(name, ok, detail=""):
        N[0] += 1; print(("ok   " if ok else "FAIL ") + name, "" if ok else detail)
        if not ok:
            F.append(name)
    tmp = Path(tempfile.mkdtemp(prefix="luna_zle_")); ha = T.H(str(tmp / "odebrane"))
    a = (RustLink if server_rust else PyLink)(tmp / "a.json", ha, name="Ofiara", port=0, discovery=False); a.start()
    b = PyLink(tmp / "b.json", T.H(str(tmp / "b")), name="Napastnik", port=0, discovery=False); b.ensure_cert()
    b.pair_with("127.0.0.1", a.port, a.fp, a.new_code())
    b.state["peers"][a.id]["addr"] = "127.0.0.1"; tok = b.peers()[a.id]["token"]
    hd = f"X-Luna-Id: {b.id}\r\nX-Luna-Token: {tok}\r\n".encode()

    def offer(files, token=tok):
        return b._call("127.0.0.1", a.port, a.fp, "POST", "/v1/files", {"files": files}, token=token)

    def put(sess, i, body, length=None, h=hd):
        r = raw(a, f"PUT /v1/files/{sess}/{i} HTTP/1.1\r\n".encode() + h + f"Content-Length: {len(body) if length is None else length}\r\n\r\n".encode() + body)
        return int(r.split(b" ")[1]) if r else 0
    sha = lambda x: hashlib.sha256(x).hexdigest()
    evil = ["../../uciekl.txt", "..\\..\\uciekl.txt", "C:\\Windows\\uciekl.txt", "/etc/uciekl", "a/../../b.txt", "x\0y.txt", "..", ".", "", "plik.txt:ukryty", "\\\\srv\\c$\\z.txt", "ż" * 400 + ".txt"]
    s = offer([{"name": n, "size": 3, "sha256": sha(b"abc")} for n in evil])["session"]
    codes = [put(s, i, b"abc") for i in range(len(evil))]
    inside = [p for p in (tmp / "odebrane").iterdir()]
    outside = [p for p in tmp.rglob("*uciekl*") if p.parent != tmp / "odebrane"] + [p for p in tmp.parent.glob("*uciekl*")]
    check("../ i zakazane nazwy zostają w folderze", codes == [200] * len(evil) and len(inside) == len(evil) and not outside, (codes, inside, outside))
    check("plik wysłany drugi raz do tej samej sesji odrzucony", put(s, 0, b"abc") == 403)
    s = offer([{"name": "r.txt", "size": 3}])["session"]
    check("inny rozmiar niż zapowiedziany", put(s, 0, b"abcd") == 400)
    s = offer([{"name": "r.txt", "size": 3}])["session"]
    check("zły numer pliku", put(s, 7, b"abc") == 403 and put(s, "99999999999999999999999", b"abc") == 403)
    check("cudza sesja bez tokenu", put(s, 0, b"abc", h=b"X-Luna-Id: x\r\n") == 403)
    check("zmyślona sesja", put("0" * 24, 0, b"abc") == 403 and put("../../x", 0, b"abc") == 403)
    s = offer([{"name": "urwany.bin", "size": 500000, "sha256": "0" * 64}])["session"]
    raw(a, f"PUT /v1/files/{s}/0 HTTP/1.1\r\n".encode() + hd + b"Content-Length: 500000\r\n\r\n" + b"x" * 1000, read=False); time.sleep(.6)
    check("urwane przesyłanie nie zostawia śmieci", not list((tmp / "odebrane").glob("*.czesc")) and not (tmp / "odebrane/urwany.bin").exists())
    for name, files in (("nie lista", "x"), ("pusta lista", []), ("1001 plików", [{"name": "a", "size": 1}] * 1001), ("rozmiar tekstem", [{"name": "a", "size": "duży"}]), ("wpis nie jest słownikiem", [5])):
        check(f"zły opis plików: {name}", T.raises(lambda: offer(files), "plik"))
    big = f"Content-Length: {2 ** 26 + 1}\r\n\r\n".encode()
    check("treść powyżej 64 MB odrzucona bez czytania", b" 400 " in raw(a, b"POST /v1/clip HTTP/1.1\r\n" + hd + big)[:20])
    check("ujemna długość treści", b" 400 " in raw(a, b"POST /v1/clip HTTP/1.1\r\n" + hd + b"Content-Length: -1\r\n\r\n")[:20])
    check("długość nie jest liczbą", b" 400 " in raw(a, b"POST /v1/clip HTTP/1.1\r\n" + hd + b"Content-Length: abc\r\n\r\n")[:20])
    check("uszkodzony JSON nie psuje serwera", b" 400 " in raw(a, b"POST /v1/open HTTP/1.1\r\n" + hd + b"Content-Length: 5\r\n\r\n{\"url")[:20])
    check("JSON inny niż słownik", b" 400 " in raw(a, b"POST /v1/open HTTP/1.1\r\n" + hd + b"Content-Length: 3\r\n\r\n[1]")[:20])
    # telefon (Dart) ucina tekst w połowie pary znaków i zapisuje ją jako \\ud83d – Python to przyjmuje, więc Rust też
    for name, js in (("ucięta emoji", b'{"title":"a\\ud83d","body":"ok"}'), ("NaN", b'{"title":NaN,"body":"ok"}')):
        r = raw(a, b"POST /v1/notify HTTP/1.1\r\n" + hd + f"Content-Length: {len(js)}\r\n\r\n".encode() + js); check(f"JSON jak w Pythonie: {name}", b" 200 " in r[:20] and ha.log[-1][0] == "notify" and ha.log[-1][1] != "", r[:80])
    for u in ("javascript:alert(1)", "file:///c:/x", "data:text/html,x", " https://x", ""):
        check(f"adres {u!r} odrzucony", T.raises(lambda: b._call("127.0.0.1", a.port, a.fp, "POST", "/v1/open", {"url": u}, token=tok), "http"))
    check("śmieci zamiast HTTP", raw(a, b"\x00\xff" * 500 + b"\r\n\r\n")[:15].find(b" 200 ") < 0)
    check("nagłówek bez końca", b" 200 " not in raw(a, b"GET /v1/info HTTP/1.1\r\nX: " + b"a" * 200000)[:20])
    check("tysiąc nagłówków", b" 200 " not in raw(a, b"GET /v1/info HTTP/1.1\r\n" + b"A: b\r\n" * 1000 + b"\r\n")[:20])
    with socket.create_connection(("127.0.0.1", a.port), 5) as z:   # zawieszone połączenie bez TLS
        z.sendall(b"\x16\x03\x01")
        check("zawieszone uzgadnianie nie blokuje innych", b._call("127.0.0.1", a.port, a.fp, "GET", "/v1/info")["id"] == a.id)
    with socket.create_connection(("127.0.0.1", a.port), 5) as z:
        z.sendall(b"GET / HTTP/1.1\r\n\r\n")
        z.settimeout(5)
        try:
            r = z.recv(100)
        except OSError:
            r = b""
        check("zwykłe HTTP bez TLS bez odpowiedzi HTTP", b"HTTP/1.1 200" not in r)
    c = PyLink(tmp / "c.json", L.Handler(), name="C", port=0, discovery=False); c.ensure_cert(); code = a.new_code()
    pair = lambda **k: c._call("127.0.0.1", a.port, a.fp, "POST", "/v1/pair", {"id": c.id, "name": "C", "type": "phone", "fp": c.fp, "port": 1, "code": code, **k})
    check("zły id przy parowaniu", T.raises(lambda: pair(id="../../x"), "niepoprawne"))
    check("zły odcisk przy parowaniu", T.raises(lambda: pair(fp="zz"), "niepoprawne"))
    check("kod inny niż tekst", T.raises(lambda: pair(code=None), "kod") and T.raises(lambda: pair(code=[code]), "kod"))
    check("po złych próbach dobry kod dalej działa (mniej niż 5)", bool(pair()["token"]))
    check("usługa działa po wszystkim", b._call("127.0.0.1", a.port, a.fp, "GET", "/v1/info")["luna"] == 1)
    a.stop()
    return N[0], F


def bad_server():
    """Klient w Rust kontra złośliwe urządzenie w Pythonie."""
    print("--- klient Rust → złośliwe urządzenie")
    N, F = [0], []

    def check(name, ok, detail=""):
        N[0] += 1; print(("ok   " if ok else "FAIL ") + name, "" if ok else detail)
        if not ok:
            F.append(name)
    tmp = Path(tempfile.mkdtemp(prefix="luna_zly_")); evil = PyLink(tmp / "e.json", T.H(str(tmp / "e")), name="Zły", port=0, discovery=False); evil.start()
    b = RustLink(tmp / "b.json", T.H(str(tmp / "b")), name="Klient", port=0, discovery=False); b.ensure_cert()
    reply = {"r": (200, {})}; good = evil.handle; evil.handle = lambda req, m, p: (L._read_json(req), reply["r"])[1]
    fp = evil.fp; ok = {"token": "t" * 43, "id": "a" * 16, "name": "Zły", "type": "desktop", "fp": fp}
    for name, r in (("bez tokenu", {**ok, "token": ""}), ("token z końcem linii", {**ok, "token": "a\r\nX-Zly: 1"}), ("token nie jest tekstem", {**ok, "token": 5}), ("id ze ścieżką", {**ok, "id": "../x"}), ("inny odcisk", {**ok, "fp": "0" * 64}), ("pusta odpowiedź", {})):
        reply["r"] = (200, r); check(f"parowanie: {name}", T.raises(lambda: b.pair_with("127.0.0.1", evil.port, fp, "1"), "niepoprawnie"))
    check("odcisk innego urządzenia", T.raises(lambda: b.pair_with("127.0.0.1", evil.port, "a" * 64, "1"), "certyfikat"))
    check("pusty odcisk", T.raises(lambda: b.pair_with("127.0.0.1", evil.port, "", "1"), "certyfikat"))
    f = tmp / "x.txt"; f.write_bytes(b"dane"); t = {"addr": "127.0.0.1", "port": evil.port, "fp": fp}
    for name, r in (("numer spoza listy", {"session": "0" * 24, "accept": [5]}), ("numer ujemny", {"session": "0" * 24, "accept": [-1]}), ("sesja z nagłówkiem", {"session": "x\r\nA: b", "accept": [0]}), ("sesja ze ścieżką", {"session": "../../v1/unpair", "accept": [0]})):
        reply["r"] = (200, r); check(f"pliki: {name}", T.raises(lambda: b.send_files(t, [str(f)]), "niepoprawnie"))
    reply["r"] = (418, {"error": "opis"}); check("opis błędu od urządzenia", T.raises(lambda: b._call("127.0.0.1", evil.port, fp, "GET", "/x"), "opis"))
    evil.handle = good
    # duży plik odrzucony od razu: nadawca ma dostać opis, a nie „zerwane połączenie”
    big = tmp / "duzy.bin"; big.write_bytes(os.urandom(6 * 2 ** 20)); evil._receive_file = lambda *a: (400, {"error": "brak miejsca"})
    try:
        b.send_files(t, [str(big)]); check("odmowa w trakcie wysyłania", False)
    except (L.LinkError, OSError) as e:
        check("odmowa w trakcie wysyłania", True, e); print("     komunikat:", e)
    # certyfikat zbudowany jak w telefonie (basic_utils: NULL w algorytmie podpisu EC, PrintableString, bez rozszerzeń)
    phone = PyLink(tmp / "t.json", T.H(str(tmp / "t")), name="Telefon", dev_type="phone", port=0, discovery=False); phone.ensure_cert()
    phone.state["cert"] = phone_cert(phone.state["key"], phone.id); phone.state["fp"] = ""; phone.start()
    for ver in (ssl.TLSVersion.TLSv1_3, ssl.TLSVersion.TLSv1_2):
        phone.stop(); base = PyLink._server_ctx
        def ctx(self, ver=ver):
            c = base(self); c.maximum_version = ver; return c
        phone._server_ctx = ctx.__get__(phone); phone.start(); b._rpc("ensure_cert")
        check(f"certyfikat jak z telefonu, {ver.name}", b.pair_with("127.0.0.1", phone.port, phone.fp, phone.new_code())["id"] == phone.id)
    # podstawiony certyfikat bez klucza: serwer pokazuje cudzy certyfikat, ale nie ma jego klucza prywatnego
    check("cudzy certyfikat bez klucza prywatnego odrzucony", stolen(b, evil))
    evil.stop(); phone.stop()
    return N[0], F


def phone_cert(key_pem, dev_id):
    from cryptography.hazmat.primitives import hashes, serialization as S
    from cryptography.hazmat.primitives.asymmetric import ec
    tl = lambda t, b: bytes([t]) + (bytes([len(b)]) if len(b) < 128 else (lambda n: bytes([0x80 + len(n)]) + n)(len(b).to_bytes(2, "big").lstrip(b"\0"))) + b
    key = S.load_pem_private_key(key_pem.encode(), None)
    alg = tl(0x30, bytes.fromhex("06082a8648ce3d040302") + b"\x05\x00")
    dn = tl(0x30, tl(0x31, tl(0x30, bytes.fromhex("0603550403") + tl(0x13, f"Luna {dev_id}".encode()))))
    val = tl(0x30, tl(0x17, b"250101000000Z") + tl(0x17, b"450101000000Z"))
    spki = key.public_key().public_bytes(S.Encoding.DER, S.PublicFormat.SubjectPublicKeyInfo)
    tbs = tl(0x30, tl(0xA0, b"\x02\x01\x02") + tl(2, b"\x12\x34\x56\x78\x12\x34\x56\x78") + alg + dn + val + dn + spki)
    der = tl(0x30, tbs + alg + tl(3, b"\0" + key.sign(tbs, ec.ECDSA(hashes.SHA256()))))
    return "-----BEGIN CERTIFICATE-----\n" + base64.encodebytes(der).decode() + "-----END CERTIFICATE-----\n"


def stolen(b, victim):
    """Pośrednik zna (jawny) certyfikat ofiary, ale podpisuje uzgadnianie własnym kluczem."""
    import re
    lib = [p for p in Path(sys.base_prefix).rglob("libssl-3*.dll")]
    if not lib:
        print("     pominięto: brak libssl"); return True
    import ctypes
    crypto = ctypes.CDLL(str(next(lib[0].parent.glob("libcrypto-3*.dll")))); s = ctypes.CDLL(str(lib[0])); P = ctypes.c_void_p
    for n in ("TLS_server_method", "SSL_CTX_new", "SSL_new"):
        getattr(s, n).restype = P
    for n in ("BIO_new_mem_buf", "PEM_read_bio_X509", "PEM_read_bio_PrivateKey", "X509_get0_pubkey", "EVP_PKEY_dup"):
        getattr(crypto, n).restype = P
    results = []
    cert = victim.state["cert"].encode(); other = L.make_cert("f" * 16)[1].encode(); crypto.BIO_new_mem_buf.argtypes = [ctypes.c_char_p, ctypes.c_int]
    for f in (crypto.PEM_read_bio_X509, crypto.PEM_read_bio_PrivateKey):
        f.argtypes = [P, P, P, P]
    x = crypto.PEM_read_bio_X509(crypto.BIO_new_mem_buf(cert, len(cert)), None, None, None); k = crypto.PEM_read_bio_PrivateKey(crypto.BIO_new_mem_buf(other, len(other)), None, None, None)
    s.SSL_CTX_new.argtypes = [P]; ctx = s.SSL_CTX_new(s.TLS_server_method())
    s.SSL_CTX_use_PrivateKey.argtypes = s.SSL_CTX_use_certificate.argtypes = [P, P]
    s.SSL_CTX_use_certificate(ctx, x)
    # OpenSSL sprawdza zgodność klucza z certyfikatem – podmieniamy klucz publiczny w kopii klucza na ten z certyfikatu
    m = re.search(rb"-----BEGIN PRIVATE KEY-----(.*)-----END", other, re.S); der = bytearray(base64.b64decode(m[1]))
    from cryptography import x509
    from cryptography.hazmat.primitives import serialization as S
    pub = x509.load_pem_x509_certificate(cert).public_key().public_bytes(S.Encoding.X962, S.PublicFormat.UncompressedPoint)
    der[-65:] = pub; mix = b"-----BEGIN PRIVATE KEY-----\n" + base64.encodebytes(bytes(der)) + b"-----END PRIVATE KEY-----\n"
    k = crypto.PEM_read_bio_PrivateKey(crypto.BIO_new_mem_buf(mix, len(mix)), None, None, None)
    if not k or s.SSL_CTX_use_PrivateKey(ctx, k) != 1:
        print("     pominięto: OpenSSL nie przyjął klucza"); return True
    srv = socket.socket(); srv.bind(("127.0.0.1", 0)); srv.listen(5)

    def run():
        c, _ = srv.accept(); c.setblocking(True); s.SSL_new.argtypes = [P]; ss = s.SSL_new(ctx); s.SSL_set_fd.argtypes = [P, ctypes.c_int]; s.SSL_accept.argtypes = [P]
        s.SSL_set_fd(ss, c.fileno()); results.append(s.SSL_accept(ss)); time.sleep(.3); c.close()
    threading.Thread(target=run, daemon=True).start()
    try:
        b._call("127.0.0.1", srv.getsockname()[1], victim.fp, "GET", "/v1/info", None, None, 5); return False
    except (L.LinkError, OSError) as e:
        print("     komunikat:", e, "| SSL_accept:", results); return "certyfikat" in str(e)


def peer_program():
    """krzyz peer = tests/link_peer.py: ta sama rozmowa z „telefonem” (Python) daje te same zdarzenia."""
    print("--- link_peer: Rust i Python obok siebie")
    logs = []
    for cmd in ([sys.executable, str(ROOT / "tests/link_peer.py")], [EXE, "peer"]):
        tmp = Path(tempfile.mkdtemp(prefix="luna_peer_")); p = subprocess.Popen(cmd + [str(tmp / "pc")], stdin=subprocess.PIPE, stdout=subprocess.PIPE, encoding="utf-8", env={**os.environ, "PYTHONIOENCODING": "utf-8"})
        r = json.loads(p.stdout.readline()); h = T.H(str(tmp / "t")); t = PyLink(tmp / "t.json", h, name="Telefon", dev_type="phone", port=0, discovery=False); t.start()
        t.pair_with("127.0.0.1", r["port"], r["fp"], r["code"]); f = tmp / "z tel.bin"; f.write_bytes(b"x" * 70000)
        res = [t.open_on(r["id"], "https://a.pl", "ą"), t.tabs_of(r["id"]), t.clip_to(r["id"], "ż"), t.sync_with(r["id"], {"cols": {"tiles": [], "bookmarks": []}, "tabs": [1]}), t.remote(r["id"], "volume", 0.5), t.notify(r["id"], "T", "B"), t.send_files(r["id"], [str(f)])]
        for c in ({"cmd": "open", "url": "https://b.pl"}, {"cmd": "clip", "text": "schowek"}, {"cmd": "notify", "title": "x"}, {"cmd": "files", "name": "pc.bin", "kb": 300}, {"cmd": "open", "url": "ftp://x"}):
            p.stdin.write(json.dumps({**c, "addr": "127.0.0.1", "port": t.port}) + "\n"); p.stdin.flush()
        p.stdin.close(); ev = [json.loads(x) for x in p.stdout]; p.wait(20); t.stop()
        for e in ev:
            if e["ev"] == "error":
                e["error"] = e["error"].removeprefix("LinkError: ")
        logs.append((res, ev, h.log, (tmp / "t/pc.bin").read_bytes() == bytes(range(256)) * 1200))
    ok = logs[0] == logs[1] and logs[0][3]
    print("ok   identyczne zdarzenia" if ok else f"FAIL {logs[0]}\n     {logs[1]}")
    return 1, [] if ok else ["peer"]


if __name__ == "__main__":
    socket.setdefaulttimeout(30); total, bad = 0, []
    for fn in (lambda: scenarios("", "Python ↔ Python (wzorzec)"), lambda: scenarios("a", "serwer Rust (a), klienci Python"), lambda: scenarios("bcxz", "serwer Python (a), klienci Rust"),
               lambda: scenarios("abcx", "Rust ↔ Rust"), lambda: malicious(False), lambda: malicious(True), bad_server, peer_program):
        n, f = fn(); total += n; bad += f; print(f"= {n} sprawdzeń, {len(f)} błędów")
    print(f"RAZEM: {total} sprawdzeń, błędy: {bad}")
    sys.stdout.flush(); os._exit(1 if bad else 0)
