import json, os, subprocess, sys, threading
EXE = os.environ.get("LUNA_RPC") or os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "..", "target", "luna-adblock", "release", "examples", "rpc.exe")
class Rpc:
    def __init__(self):
        self.p = subprocess.Popen([EXE], stdin=subprocess.PIPE, stdout=subprocess.PIPE, creationflags=0x08000000 if sys.platform == "win32" else 0)
        self.lock = threading.Lock(); log = os.environ.get("LUNA_RPC_LOG"); self.log = open(log, "a", encoding="utf-8", newline="\n") if log else None
        if self.log: self.log.write('["#", []]\n')   # początek nowego procesu: numery silników liczą się od zera
    def __call__(self, m, *a):
        with self.lock:
            s = json.dumps([m, list(a)])
            if self.log: self.log.write(s + "\n"); self.log.flush()
            self.p.stdin.write(s.encode() + b"\n"); self.p.stdin.flush(); r = self.p.stdout.readline()
        if not r: raise RuntimeError("rpc: serwer zakończył pracę przy " + s[:300])
        r = json.loads(r)
        if isinstance(r, dict) and str(r.get("err", "")).startswith("nieznane"): raise RuntimeError(r["err"])
        return r
call = getattr(sys, "_luna_rpc", None)
if call is None: call = sys._luna_rpc = Rpc()
