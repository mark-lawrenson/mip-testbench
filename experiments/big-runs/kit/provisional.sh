#!/bin/bash
# provisional.sh [KEEP]: from any machine with a login to the five servers. An early look at the full Mittelmann-method run: reads the finished rows, and nothing else. It writes nothing on a server, claims nothing, moves nothing, opens no model and never touches the sealed run, so it is no look. Needs mitt_score.py and boxes beside it. Prints positions, never file names. KEEP: a folder for the copy of the rows, which do hold file names; without it the copy is deleted.
set -uo pipefail; K=$(cd "$(dirname "$0")" && pwd); P=T-01a2a1cf-e2cb/${MITT:-mitt}; if [ -n "${1:-}" ]; then O=$1; mkdir -p "$O"; else O=$(mktemp -d); trap 'rm -rf "$O"' EXIT; fi; D=(); miss=
echo "PROVISIONAL, NOT THE RESULT: the full Mittelmann-method run, $(date -u +%FT%TZ)"
for x in $(cat "$K/boxes"); do rm -rf "$O/$x"; mkdir -p "$O/$x"; timeout 60 ssh -n $x "cd $P${DIRS:+-$x} && if [ -d out ]; then tar -czf - --exclude='*.tmp' out; [ \$? -le 1 ]; else tar -czf - -T /dev/null; fi" | tar -xzf - -C "$O/$x" --strip-components=1 2>/dev/null && D+=("$O/$x") || { miss="$miss $x"; rm -rf "$O/$x"; }; done
[ -z "$miss" ] || echo "NOT READ, so their files are missing below:$miss"; [ ${#D[@]} -gt 0 ] || exit 1
for x in $(cat "$K/boxes"); do timeout 30 ssh -n $x "cd $P${DIRS:+-$x} && tar -czf - names.txt READY \$(ls optima.solu 2>/dev/null)" 2>/dev/null | tar -xzf - -C "$O" 2>/dev/null && [ -s "$O/names.txt" ] && break; done
[ $(cat "$O"/*/*.jsonl 2>/dev/null | wc -l) != 0 ] || { echo "no file has been timed yet"; exit 0; }
python3 -I "$K/mitt_score.py" "$O/names.txt" "${D[@]}" $([ ! -s "$O/optima.solu" ] || echo --optima "$O/optima.solu") --ready "$O/READY" $([ ! -s "$K/cleared.txt" ] || echo --cleared "$K/cleared.txt") --provisional 2>&1 | grep -vE '^(Traceback|  File |    |sealed reading)'; r=${PIPESTATUS[0]}
echo "Files that end early come first in every count above, so a partial ratio can move a lot. PROVISIONAL, NOT THE RESULT"; exit $r
