# Lokalny serwer stron testowych (127.0.0.1).   python serwer.py PORT
import base64, http.server, math, socketserver, struct, sys, threading, time, urllib.parse as up
def wav():
    n = 8000; d = b"".join(struct.pack("<h", int(9000 * math.sin(i * .3))) for i in range(n)); return b"RIFF" + struct.pack("<I", 36 + len(d)) + b"WAVEfmt " + struct.pack("<IHHIIHH", 16, 1, 1, n, n * 2, 2, 16) + b"data" + struct.pack("<I", len(d)) + d
WAV = wav()
class H(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    def log_message(self, *a): pass
    def out(self, b, t="text/html; charset=utf-8"):
        self.send_response(200); self.send_header("Content-Type", t); self.send_header("Content-Length", str(len(b))); self.send_header("Cache-Control", "no-store"); self.end_headers(); self.wfile.write(b)
    def do_POST(self): b = self.rfile.read(int(self.headers.get("Content-Length") or 0)); self.out(f"<title>post {b.decode()}</title>".encode())
    def do_GET(self):
        u = up.urlsplit(self.path); q = {k: v[0] for k, v in up.parse_qs(u.query).items()}; c = "#" + q.get("c", "222222")
        if u.path == "/a.wav": return self.out(WAV, "audio/wav")
        if u.path == "/i.svg": return self.out(f"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'><rect width='32' height='32' fill='{c}'/></svg>".encode(), "image/svg+xml")
        if u.path == "/wolna": time.sleep(float(q.get("s", "1")))
        if u.path != "/s" and u.path != "/wolna": return self.out(b"", "text/plain")
        self.out((f"<!doctype html><html lang=pl><meta charset=utf-8><title>{q.get('t', '')}</title>" + (f"<link rel=icon type='image/svg+xml' href='/i.svg?c={q['i']}'>" if "i" in q else "<link rel=icon href='data:,'>")
            + f"<style>::-webkit-scrollbar{{display:none}}body{{margin:0;background:{c}}}#x{{height:{q.get('h', '100')}px}}</style><div id=x></div>" + ("<audio src='/a.wav' autoplay loop></audio>" if "a" in q else "")
            + (f"<a href='/s?t=Cel' target=_blank style='position:absolute;left:0;top:0;width:200px;height:200px'></a>" if "l" in q else "")).encode())
class S(socketserver.ThreadingMixIn, http.server.HTTPServer): daemon_threads = True; handle_error = lambda *a: None
print("gotowy", flush=True); S(("127.0.0.1", int(sys.argv[1])), H).serve_forever()
