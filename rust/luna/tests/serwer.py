# Strony testowe (127.0.0.1): /s?t=tytuł&c=tło&h=wysokość&i=ikona, /art – artykuł, /login – logowanie, /otp – kod.   python serwer.py PORT
import http.server, socketserver, sys, urllib.parse as up
P = "Zażółć gęślą jaźń. To jest dłuższy akapit artykułu testowego, który ma wystarczająco dużo tekstu, aby tryb czytania uznał go za treść. "
CENA = ["249,00 zł"]   # /ustaw?v=… zmienia cenę na /cena (puste – bez ceny), doczytywaną skryptem jak w sklepach
class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *a): pass
    def out(self, b, t="text/html; charset=utf-8"):
        self.send_response(200); self.send_header("Content-Type", t); self.send_header("Content-Length", str(len(b))); self.send_header("Cache-Control", "no-store"); self.end_headers(); self.wfile.write(b)
    def do_POST(self): self.rfile.read(int(self.headers.get("Content-Length") or 0)); self.out("<title>po wysłaniu</title><body style='background:#222'>".encode())
    def do_GET(self):
        u = up.urlsplit(self.path); q = {k: v[0] for k, v in up.parse_qs(u.query).items()}; c = "#" + q.get("c", "222222"); css = f"<style>::-webkit-scrollbar{{display:none}}body{{margin:0;background:{c};color:#ddd;font:16px Inter}}#x{{height:{q.get('h', '100')}px}}</style>"
        if u.path == "/ustaw": CENA[0] = q.get("v", ""); return self.out(b"ok", "text/plain")
        if u.path == "/cena": return self.out(("<!doctype html><html lang=pl><meta charset=utf-8><title>Teleskop Newton 150/750 – sklep</title><style>body{margin:0;background:#1b1b1e;color:#eee;font:16px sans-serif;padding:40px}.p{font-size:40px;margin:20px 0;width:260px}</style><h1>Teleskop Newton 150/750</h1><div class=box><p>Dostępny od ręki</p><div id=c></div></div><script>setTimeout(function(){var v=" + repr(CENA[0]) + ";if(v)document.getElementById('c').innerHTML='<div class=p>'+v+'</div>'},900)</script>").encode())
        if u.path == "/i.svg": return self.out(f"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'><rect width='32' height='32' fill='{c}'/></svg>".encode(), "image/svg+xml")
        b = {"/s": "<div id=x></div>", "/art": "<article><h1>Artykuł</h1>" + f"<p>{P * 4}</p>" * 6 + "</article>", "/login": "<form method=post action=/po><input name=login id=u><input type=password name=haslo id=p><button>Zaloguj</button></form>", "/karta": "<form method=post action=/po><input autocomplete=cc-name name=n><input autocomplete=cc-number name=c><input autocomplete=cc-exp name=e><input autocomplete=cc-csc name=v><button>Płacę</button></form>", "/pisz": "<form method=post action=/po style='padding:30px'><h1>Forum</h1><p>Twoja odpowiedź</p><textarea name=tresc rows=8 cols=70></textarea><br><button>Wyślij</button></form>", "/otp": "<form method=post action=/po><input name=otp autocomplete=one-time-code><button>OK</button></form>"}.get(u.path)
        if b is None: return self.out(b"", "text/plain")
        ic = f"<link rel=icon type='image/svg+xml' href='/i.svg?c={q['i']}'>" if "i" in q else "<link rel=icon href='data:,'>"
        self.out(f"<!doctype html><html lang=pl><meta charset=utf-8><title>{q.get('t', '')}</title>{ic}{css}{b}".encode())
class S(socketserver.ThreadingMixIn, http.server.HTTPServer): daemon_threads = True; handle_error = lambda *a: None
if __name__ == "__main__": S(("127.0.0.1", int(sys.argv[1])), H).serve_forever()
