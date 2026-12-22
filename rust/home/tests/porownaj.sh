#!/bin/bash
# Ekran główny, podpowiedzi, paleta…: te same kroki w luna.py i w Rust, porównanie stanów i obrazów.   bash porownaj.sh KATALOG_ROBOCZY [skala]
# Każde uruchomienie pisze do nowego podkatalogu (nic nie jest usuwane). Czcionki Luny: KATALOG_ROBOCZY/fonty.
set -e; S="${2:-1}"; H="$(cd "$(dirname "$0")" && pwd)"; PY="${PYTHON:-/c/Users/User/AppData/Local/Python/bin/python.exe}"; PORT="${LUNA_PORT:-38917}"
mkdir -p "$1"; T="$(mktemp -d "$1/proba_XXXXXX")"; echo "wyniki: $T"; W() { cygpath -m "$1" 2>/dev/null || echo "$1"; }
for v in py rs; do mkdir -p "$T/dom_$v" "$T/$v"; [ -d "$1/fonty" ] && cp -r "$1/fonty" "$T/dom_$v/.luna_fonty"; done
export QT_QPA_PLATFORM="${QPA:-offscreen}" LUNA_NO_SOUND=1 QT_SCALE_FACTOR="$S" PYTHONIOENCODING=utf-8 QTWEBENGINE_CHROMIUM_FLAGS="--disable-gpu --log-level=3" LUNA_PORT="$PORT"
"$PY" "$(W "$H/dane.py")" "$(W "$T/dane.json")"
for v in py rs; do
  "$PY" "$(W "$H/serwer.py")" "$PORT" "$(W "$T/serwer_$v.txt")" & P=$!; trap 'kill $P 2>/dev/null' EXIT; sleep 1; D="$(W "$T/dom_$v")"
  if [ $v = py ]; then USERPROFILE="$D" HOME="$D" "$PY" "$(W "$H/home.py")" "$(W "$T/dane.json")" "$(W "$T/py")"
  else USERPROFILE="$D" HOME="$D" "$CARGO_TARGET_DIR/debug/examples/home.exe" "$(W "$T/dane.json")" "$(W "$T/rs")"; fi
  kill $P 2>/dev/null; wait $P 2>/dev/null || true
done
QT_SCALE_FACTOR=1 "$PY" "$(W "$H/../../ui/tests/porownaj.py")" "$(W "$T/py")" "$(W "$T/rs")"
"$PY" "$(W "$H/kroki.py")" "$(W "$T/py")" "$(W "$T/rs")"
diff "$T/serwer_py.txt" "$T/serwer_rs.txt" && echo "SERWER: zapytania takie same ($(wc -l < "$T/serwer_py.txt"))"
