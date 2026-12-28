#!/usr/bin/env bash
# Shuffled copies of the models of a corpus: SCIP 10.1.0 permutes the rows and columns from a seed, and `import`
# restates the result as strict MPS.
#
#   toolchain/mitt-copies.sh CORPUS SEED                    writes CORPUS/shuffled-SEED/NAME.mps
#   toolchain/mitt-copies.sh --scip-presolve CORPUS SEED    writes CORPUS/scip-presolved-SEED/NAME.mps
#
# With --scip-presolve, SCIP's quick presolve follows the same permutation. Mittelmann treats the files of his
# MIPLIB benchmark like this, so a ratio on these copies estimates what his tables will show. Never time a change
# on them or count its work there: SCIP has then done a part of our own presolve, and its gains don't show.
#
# It prints the directory. A copy keeps the name of its model, so every check of names still works on it. Its
# SHA256SUMS has the hash of each copy, for `sha256sum -c` and `preflight.sh --sums`. The comment lines have the
# hash of each source and the models without a copy: those that the presolve solves and those that `import`
# refuses. The same corpus, seed and option give the same texts every time. A finished directory is checked and
# left as it is.
#
# Exit 2 on a banned, holdout or long-wide model, on a directory that no longer matches, and on any other fault.
set -euo pipefail
fail() {
    echo "mitt-copies: $*" >&2
    exit 2
}
kind=shuffled
if [ "${1:-}" = --scip-presolve ]; then
    kind=scip-presolved
    shift
fi
[ $# = 2 ] && [ -d "$1" ] && [[ $2 =~ ^[1-9][0-9]{0,8}$ ]] ||
    fail "usage: toolchain/mitt-copies.sh [--scip-presolve] CORPUS SEED, with a seed from 1 to 999999999"
here=$(cd "$(dirname "$0")/.." && pwd)
corpus=$(cd "$1" && pwd) seed=$2
out=$corpus/$kind-$seed
harness=$here/target/release/mip-torture
scip=${MT_TOOLCHAIN:-$HOME/.cache/mip-torture}/scip/bin/scip
"$here/toolchain/preflight.sh" --models "$corpus" >&2 || exit 2
version=$("$scip" --version 2>/dev/null) || true
[[ $version == "SCIP version 10.1.0 "* ]] || fail "$scip isn't SCIP 10.1.0: run toolchain/build.sh scip"

tmp=$(mktemp -d "$corpus/.copies.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT
(cd "$corpus" && sha256sum -- *.mps) | sed 's/^/# source /' >"$tmp/sources"
if [ -e "$out" ]; then
    grep '^# source ' "$out/SHA256SUMS" | cmp -s - "$tmp/sources" || fail "$out was made from other models: remove it first"
    (cd "$out" && sha256sum --check --strict --quiet SHA256SUMS >&2) || fail "$out has changed: remove it first"
    echo "$out"
    exit
fi

# SCIP permutes only the rows unless it is told otherwise, and only its transformed problem is written in the new
# order of the columns. So a shuffled copy goes through a presolve of no rounds. The heuristics are off because
# the presolve may cut off every point that isn't better than one they find, the optimum too.
if [ "$kind" = shuffled ]; then
    presolve="set presolving maxrounds 0"
else
    presolve="set presolving emphasis fast"
fi
# SCIP turns rows such as x + y + z - 2w = 1 into a kind of constraint that it can't write as MPS, and leaves them
# out with a warning. So that is off too, and any warning is a fault.
copy() {
    local name=$1 dir=$tmp/work/$1
    mkdir "$dir"
    ln -s "$corpus/$name.mps" "$dir/in.mps"
    (cd "$dir" && "$scip" -c "set randomization advanced permuteconss TRUE" -c "set randomization advanced permutevars TRUE" \
        -c "set randomization permutationseed $seed" -c "set heuristics emphasis off" -c "$presolve" \
        -c "set constraints linear upgrade xor FALSE" -c "read in.mps" -c presolve -c "write transproblem out.mps" -c quit </dev/null >log 2>&1) || return 1
    grep -q "^permute original problem using random seed $seed$" "$dir/log" || return 1
    if grep -q '^SCIP Status *: problem is solved' "$dir/log"; then
        echo "# no copy of $name: the presolve solves it" >"$dir/none"
    elif ! grep -q '^written transformed problem' "$dir/log" || grep -q '^WARNING' "$dir/log"; then
        return 1
    elif "$harness" import "$dir/out.mps" >"$dir/copy" 2>"$dir/refused"; then
        mv "$dir/copy" "$tmp/out/$name.mps"
    else
        echo "# no copy of $name: $(tail -1 "$dir/refused" | sed 's/^.*out\.mps: //')" >"$dir/none"
    fi
    rm -f "$dir/out.mps" "$dir/copy"
    touch "$dir/done"
}
export -f copy
export corpus seed tmp scip harness presolve
mkdir "$tmp/out" "$tmp/work"
sed 's/^# source [0-9a-f]*  //; s/\.mps$//' "$tmp/sources" >"$tmp/names"
tr '\n' '\0' <"$tmp/names" | xargs -0 -P "${JOBS:-$(nproc)}" -I '{}' bash -c 'copy "$1" || true' _ '{}'
while read -r name; do
    [ -e "$tmp/work/$name/done" ] || {
        tail -5 "$tmp/work/$name/log" >&2
        fail "SCIP made no copy of $name"
    }
done <"$tmp/names"
[ -n "$(ls "$tmp/out")" ] || fail "no model of $corpus has a copy"
{
    echo "# toolchain/mitt-copies.sh: $kind, seed $seed, SCIP 10.1.0"
    cat "$tmp/sources"
    find "$tmp/work" -name none -exec cat {} + | sort
    (cd "$tmp/out" && sha256sum -- *.mps)
} >"$tmp/SHA256SUMS"
mv "$tmp/SHA256SUMS" "$tmp/out/"
grep '^# no copy' "$tmp/out/SHA256SUMS" >&2 || true
mv "$tmp/out" "$out"
echo "$out"
