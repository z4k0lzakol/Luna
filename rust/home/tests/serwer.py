# Pośrednik HTTP udający wyszukiwarki; zapisuje, o co pytano i czy pytający zrezygnował przed odpowiedzią.   python serwer.py PORT PLIK
import json, socket, sys, threading, time
from urllib.parse import unquote
port, plik = int(sys.argv[1]), sys.argv[2]; s = socket.socket(); s.bind(("127.0.0.1", port)); s.listen(50); lock = threading.Lock()
def zapisz(t):
    with lock, open(plik, "a", encoding="utf-8") as f: f.write(t + "\n")
def obsluga(c):
    d = b""
    while b"\r\n\r\n" not in d:
        x = c.recv(4096)
        if not x: return c.close()
        d += x
    adres = d.split(b" ", 2)[1].decode()
    if not adres.startswith("http://") or ".test/" not in adres: c.sendall(b"HTTP/1.1 502 X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"); return c.close()
    ua = [x for x in d.decode("latin-1").split("\r\n") if x.lower().startswith("user-agent")]; q = unquote(adres.split("q=")[1]); stan = "ok"
    if "wolno" in q:
        c.settimeout(0.7)
        try: stan = "przerwane" if c.recv(10) == b"" else "?"
        except TimeoutError: pass
        except OSError: stan = "przerwane"
    zapisz(f"{adres} {ua} {stan}")
    b = b"[zepsute" if q == "zepsute" else '["latin", ["\u00f3semka", "druga"]]'.encode("latin-1") if q == "latin" else json.dumps([q, [q + " jeden", q + " dwa ż"]], ensure_ascii=False).encode()
    try: c.sendall(b"HTTP/1.1 %s\r\nContent-Type: application/json\r\nContent-Length: %d\r\nConnection: close\r\n\r\n" % (b"500 Blad" if q == "blad" else b"200 OK", len(b)) + b)
    except OSError: pass
    c.close()
while True: c, _ = s.accept(); threading.Thread(target=obsluga, args=(c,), daemon=True).start()
