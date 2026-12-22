"""Obrazy stron ustawień, parowania i menu wysyłania: oryginał i Rust na tych samych danych, porównanie piksel po pikselu.

    python tests/obrazy.py KATALOG_ROBOCZY [skala]     (CARGO_TARGET_DIR/debug/examples/uslugi; czcionki Luny: KATALOG_ROBOCZY/fonty)
"""
import json, os, shutil, subprocess, sys, tempfile
from pathlib import Path
TU = Path(__file__).resolve().parent; ROB = Path(sys.argv[1]); SK = sys.argv[2] if len(sys.argv) > 2 else "1"; T = Path(tempfile.mkdtemp(prefix="obrazy_", dir=ROB)); print("wyniki:", T.as_posix())
EXE = Path(os.environ["CARGO_TARGET_DIR"]) / "debug/examples" / ("uslugi.exe" if os.name == "nt" else "uslugi")
fp = lambda c: c * 64
P = {"a" * 16: {"name": "Telefon Oli", "type": "phone", "fp": fp("a"), "token": "t", "addr": "127.0.0.1", "port": 9, "since": 1}, "b" * 16: {"name": "Laptop „Żółw” & spółka", "type": "desktop", "fp": fp("b"), "token": "t", "addr": "127.0.0.1", "port": 9, "since": 1}, "c" * 16: {"name": "Coś", "type": "inne", "fp": fp("c"), "token": "t", "addr": "127.0.0.1", "port": 9, "since": 1}}
NEAR = [["a" * 16, "Telefon Oli", "phone", fp("a"), "127.0.0.1", 9], ["d" * 16, "Tablet", "tablet", fp("d"), "127.0.0.1", 9], ["e" * 16, "Stary laptop", "desktop", fp("e"), "127.0.0.1", 9]]
CZAS = 1767441845
FOLD = (T / "chmura").as_posix(); os.makedirs(FOLD)
S = lambda **k: {"sync": {"device": "0123456789ab", "name": "Komputer w domu", **k}}
def L(on=True, peers=P, link=None, **s): return {"dane": {"link": {"on": on, "feat": {}, **(link or {})}, **s}, "peers": peers}
GIT = {"repo": Path(TU).parents[2].as_posix()}
ST = lambda **k: {"checked": CZAS, "behind": 0, "dirty": False, "error": "", "auth": True, "changes": [], **k}
SCENY = {
    "urz_wylaczone": {"page": "devices", **L(False, {})}, "urz_puste": {"page": "devices", "start": 1, **L(True, {})},
    "urz_lista": {"page": "devices", "start": 1, "near": NEAR, **L(link={"last_sync": {"a" * 16: CZAS}, "feat": {"clip": True, "remote": False, "files": False}})},
    "urz_wylaczone_sparowane": {"page": "devices", **L(False)},
    "sync_bez_sejfu": {"page": "sync", "bez_sejfu": 1, "dane": S()}, "sync_wylaczona": {"page": "sync", "dane": S(folder="")}, "sync_brakuje": {"page": "sync", "dane": S(on=True, folder="")},
    "sync_folder": {"page": "sync", "dane": S(on=True, folder=FOLD, last_write=CZAS, last_read=CZAS - 86400)}, "sync_wlacz": {"page": "sync", "dane": S(folder=""), "klik": "Synchronizuj ten komputer"},
    "sync_ok": {"page": "sync", "pw": "haslo-testowe", "dane": S(on=True, folder=FOLD, last_write=CZAS, last_read=CZAS)}, "sync_blad": {"page": "sync", "pw": "haslo-testowe", "sync_error": "Plik abc.lunasync: inne hasło synchronizacji – ustaw to samo hasło na wszystkich komputerach.", "dane": S(on=True, folder=FOLD, last_write=0)},
    "akt_sklep": {"page": "updates", "up": {"msix": True}}, "akt_instalator": {"page": "updates", "up": {"kind": "win"}}, "akt_reczna": {"page": "updates", "up": {}},
    "akt_bez_sieci": {"page": "updates", "up": {"kind": "win", "api": "http://127.0.0.1:1/x"}, "klik": "Sprawdź teraz"},
    "akt_git": {"page": "updates", "up": GIT}, "akt_git_zajete": {"page": "updates", "up": GIT, "busy": 1, "state": ST()}, "akt_git_aktualna": {"page": "updates", "up": GIT, "state": ST()},
    "akt_git_nowe": {"page": "updates", "up": GIT, "state": ST(behind=7, changes=["Szybsze karty", "Poprawki <b>wyglądu</b> & inne", "Trzecia", "Czwarta", "Piąta", "Szósta"])},
    "akt_git_brudne": {"page": "updates", "up": GIT, "state": ST(behind=1, dirty=True, changes=["Zmiana"])}, "akt_git_logowanie": {"page": "updates", "up": GIT, "state": ST(auth=False, error="brak logowania do GitHuba")}, "akt_git_blad": {"page": "updates", "up": GIT, "state": ST(error="fatal: unable to access")},
    "para": {"page": "pair", "start": 1, "qr": (T / "qr.png").as_posix(), "paired": {"name": "Telefon testowy", "type": "phone"}, **L(True, {})},
    "menu_wylaczone": {"page": "menu", **L(False)}, "menu_puste": {"page": "menu", "start": 1, **L(True, {})}, "menu_urzadzenia": {"page": "menu", "start": 1, "near": NEAR, **L()},
}
SRC = {"rs": [str(EXE)], "py": [sys.executable, str(TU / "uslugi.py")]}
def dom(v, n, s):
    d = T / f"dom_{v}" / n; d.mkdir(parents=True); (ROB / "fonty").exists() and shutil.copytree(ROB / "fonty", d / ".luna_fonty")
    (d / ".luna_ustawienia.json").write_text(json.dumps(s.get("dane") or {}, ensure_ascii=False), encoding="utf-8")
    if "peers" in s: (d / ".luna_polaczenie.json").write_text(json.dumps({"id": "0" * 16, "name": "Komputer testowy", "type": "desktop", "peers": s["peers"]}, ensure_ascii=False), encoding="utf-8")
    return d
ENV = {"QT_QPA_PLATFORM": "offscreen", "LUNA_NO_SOUND": "1", "QT_SCALE_FACTOR": SK, "PYTHONIOENCODING": "utf-8", "OneDrive": "C:/Chmura/OneDrive", "QTWEBENGINE_CHROMIUM_FLAGS": "--disable-gpu --log-level=3", "QT_QPA_FONTDIR": "C:/Windows/Fonts"}
WYB = sys.argv[3].split(",") if len(sys.argv) > 3 else None
for n, s in SCENY.items():
    if WYB and not any(n.startswith(w) for w in WYB): continue
    s = dict(s, name_=n); (T / f"{n}.json").write_text(json.dumps(s, ensure_ascii=False), encoding="utf-8")
    for v in ("py", "rs"):
        d = dom(v, n, s).as_posix(); r = subprocess.run([*SRC[v], "obrazy", str(T / f"{n}.json"), str(T / v)], env={**os.environ, **ENV, "USERPROFILE": d, "HOME": d}, capture_output=True, timeout=90)
        out = (r.stdout + r.stderr).decode("utf-8", "replace").strip()
        if r.returncode or "nie zapisano" in out or "Traceback" in out or "panicked" in out: print(f"{n} {v}: kod {r.returncode}\n{out[-1500:]}")
for v in ("py", "rs"): (T / v / "info.json").write_text('{"style": ""}')
sys.exit(subprocess.run([sys.executable, str(TU.parents[1] / "ui/tests/porownaj.py"), str(T / "py"), str(T / "rs")], env={**os.environ, "QT_QPA_PLATFORM": "offscreen"}).returncode)
