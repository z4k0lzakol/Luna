"""Licencje bibliotek Rust użytych w Lunie, w jednym pliku (MIT, BSD i podobne wymagają dołączenia ich treści).

    python packaging/licencje_rust.py PLIK      (dla systemu, na którym działa skrypt)
"""
import json
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
cel = subprocess.run(["rustc", "-vV"], capture_output=True, text=True, check=True).stdout.split("host: ")[1].split()[0]
meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", cel, "--manifest-path", str(REPO / "rust/Cargo.toml")],
                                 capture_output=True, check=True).stdout)
out = []
for p in sorted((p for p in meta["packages"] if p["source"]), key=lambda p: (p["name"], p["version"])):
    out.append("=" * 78 + f"\n{p['name']} {p['version']} - {p['license']}\n{p['repository'] or ''}\n")
    out += [f.read_text(encoding="utf-8", errors="replace") + "\n" for f in sorted(Path(p["manifest_path"]).parent.iterdir()) if f.is_file() and re.match(r"(LICEN[CS]E|COPYING|COPYRIGHT|NOTICE)", f.name)]
if len(out) < 20:
    raise SystemExit("Nie udało się zebrać licencji bibliotek")
Path(sys.argv[1]).write_text("\n".join(out), encoding="utf-8")
