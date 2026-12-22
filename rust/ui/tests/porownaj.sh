#!/bin/bash
# Rysuje to samo oryginałem i wersją w Rust w tymczasowym katalogu domowym i porównuje.   bash porownaj.sh KATALOG_ROBOCZY [skala ekranu]
set -e; T="$1"; S="${2:-1}"; H="$(cd "$(dirname "$0")" && pwd)"; PY="${PYTHON:-/c/Users/User/AppData/Local/Python/bin/python.exe}"
mkdir -p "$T"; for v in py rs; do rm -rf "$T/dom_$v" "$T/$v$S"; mkdir -p "$T/dom_$v/.luna_ikony" "$T/$v$S"; cp "$H/../dane/logo.png" "$T/dom_$v/.luna_ikony/google.com.png"; [ -d "$T/fonty" ] && cp -r "$T/fonty" "$T/dom_$v/.luna_fonty"; done
export QT_QPA_PLATFORM="${QPA:-offscreen}" LUNA_NO_SOUND=1  QT_QPA_FONTDIR="${QT_QPA_FONTDIR:-C:/Windows/Fonts}" QT_SCALE_FACTOR="$S" PYTHONIOENCODING=utf-8
W() { cygpath -m "$1" 2>/dev/null || echo "$1"; }
USERPROFILE="$(W "$T/dom_py")" HOME="$(W "$T/dom_py")" "$PY" "$(W "$H/obrazy.py")" "$(W "$T/py$S")"
USERPROFILE="$(W "$T/dom_rs")" HOME="$(W "$T/dom_rs")" "$CARGO_TARGET_DIR/debug/examples/obrazy.exe" "$(W "$T/rs$S")"
QT_SCALE_FACTOR=1 "$PY" "$(W "$H/porownaj.py")" "$(W "$T/py$S")" "$(W "$T/rs$S")"
