#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/../dist"
key=${VAULT_UPDATE_KEY:-"$HOME/.local/share/vault-release/signing"}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
rm -f vault.zip vault.zip.sig
ditto -c -k --keepParent vault.app vault.zip
ssh-keygen -Y sign -f "$key" -n vault-update vault.zip
ssh-keygen -Y verify -f ../assets/update-signers -I vault -n vault-update -s vault.zip.sig <vault.zip
mkdir "$work/image"
ditto vault.app "$work/image/vault.app"
ln -s /Applications "$work/image/Applications"
hdiutil create -ov -volname vault -fs HFS+ -format UDZO -srcfolder "$work/image" vault.dmg
hdiutil verify vault.dmg
for file in vault.zip vault.dmg; do
    shasum -a 256 "$file" > "$file.sha256"
    shasum -a 256 -c "$file.sha256"
done
