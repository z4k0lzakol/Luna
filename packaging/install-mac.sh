#!/bin/bash
# Instalacja Luny na macOS jednym poleceniem w Terminalu:
#   curl -fsSL https://raw.githubusercontent.com/z4k0lzakol/Luna/main/packaging/install-mac.sh | bash
#
# Dlaczego tak: Luna nie ma podpisu Apple (Developer ID), więc plik .dmg pobrany przeglądarką dostaje znacznik
# kwarantanny i Gatekeeper pokazuje „Rzecz »Luna« nie została otwarta”. Plik pobrany przez curl tego znacznika
# nie dostaje, a na wszelki wypadek skrypt i tak go zdejmuje (xattr). Nic poza tym nie zmienia w systemie.
set -euo pipefail

# Od wersji 1.1.0 nowa Luna działa na Windows i Linuksie; tu instaluje się ostatnia wersja na macOS.
echo "Uwaga: Luna 1.0.20 to na razie ostatnia wersja na macOS – nie dostaje aktualizacji."

URL="https://github.com/z4k0lzakol/Luna/releases/download/v1.0.20/Luna-macOS-arm64.dmg"

if [ "$(uname -s)" != "Darwin" ]; then
  echo "Ten skrypt jest tylko dla macOS."; exit 1
fi
if [ "$(uname -m)" != "arm64" ]; then
  echo "Luna na macOS działa na Macach z Apple M1 i nowszych (arm64). Ten Mac ma procesor Intel."; exit 1
fi

# /Applications, a gdy brak uprawnień – ~/Applications (bez hasła administratora)
DEST="/Applications"
if [ ! -w "$DEST" ]; then
  DEST="$HOME/Applications"; mkdir -p "$DEST"
fi

TMP="$(mktemp -d)"
MNT=""
cleanup() {
  [ -n "$MNT" ] && hdiutil detach "$MNT" -quiet >/dev/null 2>&1 || true
  rm -rf "$TMP"
}
trap cleanup EXIT

echo "Pobieranie Luny…"
curl -fL --progress-bar -o "$TMP/Luna.dmg" "$URL"
WANT="$(curl -fsSL "${URL%/*}/SHA256SUMS.txt" | awk '$2 ~ /Luna-macOS-arm64\.dmg$/ {print $1}')"
GOT="$(shasum -a 256 "$TMP/Luna.dmg" | awk '{print $1}')"
if [ -z "$WANT" ] || [ "$WANT" != "$GOT" ]; then
  echo "Suma SHA-256 pobranego pliku się nie zgadza – instalacja przerwana. Spróbuj ponownie."; exit 1
fi

echo "Instalowanie w $DEST…"
MNT="$TMP/mnt"; mkdir -p "$MNT"
hdiutil attach "$TMP/Luna.dmg" -nobrowse -readonly -mountpoint "$MNT" -quiet

osascript -e 'tell application "Luna" to quit' >/dev/null 2>&1 || true
for _ in $(seq 1 20); do pgrep -f "$DEST/Luna.app/Contents/MacOS/" >/dev/null || break; sleep 0.5; done
# najpierw pełna kopia obok, dopiero potem podmiana – przy braku miejsca zostaje dotychczasowa Luna
rm -rf "$DEST/Luna.app.new" "$DEST/Luna.app.old"
if ! ditto "$MNT/Luna.app" "$DEST/Luna.app.new"; then
  rm -rf "$DEST/Luna.app.new"; echo "Nie udało się skopiować Luny (za mało miejsca?)."; exit 1
fi
[ -d "$DEST/Luna.app" ] && mv "$DEST/Luna.app" "$DEST/Luna.app.old"
if mv "$DEST/Luna.app.new" "$DEST/Luna.app"; then
  rm -rf "$DEST/Luna.app.old"
else
  [ -d "$DEST/Luna.app.old" ] && mv "$DEST/Luna.app.old" "$DEST/Luna.app"
  echo "Nie udało się podmienić Luny w $DEST."; exit 1
fi
xattr -dr com.apple.quarantine "$DEST/Luna.app" 2>/dev/null || true

echo "Gotowe – Luna jest w $DEST. Uruchamiam…"
open "$DEST/Luna.app"
