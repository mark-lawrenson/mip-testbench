#!/usr/bin/env bash
# usage: [DRAW=0x...] families.sh OUT JOBS [FAMILY...]   Part 1 of the lines for CUT-37 and CUT-39 as one set: five draws of each
# structure's family, products and one-machine, each with a solver seed of its own, at 8 deterministic threads. MT_CANDIDATE is the
# set and MT_BASELINE the head without it. The draws are the first eight digits of the commit, 61b2508d, plus 1 to 5. CUT-60 has the
# families products and placements, and the digits c86e5c8a. Rows that are there aren't solved again.
# The solves aren't held: that would put all eight threads of one on a single processor.
set -euo pipefail
out=$(realpath -m "$1") jobs=$2 here=$(cd "$(dirname "$0")" && pwd)
shift 2
[ $# -gt 0 ] || set -- products one-machine
mkdir -p "$out"
cd "$here/../.."
python3 -I "$here/read.py" workers >"$out/workers.new"
[ ! -e "$out/workers.json" ] || cmp "$out/workers.json" "$out/workers.new" || { echo "$out has the rows of other workers"; exit 9; }
mv "$out/workers.new" "$out/workers.json"
for name in "$@"; do
    case $name in
        products) size=8 cases=24 ;;
        one-machine) size=4 cases=96 ;;
        placements) size=14 cases=40 ;;
        *) echo "no family $name" && exit 9 ;;
    esac
    for k in 1 2 3 4 5; do
        cat >"$out/$name-$k.toml" <<EOT
families = ["$name"]
size = $size
cases = $cases
draw = $((${DRAW:-0x61b2508d} + k))
seeds = [$((2900 + k))]
time_limit = 120
options = {threads = "8"}
base = {solver = "baseline"}
[arm.set]
EOT
        target/release/mip-torture work "$out/$name-$k.toml" --rows "$out/$name.jsonl" --jobs "$jobs" >"$out/$name-$k.out" || echo "$name $k: exit $?"
    done
    echo "== $name"
    python3 -I "$here/read.py" families "$out/$name.jsonl" || true
done
