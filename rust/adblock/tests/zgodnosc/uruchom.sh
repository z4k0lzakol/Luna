#!/bin/bash
# Uruchamia oryginalne testy tests/adblock na wersji w Rust (przez examples/rpc.rs). Użycie: uruchom.sh <katalog tymczasowy> [zestaw…]
set -u; H="$(cd "$(dirname "$0")" && pwd)"; R="$H/../../../.."; D="$1"; shift; PY="${PY:-/c/Users/User/AppData/Local/Python/bin/python.exe}"
rm -rf "$D"; mkdir -p "$D/tests/adblock" "$D/home"; cp -r "$H/adblock" "$D/adblock"; cp -r "$R/adblock/js" "$R/adblock/res" "$R/adblock/luna-filters.txt" "$D/adblock/"; cp "$R"/tests/adblock/*.py "$D/tests/adblock/"
export LUNA_RPC="${LUNA_RPC:-$(cygpath -m "$R/rust/target/luna-adblock/release/examples/rpc.exe")}" USERPROFILE="$(cygpath -w "$D/home")" HOME="$D/home" QT_QPA_PLATFORM=offscreen
[ $# = 0 ] && set -- compiler netfilter scriptlets scriptlets1 cosmetic resources runtime_qt scriptlets1_qt scriptlets2_qt scriptlets3_qt
for t in "$@"; do a=""; [ $t = netfilter ] && a=--no-bench; timeout 400 "$PY" -B "$D/tests/adblock/test_$t.py" $a > "$D/$t.log" 2>&1; echo "$t: kod $? | $(grep -v '^$' "$D/$t.log" | tail -1 | cut -c1-150)"; done
