"""Czy jest nowsze Qt z gotowym Qt WebEngine dla Windows niż to, z którego budujemy Lunę?

    python packaging/nowe_qt.py [--wersja 6.11.3]      (domyślnie wersja z .github/workflows/release.yml)
Wypisuje najnowszą pełną wersję; nic nie wypisuje, gdy obecna jest najnowsza. Nowe Qt to poprawki bezpieczeństwa silnika stron.
"""
import re
import sys
import urllib.error
import urllib.request
from pathlib import Path

SERWER = "https://download.qt.io/online/qtsdkrepository/windows_x86"


def pobierz(url):
    """Treść adresu; None, gdy takiego nie ma."""
    try:
        with urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": "nowe_qt/1.0"}), timeout=60) as r:
            return r.read().decode("utf-8", "replace")
    except urllib.error.HTTPError as e:
        if e.code == 404:
            return None
        raise


def wersje(lista):
    """Numery wersji z listy folderów „qt6_6113/” – od najnowszej. Druga część numeru może mieć dwie cyfry, trzecia ma jedną."""
    n = {(int(m[1]), int(m[2]), int(m[3])) for m in re.finditer(r'href="qt6_(\d)(\d{1,2})(\d)/', lista)}
    return sorted(n, reverse=True)


def silnik(w):
    """Data wydania silnika stron („2026-10-22”); None, gdy dla tej wersji jeszcze go nie ma."""
    m = re.search(r"<ReleaseDate>([\d-]+)", pobierz(f"{SERWER}/extensions/qtwebengine/{''.join(map(str, w))}/msvc2022_64/Updates.xml") or "")
    return m and m[1]


def main():
    a = sys.argv[1:]
    if a[:1] == ["--wersja"]:
        obecna = a[1]
    else:
        obecna = re.search(r'QT_WERSJA: "([\d.]+)"', (Path(__file__).parents[1] / ".github/workflows/release.yml").read_text(encoding="utf-8"))[1]
    obecna = tuple(int(x) for x in obecna.split("."))
    data = silnik(obecna) or ""
    for w in wersje(pobierz(f"{SERWER}/desktop/") or ""):
        if w <= obecna:
            return
        n = "".join(map(str, w)); d = silnik(w)
        # sam Qt bywa wcześniej niż silnik stron, a wyższy numer ze starszą datą (6.12.0 po 6.11.3) ma starsze poprawki bezpieczeństwa
        if d and d > data and pobierz(f"{SERWER}/desktop/qt6_{n}/qt6_{n}_msvc2022_64/Updates.xml"):
            print(".".join(map(str, w)))
            return


if __name__ == "__main__":
    main()
