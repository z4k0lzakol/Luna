"""Pakiet MSIX Luny dla Sklepu Microsoft – z gotowego folderu dist/Luna (packaging/zbuduj_rust.ps1).

Użycie:  python packaging/msix/build_msix.py --version 1.0.18 [--name ...] [--publisher ...] [--publisher-name ...]
         [--display-name ...]
Wynik:   dist/sklep/Luna-<wersja>-Windows-Store.msix – BEZ podpisu: Sklep Microsoft podpisuje pakiet sam przy
         wysłaniu. Tożsamość (--name, --publisher, --publisher-name) podaje Partner Center → Tożsamość produktu;
         bez niej powstaje pakiet testowy (tożsamość „Luna.Test”), którego Sklep nie przyjmie.
Potrzebny Windows SDK (makeappx.exe) – jest na maszynach GitHub Actions z Windows.
"""
import argparse
import glob
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
TEST_NAME, TEST_PUBLISHER = "Luna.Test", "CN=Luna Test"

# (plik, szerokość, wysokość, wypełnienie logo) – rozmiary wymagane przez manifest i Sklep
ASSETS = [
    ("StoreLogo.png", 50, 50, 0.9),
    ("Square44x44Logo.png", 44, 44, 0.9),
    ("Square44x44Logo.targetsize-44_altform-unplated.png", 44, 44, 0.9),   # pasek zadań bez tła kafelka
    ("Square44x44Logo.targetsize-24_altform-unplated.png", 24, 24, 0.95),
    ("Square44x44Logo.targetsize-256_altform-unplated.png", 256, 256, 0.9),
    ("Square150x150Logo.png", 150, 150, 0.6),
    ("Wide310x150Logo.png", 310, 150, 0.6),
    ("LargeTile.png", 310, 310, 0.6),
]


def msix_version(v):
    """1.0.18 → 1.0.18.0 (Sklep wymaga zera w czwartej części)."""
    parts = [int(p) for p in re.findall(r"\d+", v)][:3]
    if len(parts) != 3:
        raise SystemExit(f"Zła wersja: {v!r}")
    return ".".join(map(str, parts)) + ".0"


def xml_attr(s):
    return s.replace("&", "&amp;").replace('"', "&quot;").replace("<", "&lt;").replace(">", "&gt;")


def manifest(name, publisher, publisher_name, version, display_name="Luna"):
    t = (HERE / "AppxManifest.xml").read_text(encoding="utf-8")
    for k, v in (("NAME", name), ("PUBLISHER", publisher), ("PUBLISHER_NAME", publisher_name), ("VERSION", version),
                 ("DISPLAY_NAME", display_name)):
        t = t.replace("{{" + k + "}}", xml_attr(v))
    if re.search(r"\{\{[A-Z_]+\}\}", t):
        raise SystemExit("W manifeście zostało niewypełnione pole")
    return t


def make_assets(dst):
    from PIL import Image
    logo = Image.open(ROOT / "luna-logo.png").convert("RGBA")
    logo = logo.crop(logo.getbbox() or (0, 0, *logo.size))
    dst.mkdir(parents=True, exist_ok=True)
    for name, w, h, fill in ASSETS:
        side = max(1, int(min(w, h) * fill))
        icon = logo.copy(); icon.thumbnail((side, side), Image.LANCZOS)
        img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        img.paste(icon, ((w - icon.width) // 2, (h - icon.height) // 2), icon)
        img.save(dst / name)


def makeappx():
    found = sorted(glob.glob(r"C:\Program Files (x86)\Windows Kits\10\bin\10.*\x64\makeappx.exe"))
    if not found:
        raise SystemExit("Brak makeappx.exe (Windows SDK)")
    return found[-1]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--version", required=True)
    ap.add_argument("--name", default="")
    ap.add_argument("--publisher", default="")
    ap.add_argument("--publisher-name", default="")
    ap.add_argument("--display-name", default="", help="nazwa zarezerwowana w Partner Center")
    ap.add_argument("--src", default=str(ROOT / "dist" / "Luna"))
    ap.add_argument("--out", default=str(ROOT / "dist" / "sklep"))
    ap.add_argument("--manifest-only", action="store_true", help="tylko folder z manifestem i ikonami (sprawdzanie)")
    a = ap.parse_args()
    name = a.name or TEST_NAME
    publisher = a.publisher or TEST_PUBLISHER
    publisher_name = a.publisher_name or "Kasper Stęclik"
    ver = msix_version(a.version)
    out = Path(a.out); stage = out / "pakiet"
    shutil.rmtree(stage, ignore_errors=True)
    if a.manifest_only:
        stage.mkdir(parents=True)
    else:
        src = Path(a.src)
        if not (src / "Luna.exe").is_file():
            raise SystemExit(f"Brak {src / 'Luna.exe'} – najpierw zbuduj Lunę (packaging/zbuduj_rust.ps1)")
        shutil.copytree(src, stage)
    (stage / "AppxManifest.xml").write_text(manifest(name, publisher, publisher_name, ver, a.display_name or "Luna"), encoding="utf-8")
    make_assets(stage / "Assets")
    if a.manifest_only:
        print(stage); return
    pkg = out / f"Luna-{a.version}-Windows-Store.msix"
    pkg.unlink(missing_ok=True)
    subprocess.run([makeappx(), "pack", "/d", str(stage), "/p", str(pkg), "/o"], check=True)
    shutil.rmtree(stage, ignore_errors=True)
    kind = "testowy (bez tożsamości ze Sklepu)" if name == TEST_NAME else "dla Sklepu"
    print(f"Pakiet {kind}: {pkg}  ({pkg.stat().st_size // (1024 * 1024)} MB, {name}, {publisher}, {ver})")


if __name__ == "__main__":
    sys.exit(main())
