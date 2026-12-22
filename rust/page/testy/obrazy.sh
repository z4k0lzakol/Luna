#!/bin/bash
# Okienka stron piksel po pikselu: oryginał i Rust.   bash obrazy.sh KATALOG_ROBOCZY [skala ekranu] ; KATALOG/fonty – kroje Luny
T="${1:?podaj katalog roboczy}"; S="${2:-1}"; H="$(cd "$(dirname "$0")" && pwd)"; PY="${PYTHON:-/c/Users/User/AppData/Local/Python/bin/python.exe}"; W() { cygpath -m "$1" 2>/dev/null || echo "$1"; }
export QT_QPA_PLATFORM=offscreen LUNA_NO_SOUND=1 QT_SCALE_FACTOR="$S" PYTHONIOENCODING=utf-8 QTWEBENGINE_CHROMIUM_FLAGS='--disable-gpu --host-resolver-rules="MAP * ~NOTFOUND"'
IKONY='import sys, os; sys.path.insert(0, sys.argv[1]); import luna; from luna import *
os.makedirs(luna.ICONS, exist_ok=True)
for u in [x["url"] for x in luna.DEFAULTS] + list(luna.ENGINES.values()) + list(luna.PROVIDERS.values()) + ["https://open.spotify.com", "https://discord.com"]: open(luna.icon_path(u), "wb").close()'
for v in py rs; do
  rm -rf "${T:?}/dom_${v:?}" "${T:?}/${v:?}${S:?}"; mkdir -p "$T/dom_$v" "$T/$v$S"; [ -d "$T/fonty" ] && cp -r "$T/fonty" "$T/dom_$v/.luna_fonty"
  export USERPROFILE="$(W "$T/dom_$v")" HOME="$(W "$T/dom_$v")"; "$PY" -c "$IKONY" "$(W "$H/../../..")"
  if [ $v = py ]; then timeout -k 5 100 "$PY" "$(W "$H/obrazy.py")" "$(W "$T/py$S")" > "$T/py.out" 2>&1; else timeout -k 5 100 "$CARGO_TARGET_DIR/debug/examples/obrazy.exe" "$(W "$T/rs$S")" "$(W "$T/py$S")" > "$T/rs.out" 2>&1; fi; echo "$v: kod $?"
done
mkdir -p "$T/qr$S"; mv -f "$T/py$S"/qr_*.png "$T/qr$S/"; QT_SCALE_FACTOR=1 "$PY" "$(W "$H/../../ui/tests/porownaj.py")" "$(W "$T/py$S")" "$(W "$T/rs$S")"
