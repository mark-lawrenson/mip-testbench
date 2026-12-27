#!/bin/bash
# rebalance.sh: from the orb. Moves Mittelmann files that haven't started from the box with the most left to the one with the fewest, until they differ by one at most. A file is claimed on its old box before the new one hears of it, so it runs once. Logs every move by position, no name.
set -uo pipefail; P=T-01a2a1cf-e2cb/${MITT:-mitt}; L=$(cd "$(dirname "$0")" && pwd)/moves.log; B=(${BOXES:-b3 b4 b5 t1}); declare -A left; q() { timeout 30 ssh -n $1 "cd $P${DIRS:+-$1} && bash mitt.sh $2"; }
# a move that was cut off between the two boxes: given, and not yet taken. `take` does nothing the second time.
for a in "${B[@]}"; do g=$(q $a given) || { echo "$a: NOT READ, nothing moved"; exit 1; }; while read -r i b n; do [ -z "$i" ] || q $b "take $i $n $a" || { echo "position $i: given by $a, NOT YET TAKEN by $b"; exit 1; }; done <<< "$g"; done
for a in "${B[@]}"; do left[$a]=$(q $a "left $a") || { echo "$a: NOT READ, nothing moved"; exit 1; }; done
while :; do hi= lo=; for a in "${B[@]}"; do n=$(wc -w <<< "${left[$a]}"); [ -z "$hi" ] || [ $n -gt $hn ] && { hi=$a hn=$n; }; [ -z "$lo" ] || [ $n -lt $ln ] && { lo=$a ln=$n; }; done
  [ $((hn - ln)) -ge 2 ] || break; i=$(tail -1 <<< "${left[$hi]}"); left[$hi]=$(sed '$d' <<< "${left[$hi]}"); [[ $i != *+ ]] || break
  n=$(q $hi "give $i $lo") && [ -n "$n" ] || continue; q $lo "take $i $n $hi" || { echo "position $i: given by $hi, NOT YET TAKEN by $lo; the next call repairs it"; exit 1; }; left[$lo]=$(printf '%s\n%s' "$i+" "${left[$lo]}" | sed '/^$/d'); echo "$(date -u +%FT%TZ) position $i: $hi to $lo" | tee -a "$L"; done
# a shard with files left whose script has ended, and that isn't in the queue, is started again
for a in "${B[@]}"; do n=$(q $a "left $a" | wc -w); echo "$a: $n not started"; [ $n != 0 ] || continue
  if [ -n "${TEST:-}" ]; then timeout 30 ssh -n $a "cd $P${DIRS:+-$a} && [ -e HEAD-RUN ] && flock -n run.lock true && { setsid nohup bash $AGAIN $a > /dev/null 2>&1 < /dev/null & echo $a: started again; }"
  else timeout 30 ssh -n $a "cd $P && [ -e HEAD-RUN ] && flock -n run.lock true && ! ls ~/bulk/queue ~/bulk/running | grep -q 000-460-300 && cp job.sh job.part && chmod +x job.part && mv -T job.part ~/bulk/queue/000-460-300-mitt-$a.sh && echo $a: queued again"; fi; done; true
