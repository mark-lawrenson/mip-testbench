#!/bin/bash
# Exit 0: read. 1, or 255 from ssh: not yet, try again. Anything else: there will be no reading.
# read-split.sh OUT: from the orb, once all boxes have ended their round, and b6 the guards if it timed them: collects the parts, checks that every box ran the same head, and has t1 read them as one run.
set -uo pipefail; O=$1; P=T-01a2a1cf-e2cb/${SEALED:-sealed}; mkdir -p "$O"; bad=0; i=0; rm -rf "$O"/{t1,b3,b4,b5,b6,parts} "$O"/*.err  # nothing of an earlier try is read
L=(${BOXES:-t1 b3 b4 b5}); R=${L[0]}; g=$(timeout 30 ssh -n $R "cat $P${DIRS:+-$R}/GUARDS-BY 2>/dev/null; true") || { echo "$R can't be read"; exit 1; }; g=${g:-$R}; [ $g = $R ] || L+=($g)
for x in "${L[@]}"; do i=$((i + 1)); f="round-$i.jsonl hashes-$i HEAD-RUN READY" need=round-$i.jsonl; if [ $x = $g ]; then if [ $x = $R ]; then f="guards.jsonl $f"; else f="guards.jsonl HEAD-RUN READY" need=guards.jsonl; fi; fi
  timeout 60 ssh -n $x "cd $P${DIRS:+-$x} && { [ -e ENDED ] || { cat STOPPED 2>/dev/null | sed 's/^/STOPPED: /' >&2; }; [ -e ENDED ] && tar -czf - $f deletions.log 2>/dev/null; }" 2> "$O/$x.err" > "$O/$x.tgz"; cat "$O/$x.err" | grep STOPPED | sed "s/^/$x /"
  mkdir -p "$O/$x"; tar -xzf "$O/$x.tgz" -C "$O/$x" 2>/dev/null; [ -s "$O/$x/$need" ] || { echo "$x: ${need%.jsonl} not there"; bad=1; }; done
! cat "$O"/*.err | grep -q STOPPED || { echo "no reading: a server stopped"; exit 2; }
[ $bad = 0 ] || { echo "no reading yet"; exit 1; }
[ "$(cat "$O"/*/HEAD-RUN | sort -u | wc -l)" = 1 ] && [ "$(cat "$O"/*/READY | sort -u | wc -l)" = "$(wc -l < "$O/$R/READY")" ] || { echo "the boxes ran different heads or workers"; exit 2; }
mkdir -p "$O/parts"; cp "$O"/*/round-*.jsonl "$O"/*/hashes-? "$O"/*/guards.jsonl "$O/parts/"; D=$P${DIRS:+-$R}
tar -czf - -C "$O" parts | ssh $R "cd $D && rm -rf parts && tar -xzf - && [ -s hashes-draw ] && KIT=\$PWD bash split.sh read"
