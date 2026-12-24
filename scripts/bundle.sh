#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
app=dist/vault.app
icons=target/vault.iconset
mkdir -p "$icons" "$app/Contents/MacOS" "$app/Contents/Resources"
for n in 16 32 128 256 512; do
    sips -Z "$n" assets/logo.png --out "$icons/icon_${n}x${n}.png" >/dev/null
    sips -Z "$((2*n))" assets/logo.png --out "$icons/icon_${n}x${n}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$app/Contents/Resources/vault.icns"
cp assets/Info.plist "$app/Contents/"
cp target/release/vault "$app/Contents/MacOS/"
codesign --force --options runtime --sign "${SIGN_IDENTITY:--}" "$app"
codesign --verify --strict "$app"
