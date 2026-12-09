#!/bin/sh
set -e
cd "$(dirname "$0")"

cargo build --release

APP=target/Vigil.app
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp Info.plist "$APP/Contents/"
cp target/release/vigil "$APP/Contents/MacOS/Vigil"

ICONSET=target/AppIcon.iconset
rm -rf "$ICONSET" && mkdir -p "$ICONSET"
for s in 16 32 128 256 512; do
  sips -s format png -z $s $s assets/AppIcon.png --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  sips -s format png -z $((s*2)) $((s*2)) assets/AppIcon.png --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"

codesign --force --sign - "$APP"

pkill -x Vigil || true
rm -rf /Applications/Vigil.app
cp -R "$APP" /Applications/
open /Applications/Vigil.app
echo "Vigil installed in /Applications"
