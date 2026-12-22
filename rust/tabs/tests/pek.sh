#!/bin/bash
# Karty, adresy i formularze w wersji Rust (scenariusze tests/test_keychain.py), części równolegle.   bash pek.sh KATALOG_ROBOCZY [części…]
# Sieć: tylko 127.0.0.1 i *.localhost. Na końcu sprawdza, że numer karty nie wyszedł na ekran ani do plików Luny (brak CVC w sejfie sprawdza część „karta”).
H="$(cd "$(dirname "$0")" && pwd)"; W() { cygpath -m "$1" 2>/dev/null || echo "$1"; }; mkdir -p "$1"; T="$(mktemp -d "$1/pek_XXXXXX")"; echo "wyniki: $T"; shift
export QT_QPA_PLATFORM=offscreen LUNA_NO_SOUND=1 LUNA_NO_WELCOME=1 PYTHONIOENCODING=utf-8 QTWEBENGINE_CHROMIUM_FLAGS='--disable-gpu --log-level=3 --host-resolver-rules="MAP * ~NOTFOUND , EXCLUDE *.localhost , EXCLUDE 127.0.0.1"'
for c in ${@:-karta ramka adres formularz nigdy prywatny pek}; do ( mkdir -p "$T/$c"; D="$(W "$T/$c")"; USERPROFILE="$D" HOME="$D" timeout -k 5 110 "$CARGO_TARGET_DIR/debug/examples/karty.exe" pek "$c" > "$T/$c.out" 2>&1; echo "kod $?" >> "$T/$c.out" ) & done; wait
grep -h "FAIL\|sprawdzeń\|panicked\|^kod [1-9]" "$T"/*.out; grep -l "4111111111111111\|4242424242424242\|4111 1111" "$T"/*.out && echo "BŁĄD: numer karty na wyjściu"
L="$(grep -rlaE "4111111111111111|4242424242424242" "$T" --exclude=*.out)"; [ -z "$L" ] && echo "numeru karty nie ma w żadnym pliku" || { echo "BŁĄD: numer karty w plikach:"; echo "$L"; }
