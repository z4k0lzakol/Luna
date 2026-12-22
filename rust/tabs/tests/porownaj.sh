#!/bin/bash
# Karty: te same kroki w luna.py i w Rust, porównanie stanów i obrazów.   bash porownaj.sh KATALOG_ROBOCZY [skala] [losowe N ZIARNO]
# Każde uruchomienie pisze do nowego podkatalogu. Czcionki Luny: KATALOG_ROBOCZY/fonty. Sieć: tylko 127.0.0.1. CO=py|rs – jedna strona.
S="${2:-1}"; H="$(cd "$(dirname "$0")" && pwd)"; PY="${PYTHON:-/c/Users/User/AppData/Local/Python/bin/python.exe}"; PORT="${LUNA_PORT:-38931}"; W() { cygpath -m "$1" 2>/dev/null || echo "$1"; }
mkdir -p "$1"; T="$(mktemp -d "$1/proba_XXXXXX")"; echo "wyniki: $T"; "$PY" "$(W "$H/kroki.py")" "$(W "$T/kroki.json")" "${@:3}" || exit 1
export QT_QPA_PLATFORM=offscreen LUNA_NO_SOUND=1 LUNA_NO_WELCOME=1 QT_SCALE_FACTOR="$S" PYTHONIOENCODING=utf-8 QTWEBENGINE_CHROMIUM_FLAGS='--disable-gpu --log-level=3 --mute-audio --autoplay-policy=no-user-gesture-required --host-resolver-rules="MAP * ~NOTFOUND , EXCLUDE 127.0.0.1"'
"$PY" "$(W "$H/serwer.py")" "$PORT" & P=$!; trap 'kill $P 2>/dev/null' EXIT; sleep 1
for v in ${CO:-py rs}; do
  mkdir -p "$T/dom_$v" "$T/$v"; [ -d "$1/fonty" ] && cp -r "$1/fonty" "$T/dom_$v/.luna_fonty"; D="$(W "$T/dom_$v")"
  if [ $v = py ]; then USERPROFILE="$D" HOME="$D" timeout -k 5 500 "$PY" "$(W "$H/karty.py")" "$(W "$T/kroki.json")" "$(W "$T/py")" "$PORT" > "$T/py.out" 2>&1
  else USERPROFILE="$D" HOME="$D" timeout -k 5 500 "$CARGO_TARGET_DIR/debug/examples/karty.exe" "$(W "$T/kroki.json")" "$(W "$T/rs")" "$PORT" > "$T/rs.out" 2>&1; fi; echo "$v: kod $?"; tail -${OGON:-4} "$T/$v.out"
done
[ -z "$CO" ] && { QT_SCALE_FACTOR=1 "$PY" "$(W "$H/../../ui/tests/porownaj.py")" "$(W "$T/py")" "$(W "$T/rs")"; "$PY" "$(W "$H/roznice.py")" "$(W "$T/py/stan.txt")" "$(W "$T/rs/stan.txt")"; }
exit 0
