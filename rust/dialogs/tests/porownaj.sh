#!/bin/bash
# Ustawienia i okna: te same kroki w luna.py i w Rust, porównanie obrazów, stanów i plików.   bash porownaj.sh KATALOG_ROBOCZY [wzorce nazw ciągów…]
# Każde uruchomienie pisze do nowego podkatalogu (nic nie jest usuwane). Czcionki Luny: KATALOG_ROBOCZY/fonty.
set -e; H="$(cd "$(dirname "$0")" && pwd)"; PY="${PYTHON:-/c/Users/User/AppData/Local/Python/bin/python.exe}"; W() { cygpath -m "$1" 2>/dev/null || echo "$1"; }
mkdir -p "$1"; T="$(mktemp -d "$1/proba_XXXXXX")"; echo "wyniki: $T"; F="$1/fonty"; shift
export QT_QPA_PLATFORM=offscreen LUNA_NO_SOUND=1 QT_SCALE_FACTOR="${SKALA:-1}" PYTHONIOENCODING=utf-8 QTWEBENGINE_CHROMIUM_FLAGS="--disable-gpu --log-level=3"
"$PY" "$(W "$H/dane.py")" "$(W "$T/dane.json")"
for v in py rs; do
  mkdir -p "$T/dom" "$T/$v"; [ -d "$F" ] && cp -r "$F" "$T/dom/.luna_fonty"; D="$(W "$T/dom")"   # ta sama ścieżka w obu wersjach (widać ją w oknach)
  ( export USERPROFILE="$D" HOME="$D" LOCALAPPDATA="$D/lokalne" APPDATA="$D/roam"; "$PY" "$(W "$H/przygotuj.py")" "$D"
    if [ $v = py ]; then "$PY" "$(W "$H/okna.py")" "$(W "$T/dane.json")" "$(W "$T/py")" "$@"; else "$CARGO_TARGET_DIR/debug/examples/okna.exe" "$(W "$T/dane.json")" "$(W "$T/rs")" "$@"; fi ) 2>&1 | grep -v "^js:\|propagateSizeHints" || true
  mv "$T/dom" "$T/dom_$v"
done
for v in py rs; do [ -f "$T/$v/kroki.json" ] || { echo "BŁĄD: $v nie skończył"; exit 1; }; done
QT_SCALE_FACTOR=1 "$PY" "$(W "$H/../../ui/tests/porownaj.py")" "$(W "$T/py")" "$(W "$T/rs")"; "$PY" "$(W "$H/kroki.py")" "$(W "$T/py")" "$(W "$T/rs")"
