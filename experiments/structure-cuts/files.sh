#!/usr/bin/env bash
# usage: [REUSE=ROWS] files.sh FILES.tsv MODELS OUT JOBS   Part 3 of the lines for CUT-37 and CUT-39 as one set: every permitted file with
# either structure (files.tsv), head against set, 8 deterministic threads, 300 s. MODELS holds the files as .mps.
# MT_CANDIDATE is the set and MT_BASELINE the head without it. First comes a pilot, five solves of a file by the head alone, which
# says how many seeds the file gets, and `next` of read.py says what is still to run. Rows that are there aren't solved again.
# The list may be split over machines, but all solves of a file run on one. REUSE is the rows of another set that was held against
# the same head: what the head did there on files of this list is taken over, as for CUT-60 (../product-rows/files.tsv).
set -euo pipefail
list=$(realpath "$1") models=$(realpath "$2") out=$3 jobs=$4 here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$out"
out=$(realpath "$out")
cd "$here/../.."
tail -n +2 "$list" | awk -F'\t' '{print $2 "  " $1 ".mps"}' | (cd "$models" && sha256sum -c --quiet --strict -)
python3 -I "$here/read.py" workers >"$out/workers.new"
[ ! -e "$out/workers.json" ] || cmp "$out/workers.json" "$out/workers.new" || { echo "$out has the rows of other workers"; exit 9; }
mv "$out/workers.new" "$out/workers.json"
[ -s "$out/rows.jsonl" ] || [ -z "${REUSE:-}" ] || python3 -I "$here/read.py" head "$list" "$REUSE" >"$out/rows.jsonl"
touch "$out/rows.jsonl"
before=
while true; do
    left=$(python3 -I "$here/read.py" next "$list" "$out/rows.jsonl")
    [ -n "$left" ] || break
    [ "$left" != "$before" ] || { echo "no solve was added, still to run: $left"; exit 9; }
    before=$left
    while read -r arm first last; do
        {
            printf 'corpus = "%s"\nfiles = [%s]\nseeds = [%s]\n' "$models" \
                "$(awk -v what="$arm $first $last" '$2 " " $3 " " $4 == what {printf "\"%s\", ", $1}' <<<"$left")" "$(seq -s ', ' "$first" "$last")"
            printf 'repeats = 0\ntime_limit = 300\nmemory_mb = 28000\noptions = {threads = "8"}\nbase = {solver = "baseline"}\n[arm.%s]\n' "$arm"
            [ "$arm" != pilot ] || echo 'solver = "baseline"'
        } >"$out/$arm-$first-$last.toml"
        target/release/mip-torture work "$out/$arm-$first-$last.toml" --rows "$out/rows.jsonl" --jobs "$jobs" >"$out/$arm-$first-$last.out" || echo "$arm $first to $last: exit $?"
    done < <(awk '{print $2, $3, $4}' <<<"$left" | sort -u)
done
python3 -I "$here/read.py" files "$list" "$out/rows.jsonl"
