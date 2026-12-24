#!/usr/bin/env bash
# Gotowy program Luny (Rust) dla macOS (Apple Silicon): dist/Luna.app z Qt w środku.
#   QT_DIR=~/Qt/6.11.3/macos bash packaging/zbuduj_mac.sh
set -euo pipefail
cd "$(dirname "$0")/.."; : "${QT_DIR:?ustaw QT_DIR na folder Qt}"; APP=dist/Luna.app
[ -e "$APP" ] && { echo "$APP już istnieje – usuń go"; exit 1; }
export LUNA_WYDANIE=1 MACOSX_DEPLOYMENT_TARGET=13.0
cargo build --release --locked --manifest-path rust/Cargo.toml -p luna --bin luna
V=$(sed -nE 's/^pub const VERSION: &str = r#"([^"]+)"#;.*/\1/p' rust/base/src/txt.rs | tr -d '\r')
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" dist/ikona.iconset
cp "${CARGO_TARGET_DIR:-rust/target}/release/luna" "$APP/Contents/MacOS/Luna"
for s in 16 32 128 256 512; do
  sips -z $s $s luna-logo.png --out "dist/ikona.iconset/icon_${s}x${s}.png" >/dev/null; d=$((s * 2)); sips -z $d $d luna-logo.png --out "dist/ikona.iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns dist/ikona.iconset -o "$APP/Contents/Resources/luna.icns"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Luna</string><key>CFBundleDisplayName</key><string>Luna</string>
  <key>CFBundleExecutable</key><string>Luna</string><key>CFBundleIdentifier</key><string>pl.luna.browser</string>
  <key>CFBundlePackageType</key><string>APPL</string><key>CFBundleIconFile</key><string>luna</string>
  <key>CFBundleShortVersionString</key><string>$V</string><key>CFBundleVersion</key><string>$V</string>
  <key>NSHumanReadableCopyright</key><string>Kasper Stęclik – GNU GPL v3</string>
  <key>NSHighResolutionCapable</key><true/><key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSCameraUsageDescription</key><string>Strony mogą prosić o dostęp do kamery (np. wideorozmowy).</string>
  <key>NSMicrophoneUsageDescription</key><string>Strony mogą prosić o dostęp do mikrofonu (np. wideorozmowy).</string>
  <key>NSLocationUsageDescription</key><string>Luna dobiera do miejsca pogodę, region wyszukiwarki i Nocne światło, a stronom podaje lokalizację tylko za Twoją zgodą.</string>
  <key>NSLocationWhenInUseUsageDescription</key><string>Luna dobiera do miejsca pogodę, region wyszukiwarki i Nocne światło, a stronom podaje lokalizację tylko za Twoją zgodą.</string>
</dict></plist>
PLIST
"$QT_DIR/bin/macdeployqt" "$APP" -always-overwrite
cp LICENSE "$APP/Contents/Resources/LICENSE.txt"; python3 packaging/licencje_rust.py "$APP/Contents/Resources/LICENCJE-SKLADNIKOW.txt"
[ -d "$APP/Contents/Frameworks/QtWebEngineCore.framework" ] || { echo "W pakiecie brakuje silnika stron"; exit 1; }
codesign --force --deep --sign - "$APP"; codesign --verify --deep "$APP"
echo "Gotowe: $APP $V ($(du -sm "$APP" | cut -f1) MB)"
