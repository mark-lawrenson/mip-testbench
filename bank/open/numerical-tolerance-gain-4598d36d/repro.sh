#!/bin/sh
# The point proves only an upper bound. Check the reported value against the scheduling optimum.
set -eu
dir=bank/open/numerical-tolerance-gain-4598d36d
mkdir -p out
tmp=$(mktemp -d out/parallel-machines.XXXXXXXX)
trap 'rm -rf "$tmp"' EXIT
cat >"$tmp/work.toml" <<EOF
corpus = "$dir"
seeds = [0]
time_limit = 300
repeats = 0
[base]
solver = "highs"
[arm.candidate]
solver = "candidate"
EOF
status=0
cargo run --release -q -p mip-torture -- work "$tmp/work.toml" --jobs 1 --rows "$tmp/rows" || status=$?
jq -c '{worker,status,objective,kinds}' "$tmp/rows"
# As for replay, a reproduced miss exits 1. A limit or missing answer is inconclusive.
jq -se '.[0].status == "optimal" and (.[0].objective | type == "number")' "$tmp/rows" >/dev/null || exit 2
jq -se '.[0].objective >= 3175 - 0.03175 - 3.175e-10' "$tmp/rows"
exit "$status"
