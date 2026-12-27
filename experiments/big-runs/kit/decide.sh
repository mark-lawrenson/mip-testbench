#!/bin/bash
# decide.sh OUT: from the orb, again and again from Monday 05:00Z until it says "decided". Reads the sealed run (read-split.sh; on t1 alone if there was no split) and tells every server of the full run (boxes): "start HEAD" or "wait". The shards wait for that, at most 3 hours. No reading for good also means wait. The first decision stands. Before a "start" is written, rebalance.sh deals the files out over all servers: b6 has none in names.txt.
set -uo pipefail; K=$(cd "$(dirname "$0")" && pwd); O=$1; P=T-01a2a1cf-e2cb; mkdir -p "$O"; S="$P/${SEALED:-sealed}${DIRS:+-t1}"; M="$P/${MITT:-mitt}"
t=$(timeout 30 ssh -n t1 "cd $S && { cat TRIGGER 2>/dev/null; true; }") || { echo "t1 can't be read"; exit 1; }
if [ -z "$t" ]; then bash "$K/read-split.sh" "$O"; r=$?; case $r in 1|124|255) echo "not yet, $r"; exit 1 ;; esac; t=$(timeout 30 ssh -n t1 "cd $S && { cat TRIGGER 2>/dev/null; true; }") || { echo "t1 can't be read"; exit 1; }; [ -n "$t" ] || t="wait: no reading, read-split.sh ended with $r"; [ $r != 0 ] || [ "${t:0:5}" != "wait:" ] || { echo "read, but no TRIGGER: look at it"; exit 1; }; fi
echo "$t"; h=$(timeout 30 ssh -n t1 "cat $S/HEAD-RUN 2>/dev/null"); case $(head -1 <<< "$t") in start) [ ${#h} = 40 ] || { echo "no head"; exit 1; }; d="start $h" ;; *) d=wait ;; esac; bad=0
[ "$d" = wait ] || [ -n "${TEST:-}" ] || timeout 900 bash "$K/rebalance.sh" > "$O/moves.out" 2>&1 || echo "MOVES NOT FINISHED, the next rebalance.sh goes on: $(tail -1 "$O/moves.out")"
for x in $(cat "$K/boxes"); do g=$(timeout 30 ssh -n $x "cd $M${DIRS:+-$x} && { [ -s DECISION ] || { echo '$d' > DECISION.part && mv DECISION.part DECISION; }; cat DECISION; }"); echo "$x: $g"; [ "$g" = "$d" ] || bad=1
  # a shard that isn't there to hear it, such as after a sealed run on t1 alone
  [ "${d%% *}" = wait ] || [ -n "${TEST:-}" ] || timeout 30 ssh -n $x "cd $M && { [ ! -e run.lock ] || flock -n run.lock true; } && ! ls ~/bulk/queue ~/bulk/running | grep -q 000-460-300 && cp job.sh job.part && chmod +x job.part && mv -T job.part ~/bulk/queue/000-460-300-mitt-$x.sh && echo $x: queued"; done
[ $bad = 0 ] && echo "decided: $d" | tee -a "$K/decisions.log"
