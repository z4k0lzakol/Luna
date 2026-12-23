"""Qt z Qt WebEngine dla budowania Luny (Windows, Linux x86_64, macOS) – prosto z oficjalnego serwera Qt, z kontrolą sum.

    python packaging/pobierz_qt.py C:\\Qt [--wersja 6.11.3] [--tylko qtwebchannel]
Wynik: <folder>/<wersja>/<msvc2022_64 | gcc_64 | macos>, dla systemu, na którym działa skrypt. (aqtinstall 3.3 nie zna jeszcze układu folderów Qt 6.11.)
"""
import argparse
import hashlib
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request
import xml.etree.ElementTree as ET
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

SERWER = "https://download.qt.io/online/qtsdkrepository"
# system: (folder serwera, końcówka folderu Qt, architektura pakietów, folder silnika, architektura silnika, folder wynikowy, pliki do sprawdzenia)
SYSTEMY = {
    "win32": ("windows_x86", "_msvc2022_64", "win64_msvc2022_64", "msvc2022_64", "win64_msvc2022_64", "msvc2022_64",
              ("bin/windeployqt.exe", "bin/Qt6WebEngineCore.dll", "bin/QtWebEngineProcess.exe", "bin/Qt6Multimedia.dll", "resources/icudtl.dat")),
    "linux": ("linux_x64", "", "linux_gcc_64", "x86_64", "linux_gcc_64", "gcc_64",
              ("lib/libQt6WebEngineCore.so.6", "libexec/QtWebEngineProcess", "lib/libQt6Multimedia.so.6", "resources/icudtl.dat", "plugins/platforms/libqxcb.so", "lib/libicui18n.so.73")),
    "darwin": ("mac_x64", "", "clang_64", "clang_64", "clang_64", "macos",
               ("bin/macdeployqt", "lib/QtWebEngineCore.framework", "lib/QtMultimedia.framework", "plugins/platforms/libqcocoa.dylib")),
}
DODATKI = ("qtimageformats", "qtmultimedia", "qtpositioning", "qtwebchannel", "qtwebsockets")
ZBEDNE = ("qtdoc-",)


def pobierz(url, cel=None):
    """Treść adresu (albo zapis do pliku – wtedy zwraca SHA-1); do 4 prób."""
    for i in range(4):
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "pobierz_qt/1.0"}), timeout=60) as r:
                if cel is None:
                    return r.read()
                h = hashlib.sha1()
                with open(cel, "wb") as f:
                    while b := r.read(1 << 20):
                        f.write(b); h.update(b)
                return h.hexdigest()
        except OSError as e:
            if i == 3:
                raise SystemExit(f"Nie udało się pobrać {url}: {e}")
            time.sleep(5 * (i + 1))


def paczki(baza, nazwy):
    """(adres, nazwa pliku) archiwów wskazanych pakietów repozytorium `baza`."""
    zostalo, out = set(nazwy), []
    for p in ET.fromstring(pobierz(f"{baza}/Updates.xml")).iter("PackageUpdate"):
        n = p.findtext("Name")
        if n in zostalo:
            zostalo.discard(n)
            for a in (p.findtext("DownloadableArchives") or "").split(","):
                a = a.strip()
                if a and not a.startswith(ZBEDNE):
                    out.append((f"{baza}/{n}/{p.findtext('Version')}{a}", a))
    if zostalo:
        raise SystemExit(f"Brak pakietów Qt na serwerze: {', '.join(sorted(zostalo))}")
    return out


def main():
    a = argparse.ArgumentParser(); a.add_argument("folder"); a.add_argument("--wersja", default="6.11.3"); a.add_argument("--tylko", default="")
    a = a.parse_args(); n = a.wersja.replace(".", ""); sys_, koniec, arch, fs, arch_s, wyn, pliki = SYSTEMY[sys.platform]; cel = Path(a.folder) / a.wersja / wyn
    if cel.exists():
        raise SystemExit(f"Folder {cel} już istnieje")
    pulpit, silnik = f"{SERWER}/{sys_}/desktop/qt6_{n}/qt6_{n}{koniec}", f"{SERWER}/{sys_}/extensions/qtwebengine/{n}/{fs}"
    lista = paczki(pulpit, [f"qt.qt6.{n}.{arch}"] + [f"qt.qt6.{n}.addons.{d}.{arch}" for d in DODATKI]) + paczki(silnik, [f"extensions.qtwebengine.{n}.{arch_s}"])
    lista = [x for x in lista if x[1].startswith(a.tylko)]
    siedem = shutil.which("7z") or shutil.which("7zz")
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp); wynik = tmp / "qt"; wynik.mkdir()

        def jedna(x):
            url, plik = x; suma = pobierz(url, tmp / plik)
            if suma != pobierz(url + ".sha1").decode().split()[0].lower():
                raise SystemExit(f"Zła suma kontrolna: {plik}")
            return plik
        with ThreadPoolExecutor(4) as ex:
            for plik in ex.map(jedna, lista):
                print("pobrano", plik, flush=True)
                polecenie = [siedem, "x", "-y", "-bd", f"-o{wynik}", str(tmp / plik)] if siedem else [r"C:\Windows\System32\tar.exe" if sys.platform == "win32" else "bsdtar", "-xf", str(tmp / plik), "-C", str(wynik)]
                subprocess.run(polecenie, check=True, stdout=subprocess.DEVNULL); (tmp / plik).unlink()
        zagn = wynik / a.wersja / wyn   # część archiwów ma w środku pełną ścieżkę
        if zagn.is_dir():
            for f in zagn.iterdir():
                d = wynik / f.name
                shutil.copytree(f, d, symlinks=True, dirs_exist_ok=True) if f.is_dir() else shutil.copy2(f, d, follow_symlinks=False)
            shutil.rmtree(wynik / a.wersja)
        for f in list(wynik.glob("libicu*")):   # archiwum ICU (Linux) nie ma w środku folderu lib
            shutil.move(str(f), str(wynik / "lib" / f.name))
        cel.parent.mkdir(parents=True, exist_ok=True); shutil.move(str(wynik), str(cel))
    if not a.tylko:
        for p in pliki:
            if not (cel / p).exists():
                raise SystemExit(f"W pobranym Qt brakuje {p}")
    print("Qt gotowe:", cel)


if __name__ == "__main__":
    sys.exit(main())
