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
version=$(awk -F '"' '/^version = /{print $2; exit}' Cargo.toml)
plutil -replace CFBundleShortVersionString -string "$version" "$app/Contents/Info.plist"
plutil -replace CFBundleVersion -string "$version" "$app/Contents/Info.plist"
xcrun clang -Wall -Wextra -Werror -Os scripts/swap.c -o "$app/Contents/MacOS/vault-update"
codesign --force --sign "${SIGN_IDENTITY:--}" "$app/Contents/MacOS/vault-update"
cp target/release/vault "$app/Contents/MacOS/"
codesign --force --options runtime --sign "${SIGN_IDENTITY:--}" "$app"
codesign --verify --strict "$app"
