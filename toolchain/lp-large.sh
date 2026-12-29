#!/usr/bin/env bash
# Install only the development half. See experiments/benchmarks.md.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
mt=$here/../target/release/mip-torture
manifest=$here/lp-large.sha256
dir=${MT_CORPUS:-$HOME/.local/share/mip-torture/corpus}/lp-large
mkdir -p "$dir"
tmp=$(mktemp -d "$dir/.install.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT

# Check the entire list, including the original MIP stems, before fetching anything.
awk '{print $2}' "$manifest" >"$tmp/names"
"$mt" permitted <"$tmp/names" >"$tmp/permitted"
if [[ ! -s $tmp/names ]] || ! cmp -s "$tmp/names" "$tmp/permitted"; then
    echo 'lp-large: empty or refused manifest' >&2
    exit 2
fi
declare -A expected
while read -r source name compressed installed; do
    case $source in
        mip) url=https://miplib.zib.de/WebData/instances ;;
        energy) url=https://storage.googleapis.com/solver-benchmarks/instances ;;
        *) echo "Unexpected source: $source" >&2; exit 2 ;;
    esac
    file=$dir/$name.mps
    expected[$file]=1
    if [[ -f $file ]]; then
        echo "$installed  $file" | sha256sum --check --quiet
        continue
    fi
    curl -fsSL --retry 3 -o "$tmp/input.gz" "$url/$name.mps.gz"
    echo "$compressed  $tmp/input.gz" | sha256sum --check --quiet
    gzip -dc "$tmp/input.gz" >"$tmp/input.mps"
    # The strict writer has made every bound explicit, including implicit binary
    # bounds. Only now can removing the integer markers give the LP relaxation.
    "$mt" import "$tmp/input.mps" >"$tmp/model.mps"
    if [[ $source == mip ]]; then
        sed -i "/^ MARKER 'MARKER' /d" "$tmp/model.mps"
    fi
    echo "$installed  $tmp/model.mps" | sha256sum --check --quiet
    mv "$tmp/model.mps" "$file"
done <"$manifest"
shopt -s dotglob
for file in "$dir"/*.mps; do
    [[ ${expected[$file]:-} ]] || { echo 'lp-large: unexpected model in corpus' >&2; exit 1; }
done
echo "lp-large: ${#expected[@]} models in $dir" >&2
