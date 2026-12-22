#!/bin/bash
# Animacje, przewijanie, dźwięki: Rust i oryginał, potem porównanie wyników.   bash ruch.sh KATALOG_ROBOCZY
set -e; T="$1"; H="$(cd "$(dirname "$0")" && pwd)"; PY="${PYTHON:-/c/Users/User/AppData/Local/Python/bin/python.exe}"; W() { cygpath -m "$1" 2>/dev/null || echo "$1"; }
export QT_QPA_PLATFORM=offscreen LUNA_NO_SOUND=1 PYTHONIOENCODING=utf-8 USERPROFILE="$(W "$T/dom_ruch")" HOME="$(W "$T/dom_ruch")"; rm -rf "$T/dom_ruch" "$T/ruch_py" "$T/ruch_rs"; mkdir -p "$T/dom_ruch"
"$CARGO_TARGET_DIR/debug/examples/ruch.exe" "$(W "$T/ruch_rs")"; "$PY" "$(W "$H/ruch.py")" "$(W "$T/ruch_py")" "$(W "$T/ruch_rs")"
