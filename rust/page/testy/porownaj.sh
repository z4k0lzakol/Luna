#!/bin/bash
# Ten sam scenariusz w oryginale i w Rust na prawdziwym silniku; porównuje dzienniki.   bash porownaj.sh KATALOG_ROBOCZY [py|rs]
# Sieć: wszystko poza 127.0.0.1 i *.localhost jest odcięte. TYLKO=słowo,słowo – wybrane części.
T="$1"; H="$(cd "$(dirname "$0")" && pwd)"; PY="${PYTHON:-/c/Users/User/AppData/Local/Python/bin/python.exe}"; W() { cygpath -m "$1" 2>/dev/null || echo "$1"; }
P=48211; S=48212; Z=48213; mkdir -p "$T"
export QT_QPA_PLATFORM=offscreen LUNA_NO_SOUND=1 LUNA_NO_WELCOME=1 PYTHONIOENCODING=utf-8 QTWEBENGINE_CHROMIUM_FLAGS='--disable-gpu --host-resolver-rules="MAP * ~NOTFOUND , EXCLUDE 127.0.0.1 , EXCLUDE localhost , EXCLUDE *.localhost"'
"$PY" "$(W "$H/serwer.py")" $P $S "$(W "$T")" > "$T/serwer.log" 2>&1 & SRV=$!; trap 'kill $SRV' EXIT; sleep 2; grep -q gotowy "$T/serwer.log" || { cat "$T/serwer.log"; exit 1; }
IKONY='import sys, os; sys.path.insert(0, sys.argv[1]); import luna; from luna import *
os.makedirs(luna.ICONS, exist_ok=True)
for u in [x["url"] for x in luna.DEFAULTS] + list(luna.ENGINES.values()) + list(luna.PROVIDERS.values()) + ["https://open.spotify.com", "https://discord.com"]: open(luna.icon_path(u), "wb").close()'
for v in ${2:-py rs}; do
  rm -rf "${T:?}/dom_${v:?}"; mkdir -p "$T/dom_$v"; export USERPROFILE="$(W "$T/dom_$v")" HOME="$(W "$T/dom_$v")"
  "$PY" -c "$IKONY" "$(W "$H/../../..")"   # puste ikony: Store nie pyta sieci
  if [ $v = py ]; then timeout -k 5 280 "$PY" "$(W "$H/scenariusz.py")" $P $S $Z "$(W "$T/$v.log")" > "$T/$v.out" 2>&1; else timeout -k 5 280 "$CARGO_TARGET_DIR/debug/examples/scenariusz.exe" $P $S $Z "$(W "$T/$v.log")" "$(W "$H/scenariusz.txt")" > "$T/$v.out" 2>&1; fi; echo "$v: kod $?"
done
[ -f "$T/py.log" ] && [ -f "$T/rs.log" ] && "$PY" "$(W "$H/roznice.py")" "$(W "$T/py.log")" "$(W "$T/rs.log")"
