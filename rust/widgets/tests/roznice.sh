#!/bin/bash
# Porównanie obliczeń z oryginałem w tymczasowym katalogu domowym.   bash roznice.sh KATALOG_ROBOCZY [ziarno]
set -e; T="$1"; H="$(cd "$(dirname "$0")" && pwd)"; PY="${PYTHON:-/c/Users/User/AppData/Local/Python/bin/python.exe}"; W() { cygpath -m "$1" 2>/dev/null || echo "$1"; }
mkdir -p "$T/dom_r"; export QT_QPA_PLATFORM=offscreen LUNA_NO_SOUND=1 PYTHONIOENCODING=utf-8 USERPROFILE="$(W "$T/dom_r")" HOME="$(W "$T/dom_r")"
"$PY" "$(W "$H/roznice.py")" "$(W "$T")" "$CARGO_TARGET_DIR/debug/examples/roznice.exe" $2
