#!/usr/bin/env bash
# handed.sh   exit 0 only if the results of the probes are here: out/probe-old, out/probe-new and new16.txt, which name the same new files
cd "$(dirname "$0")" || exit 9
for f in new16.txt out/probe-old/rows.jsonl out/probe-old/plan.json out/probe-new/rows.jsonl out/probe-new/plan.json; do [ -s $f ] || { echo "the probes' results aren't here: no $f"; exit 9; }; done
python3 -I pick.py out/probe-new 2> /dev/null | cmp -s - new16.txt || { echo "new16.txt isn't what pick.py gives"; exit 9; }
