set -eu
parent=$1
app=$2
stage=$3
candidate="$stage/unpacked/vault.app"
[[ $parent =~ ^[0-9]+$ && $app == /*/vault.app && $stage == "${app%/*}"/.vault-update-* ]]
[[ ${stage##*/} =~ ^\.vault-update-[a-zA-Z0-9]+$ && ! -L $stage && -d $candidate ]]
for ((i=0; i<300; i++)); do
    if ! kill -0 "$parent" 2>/dev/null; then break; fi
    sleep 0.1
done
if kill -0 "$parent" 2>/dev/null; then exit 1; fi
if ! "$stage/swap" "$app" "$candidate"; then
    /usr/bin/open -n "$app"
    exit 1
fi
if ! /usr/bin/open -n "$app"; then
    "$stage/swap" "$app" "$candidate"
    /usr/bin/open -n "$app"
    exit 1
fi
/bin/rm -rf "$stage"
