#!/bin/bash
# rebalance.sh: from the orb. Moves Mittelmann files that haven't started from the box with the most left to the one with the fewest, until they differ by one at most. A box that is drained (mitt.sh, DRAIN) gets none and gives up all it has. A file is claimed on its old box before the new one hears of it, so it runs once. Logs every move by position, no name.
set -uo pipefail; K=$(cd "$(dirname "$0")" && pwd); P=T-01a2a1cf-e2cb/${MITT:-mitt}; L=$K/moves.log; B=(${BOXES:-$(cat "$K/boxes")}); declare -A left dr; q() { timeout 30 ssh -n $1 "cd $P${DIRS:+-$1} && bash mitt.sh $2"; }
move() { local i=$1 a=$2 b=$3 k n; read -r k n < <(q $a "give $i $b"); [ -n "${n:-}" ] || return 1; q $b "take $i $n $a $k" || { echo "position $i: given by $a, NOT YET TAKEN by $b; the next call repairs it"; exit 1; }; echo "$(date -u +%FT%TZ) position $i: $a to $b" | tee -a "$L"; }
few() { local a n; lo=; for a in "${B[@]}"; do [ ${dr[$a]} = no ] || continue; n=$(wc -w <<< "${left[$a]}"); [ -z "$lo" ] || [ $n -lt $ln ] && { lo=$a ln=$n; }; done; [ -n "$lo" ]; }
# a move that was cut off between the two boxes: given, and not yet taken. `take` does nothing the second time, by the number of the move. A box that is no longer in the list has given up all it had
for a in "${B[@]}"; do g=$(q $a given) || { echo "$a: NOT READ, nothing moved"; exit 1; }; while read -r i b k n; do [ -z "$i" ] || [[ " ${B[*]} " != *" $b "* ]] || q $b "take $i $n $a $k" || { echo "position $i: given by $a, NOT YET TAKEN by $b"; exit 1; }; done <<< "$g"; done
for a in "${B[@]}"; do dr[$a]=$(q $a drained) && [[ ${dr[$a]} =~ ^(no|soon|yes)$ ]] && left[$a]=$(q $a "left $a") || { echo "$a: NOT READ, nothing moved"; exit 1; }; [ ${dr[$a]} = no ] || echo "$a: drained, $([ ${dr[$a]} = yes ] && echo its shard has ended || echo its last file still runs)"; done
for a in "${B[@]}"; do [ ${dr[$a]} != no ] || continue; for i in ${left[$a]}; do few || { echo "no server takes files"; exit 1; }; move $i $a $lo || continue; left[$lo]=$(printf '%s\n%s' "$i" "${left[$lo]}" | sed '/^$/d'); done; left[$a]=; done
while few; do hi=; for a in "${B[@]}"; do [ ${dr[$a]} = no ] || continue; n=$(wc -w <<< "${left[$a]}"); [ -z "$hi" ] || [ $n -gt $hn ] && { hi=$a hn=$n; }; done
  [ $((hn - ln)) -ge 2 ] || break; i=$(tail -1 <<< "${left[$hi]}"); left[$hi]=$(sed '$d' <<< "${left[$hi]}");
  move $i $hi $lo || continue; left[$lo]=$(printf '%s\n%s' "$i" "${left[$lo]}" | sed '/^$/d'); done
# a shard with files left whose script has ended, and that isn't in the queue, is started again
for a in "${B[@]}"; do n=$(q $a "left $a" | wc -w); echo "$a: $n not started"; [ $n != 0 ] && [ ${dr[$a]} = no ] || continue
  if [ -n "${TEST:-}" ]; then timeout 30 ssh -n $a "cd $P${DIRS:+-$a} && [ -e HEAD-RUN ] && flock -n run.lock true && { setsid nohup bash $AGAIN $a > /dev/null 2>&1 < /dev/null & echo $a: started again; }"
  else timeout 30 ssh -n $a "cd $P && [ -e HEAD-RUN ] && flock -n run.lock true && ! ls ~/bulk/queue ~/bulk/running | grep -q 000-460-300 && cp job.sh job.part && chmod +x job.part && mv -T job.part ~/bulk/queue/000-460-300-mitt-$a.sh && echo $a: queued again"; fi; done; true
