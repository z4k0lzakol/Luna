#!/usr/bin/env bash
# Gotowy folder Luny (Rust) dla Linuksa x86_64: dist/Luna – program i całe Qt obok. Z niego powstają .tar.gz i AppImage.
#   QT_DIR=~/Qt/6.11.3/gcc_64 bash packaging/zbuduj_linux.sh
set -euo pipefail
cd "$(dirname "$0")/.."; : "${QT_DIR:?ustaw QT_DIR na folder Qt}"; CEL=dist/Luna
[ -e "$CEL" ] && { echo "Folder $CEL już istnieje – usuń go"; exit 1; }
export LUNA_WYDANIE=1 LD_LIBRARY_PATH="$QT_DIR/lib"
cargo build --release --locked --manifest-path rust/Cargo.toml -p luna --bin luna
mkdir -p "$CEL"/{lib,libexec,plugins,resources,translations}
cp "${CARGO_TARGET_DIR:-rust/target}/release/luna" "$CEL/Luna"
cp "$QT_DIR/libexec/QtWebEngineProcess" "$CEL/libexec/"; cp "$QT_DIR"/resources/{icudtl.dat,qtwebengine*,v8*.bin} "$CEL/resources/"
cp -r "$QT_DIR/translations/qtwebengine_locales" "$CEL/translations/"; cp "$QT_DIR"/translations/qt{base,}_{pl,en}.qm "$CEL/translations/" 2>/dev/null || true
for p in platforms platforminputcontexts platformthemes xcbglintegrations egldeviceintegrations wayland-shell-integration wayland-decoration-client \
         wayland-graphics-integration-client iconengines imageformats multimedia networkinformation tls printsupport position; do
  [ -d "$QT_DIR/plugins/$p" ] && cp -r "$QT_DIR/plugins/$p" "$CEL/plugins/"
done
# piaskownica Chromium na Linuksie potrzebuje tylko przestrzeni nazw; program i wtyczki szukają Qt względem siebie
printf '[Paths]\nPrefix = .\nLibraries = lib\nLibraryExecutables = libexec\nPlugins = plugins\nTranslations = translations\nData = .\n' > "$CEL/qt.conf"
cp "$CEL/qt.conf" "$CEL/libexec/qt.conf"; sed -i 's/^Prefix = \.$/Prefix = ../' "$CEL/libexec/qt.conf"
# biblioteki Qt (z ICU i FFmpeg), których naprawdę używa program, silnik stron i wtyczki – w kółko, aż nic nie przybędzie
while :; do
  n=0
  while read -r f; do b=$(basename "$f"); if [ ! -e "$CEL/lib/$b" ]; then cp -L "$f" "$CEL/lib/$b"; n=1; fi
  done < <(find "$CEL" -type f \( -perm -u+x -o -name '*.so*' \) -exec ldd {} + 2>/dev/null | grep -oE "$QT_DIR/lib/[^ ]+" | sort -u)
  [ $n = 0 ] && break
done
cp LICENSE "$CEL/LICENSE.txt"; python3 packaging/licencje_rust.py "$CEL/LICENCJE-SKLADNIKOW.txt"
strip --strip-unneeded "$CEL"/lib/*.so* "$CEL/libexec/QtWebEngineProcess" 2>/dev/null || true
unset LD_LIBRARY_PATH; BRAK=$(find "$CEL" -type f \( -name Luna -o -name QtWebEngineProcess -o -name 'libQt6*' -o -name 'libqxcb.so' \) -exec ldd {} + | grep "not found" | sort -u || true)
[ -z "$BRAK" ] || { echo "Brakuje bibliotek:"; echo "$BRAK"; exit 1; }
echo "Gotowe: $CEL ($(du -sm "$CEL" | cut -f1) MB)"
