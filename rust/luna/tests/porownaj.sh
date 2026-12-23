#!/bin/bash
# Całe okno: te same kroki w luna.py i w Rust, równolegle.   bash porownaj.sh KATALOG SCENARIUSZ [skala] [ziarno]
# OBA=py: drugi przebieg też w Pythonie (czy różnica nie bierze się z samego momentu zrzutu).
# USERNAME: kanał „luna-UŻYTKOWNIK-profil” nie zależy od katalogu danych, więc test musi mieć własny (inaczej linki idą do otwartej Luny).
# Ten sam KATALOG dla „sesja1”, potem „sesja2” = ponowne uruchomienie. Czcionki: KATALOG/../fonty. Sieć: tylko 127.0.0.1 (reszta idzie w martwy adres).
H="$(cd "$(dirname "$0")" && pwd)"; PY="${PYTHON:-/c/Users/User/AppData/Local/Python/bin/python.exe}"; W() { cygpath -m "$1"; }; T="$1"; N="$2"; S="${3:-1}"; Z="${4:-1}"; PORT="${LUNA_PORT:-$((39000 + RANDOM % 900))}"; mkdir -p "$T"
"$PY" "$(W "$H/kroki.py")" "$(W "$T")" "$N" "$Z" || exit 1
export QT_QPA_PLATFORM="offscreen:configfile=$(realpath --relative-to="$PWD" "$H/ekran.json")" QT_QPA_FONTDIR=C:/Windows/Fonts LUNA_NO_SOUND=1 LUNA_NO_WELCOME=1 QT_SCALE_FACTOR="$S" PYTHONIOENCODING=utf-8 LUNA_TEST_FLAGS='--disable-gpu --log-level=3 --mute-audio --host-resolver-rules="MAP * ~NOTFOUND, EXCLUDE 127.0.0.1"'
export QTWEBENGINE_CHROMIUM_FLAGS="$LUNA_TEST_FLAGS"
"$PY" "$(W "$H/serwer.py")" "$PORT" & P=$!; trap 'kill $P 2>/dev/null' EXIT; sleep 1
for v in ${CO:-py rs}; do
  D="$(W "$T/dom_$v")"; [ -d "$T/../fonty" ] && [ ! -d "$T/dom_$v/.luna_fonty" ] && cp -r "$T/../fonty" "$T/dom_$v/.luna_fonty"; mkdir -p "$D/AppData/Local" "$D/AppData/Roaming"; rm -rf "${T:?}/${v:?}"
  if [ $v = py ] || [ "$OBA" = py ]; then C=("$PY" "$(W "$H/okno.py")"); else C=("$CARGO_TARGET_DIR/debug/examples/okno.exe"); fi
  ( USERNAME="test_${v}_$PORT" USERPROFILE="$D" HOME="$D" LOCALAPPDATA="$D/AppData/Local" APPDATA="$D/AppData/Roaming" timeout -k 5 "${LIMIT:-280}" "${C[@]}" "$(W "$T/kroki.json")" "$(W "$T/$v")" "$PORT" > "$T/$v.out" 2>&1; echo "$v: kod $?" >> "$T/$v.out" ) & eval "J_$v=$!"
done
wait $J_py $J_rs; echo "== $N skala $S ziarno $Z"; for v in py rs; do grep -v "js:" "$T/$v.out" | tail -${OGON:-3}; done
SKALA="$S" QT_SCALE_FACTOR=1 "$PY" "$(W "$H/roznice.py")" "$(W "$T")"
