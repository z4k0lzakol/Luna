# Lokalny serwer testowy (127.0.0.1): HTTP {P}, HTTPS z własnym certyfikatem {S}, port zamknięty {Z}.   python serwer.py P S KATALOG
import http.server, json, os, socketserver, ssl, sys, threading, time, datetime, urllib.parse as up
P, S, D = int(sys.argv[1]), int(sys.argv[2]), sys.argv[3]
HERE = os.path.dirname(os.path.abspath(__file__)); MP4 = open(os.path.join(HERE, "..", "..", "..", "adblock", "res", "noop-1s.mp4"), "rb").read()
def page(title, body, lang="pl", head=""): return f"<!doctype html><html lang={lang}><head><meta charset=utf-8><title>{title}</title>{head}</head><body>{body}</body></html>"
B = "position:absolute;left:20px;width:220px;height:40px;"
PDF = (b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 300 200]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>endobj\n"
       b"4 0 obj<</Length 44>>stream\nBT /F1 18 Tf 20 100 Td (Luna PDF test) Tj ET\nendstream endobj\n5 0 obj<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n")
STR = {
 "/": page("start", "<h1>Strona startowa</h1><p id=t>Zwykły tekst do zakreślenia na stronie testowej.</p><p>Drugi akapit, też z tekstem.</p>"),
 "/login": page("logowanie", "<form id=f action='/po' method=post target=_self><input id=u name=user type=text><input id=p name=pw type=password><button id=b type=submit>Zaloguj</button></form><script>document.getElementById('f').addEventListener('submit',e=>e.preventDefault())</script>"),
 "/okna": page("okna", f"<a style='{B}top:20px' href='/cel?a=1' target=_blank>nowa karta</a><form method=post action='/post' target=_blank><input type=hidden name=x value='zażółć 1'><button style='{B}top:80px'>POST</button></form>"
   f"<button style='{B}top:140px' onclick=\"var w=window.open('','_blank');w.document.write('<title>faktura</title><p>wydruk 12</p>');w.document.close()\">pisane</button>"
   f"<button style='{B}top:200px' onclick=\"window.open('/dialog','d','width=300,height=300')\">okienko</button><button style='{B}top:260px' onclick=\"window.open('/reklama','r','width=300,height=300')\">reklama okno</button>"
   f"<a style='{B}top:320px' href='/reklama?k=1' target=_blank>reklama karta</a><button style='{B}top:380px' onclick=\"window.R=window.open('about:blank','_blank')\">puste</button><a style='{B}top:440px' href='/peek?x=1'>podgląd</a>"),
 "/dialog": page("dialog", f"<a style='{B}top:20px' href='/z-okienka' target=_blank>link</a><button style='{B}top:80px' onclick='window.close()'>zamknij</button><script>window.O=!!window.opener</script>"),
 "/prawa": page("prawa", f"<button style='{B}top:20px' onclick=\"Notification.requestPermission().then(p=>R.n=p)\">n</button><button style='{B}top:80px' onclick=\"navigator.geolocation.getCurrentPosition(p=>R.g='ok',e=>R.g='err'+e.code)\">g</button>"
   f"<button style='{B}top:140px' onclick=\"navigator.mediaDevices.getUserMedia({{audio:true}}).then(s=>R.a='ok',e=>R.a=e.name)\">a</button><button style='{B}top:200px' onclick=\"navigator.mediaDevices.getDisplayMedia({{video:true}}).then(s=>R.d='ok',e=>R.d=e.name)\">d</button>"
   f"<button style='{B}top:260px' onclick=\"document.getElementById('v').requestFullscreen().then(()=>R.f='on',e=>R.f=e.name)\">f</button><button style='{B}top:320px' onclick=\"new Notification('Tytuł',{{body:'treść'}}).onshow=()=>R.s=1\">s</button>"
   "<div id=v style='position:absolute;left:300px;top:20px;width:200px;height:120px;background:#336'></div><script>window.R={};document.addEventListener('fullscreenchange',()=>R.e=!!document.fullscreenElement)</script>"),
 "/en": page("English", "<h1 id=h>  Good morning </h1><p id=p>The weather is &amp; nice.</p><code id=c>print(1)</code><p translate=no id=n>Brand</p><script>setTimeout(()=>{var e=document.createElement('p');e.id='l';e.textContent='Late text';document.body.appendChild(e)},1500)</script>", "en"),
 "/otp": page("2FA", "<label>Kod z aplikacji <input id=otp autocomplete='one-time-code'></label>"),
 "/adres": page("Dostawa", "<form><label for=a1>Imię</label><input id=a1 name=firstName><label for=a2>Nazwisko</label><input id=a2 name=lastName><input id=a3 autocomplete='street-address' placeholder=Ulica><input id=a4 name=zip placeholder='Kod pocztowy'>"
   "<input id=a5 name=miasto placeholder='Miejscowość'><input id=a6 type=email name=email><input id=a7 type=tel name=telefon><input id=pw type=password name=pass></form>"),
 "/rejestracja": page("nowe konto", "<input id=e type=email><input id=p1 type=password><input id=p2 type=password>"),
 "/ukryj": page("ukryj", "<div class=owijka><div id=ad class='promo-box duza' style='position:absolute;left:20px;top:20px;width:300px;height:80px;background:#c33'>REKLAMA</div></div>"),
 "/dlugi": page("długi", "<div style='height:4000px'>góra</div>"),
 "/film": page("film", "<video id=v muted loop src='/v.mp4' style='width:320px;height:180px'></video><audio id=a src='/v.mp4'></audio>"),
}
RAZ = {}
class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *a): pass
    def out(self, b, t="text/html; charset=utf-8", code=200, **h):
        self.send_response(code); self.send_header("Content-Type", t); self.send_header("Content-Length", str(len(b))); self.send_header("Cache-Control", "no-store")
        for k, v in h.items(): self.send_header(k.replace("_", "-"), v)
        self.end_headers(); self.wfile.write(b)
    def do_POST(self):
        b = self.rfile.read(int(self.headers.get("Content-Length") or 0)); u = up.urlsplit(self.path)
        if u.path == "/tr":   # podstawiony tłumacz: „[język] tekst”, wielkie litery
            q = up.parse_qs(b.decode()); tl = up.parse_qs(u.query).get("tl", [""])[0]
            if tl == "xx": return self.out(b"zepsute", code=500)
            return self.out(json.dumps([[f"[{tl}] {x.upper().replace('&', '&amp;')}", "en"] for x in q.get("q", [])]).encode(), "application/json")
        self.out(page("post", f"<p id=r>{self.path} {b.decode()}</p>").encode())
    def do_GET(self):
        u = up.urlsplit(self.path); p = u.path; q = up.parse_qs(u.query)
        if p == "/raz":   # przez pierwszą chwilę zrywa połączenie, potem działa
            k = u.query; RAZ.setdefault(k, time.time())
            if time.time() - RAZ[k] < 0.9: self.close_connection = True; self.connection.close(); return
            return self.out(page("działa", "<p>już działa</p>").encode())
        if p == "/v.mp4": return self.out(MP4, "video/mp4", Accept_Ranges="none")
        if p == "/doc.pdf": return self.out(PDF, "application/pdf")
        if p == "/plik":
            n = q["n"][0]; b = b"x" * 20000; self.send_response(200); self.send_header("Content-Type", "application/octet-stream"); self.send_header("Content-Length", str(len(b))); self.send_header("Content-Disposition", "attachment; filename*=UTF-8''" + up.quote(n)); self.end_headers()
            self.wfile.write(b[:10000]); self.wfile.flush(); time.sleep(float(q.get("s", ["0"])[0])); self.wfile.write(b[10000:]); return
        if p.startswith("/sb/"): return self.out(json.dumps([{"videoID": "dQw4w9WgXcQ", "segments": [{"segment": [30, 40.5], "category": "selfpromo", "actionType": "skip"}, {"segment": [2, 9], "category": "sponsor"}, {"segment": [1, 1], "category": "sponsor"}, {"segment": [5, 6], "category": "inne"}, {"segment": [7, 8], "category": "sponsor", "actionType": "mute"}]},
            {"videoID": "inny", "segments": [{"segment": [0, 5], "category": "sponsor"}]}]).encode(), "application/json")
        if p == "/ciastko": return self.out(page("ciastko", "ok").encode(), Set_Cookie="k=v; Max-Age=99999; Path=/")
        if p == "/widzi": return self.out(page("widzi", f"<p id=r>{self.headers.get('Cookie')}</p>").encode())
        if p == "/przekieruj": return self.out(b"", code=302, Location="/przekieruj")
        if p == "/ua": return self.out(page("ua", f"<p id=r>{self.headers.get('User-Agent')}</p>").encode())
        self.out((STR.get(p) or page(p.strip("/"), f"<p id=r>{self.path}</p>")).encode())
class T(socketserver.ThreadingTCPServer): daemon_threads = True; allow_reuse_address = False
def cert():
    from cryptography import x509; from cryptography.hazmat.primitives import hashes, serialization as s; from cryptography.hazmat.primitives.asymmetric import ec
    k = ec.generate_private_key(ec.SECP256R1()); n = x509.Name([x509.NameAttribute(x509.NameOID.COMMON_NAME, "test")]); t = datetime.datetime.now(datetime.timezone.utc)
    c = x509.CertificateBuilder().subject_name(n).issuer_name(n).public_key(k.public_key()).serial_number(1).not_valid_before(t - datetime.timedelta(1)).not_valid_after(t + datetime.timedelta(9)).sign(k, hashes.SHA256())
    f = os.path.join(D, "cert.pem"); open(f, "wb").write(k.private_bytes(s.Encoding.PEM, s.PrivateFormat.PKCS8, s.NoEncryption()) + c.public_bytes(s.Encoding.PEM)); return f
h = T(("127.0.0.1", P), H); threading.Thread(target=h.serve_forever, daemon=True).start()
c = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); c.load_cert_chain(cert()); z = T(("127.0.0.1", S), H); z.socket = c.wrap_socket(z.socket, server_side=True); threading.Thread(target=z.serve_forever, daemon=True).start()
print("gotowy", flush=True); time.sleep(float(os.environ.get("CZAS", "900")))
