#!/bin/bash
# Exit 0: read. 1, or 255 from ssh: not yet, try again. Anything else: there will be no reading.
# read-split.sh OUT: from the orb, once all four boxes have ended their round: collects the parts, checks that every box ran the same head, and has t1 read them as one run.
set -uo pipefail; O=$1; P=T-01a2a1cf-e2cb/${SEALED:-sealed}; mkdir -p "$O"; bad=0; i=0
for x in ${BOXES:-t1 b3 b4 b5}; do i=$((i + 1)); f="round-$i.jsonl hashes-$i HEAD-RUN READY"; [ $i != 1 ] || f="guards.jsonl $f"
  timeout 60 ssh -n $x "cd $P${DIRS:+-$x} && { [ -e ENDED ] || { cat STOPPED 2>/dev/null | sed 's/^/STOPPED: /' >&2; }; [ -e ENDED ] && tar -czf - $f deletions.log 2>/dev/null; }" 2> "$O/$x.err" > "$O/$x.tgz"; cat "$O/$x.err" | grep STOPPED | sed "s/^/$x /"
  mkdir -p "$O/$x"; tar -xzf "$O/$x.tgz" -C "$O/$x" 2>/dev/null; [ -s "$O/$x/round-$i.jsonl" ] || { echo "$x: round $i not there"; bad=1; }; done
! cat "$O"/*.err | grep -q STOPPED || { echo "no reading: a server stopped"; exit 2; }
[ $bad = 0 ] || { echo "no reading yet"; exit 1; }
[ "$(cat "$O"/*/HEAD-RUN | sort -u | wc -l)" = 1 ] && [ "$(cat "$O"/*/READY | sort -u | wc -l)" = "$(wc -l < "$O/$(echo ${BOXES:-t1} | cut -d' ' -f1)/READY")" ] || { echo "the boxes ran different heads or workers"; exit 2; }
mkdir -p "$O/parts"; cp "$O"/*/round-*.jsonl "$O"/*/hashes-? "$O"/*/guards.jsonl "$O/parts/"; R=$(echo ${BOXES:-t1} | cut -d' ' -f1); D=$P${DIRS:+-$R}
tar -czf - -C "$O" parts | ssh $R "cd $D && rm -rf parts && tar -xzf - && [ -s hashes-draw ] && KIT=\$PWD bash split.sh read"
