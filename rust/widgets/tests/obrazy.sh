#!/bin/bash
# Rysuje i klika to samo oryginałem i wersją w Rust w tymczasowym katalogu domowym i porównuje.   bash obrazy.sh KATALOG_ROBOCZY [skala] [co: py|rs|oba]   (TYLKO=weather,todo – wybrane widgety)
set -eu; T="${1:?katalog roboczy}"; S="${2:-1}"; CO="${3:-oba}"; H="$(cd "$(dirname "$0")" && pwd)"; PY="${PYTHON:-/c/Users/User/AppData/Local/Python/bin/python.exe}"; W() { cygpath -m "$1" 2>/dev/null || echo "$1"; }
case "$(W "$T")" in */Temp/*) ;; *) echo "tylko katalog tymczasowy"; exit 1;; esac
export QT_QPA_PLATFORM=offscreen LUNA_NO_SOUND=1 QT_SCALE_FACTOR="$S" PYTHONIOENCODING=utf-8 QT_QPA_FONTDIR="${QT_QPA_FONTDIR:-C:/Windows/Fonts}"
for v in py rs; do [ "$CO" = oba ] || [ "$CO" = "$v" ] || continue; rm -rf "${T:?}/dom_${v:?}" "${T:?}/${v:?}${S:?}"; mkdir -p "$T/dom_$v" "$T/$v$S"; D="$(W "$T/dom_$v")"
if [ $v = py ]; then USERPROFILE="$D" HOME="$D" "$PY" "$(W "$H/obrazy.py")" "$(W "$T/py$S")"; else USERPROFILE="$D" HOME="$D" "$CARGO_TARGET_DIR/debug/examples/obrazy.exe" "$(W "$T/rs$S")"; fi; done
QT_SCALE_FACTOR=1 "$PY" "$(W "$H/../../ui/tests/porownaj.py")" "$(W "$T/py$S")" "$(W "$T/rs$S")"
