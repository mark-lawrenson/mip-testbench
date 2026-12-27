#!/bin/bash
# split.sh run ROUND | run guards | read | draw. The sealed run split over t1, b3, b4 and b5, with the guards on b6 or on t1 (ADD-split.md). First half of each box's queue job; the second is the Mittelmann shard. Prints no file name.
# run ROUND: as sealed.sh run: waits for START and HEAD, checks, then times round ROUND of the 40 sealed files. The file SPLIT names the server that times the three guards, which decide for all. If that is t1, it times them first and goes on only if they pass. On every box but t1 the sealed files are deleted and the other keys come back when it ends, however it ends. A run that was cut off is not started again.
# run guards: on b6, if SPLIT names it: the three guards alone. No sealed file is there, and none is opened.
# draw (t1, after its round): the four rounds drawn on this box alone, with a stand-in that solves nothing, for the hashes of the texts.
# read (t1, by read-split.sh from the orb): reads all parts as one run, then trigger.py.
set -uo pipefail; P=${KIT:-$HOME/T-01a2a1cf-e2cb/sealed}; T=${TEST:-0}; BOX=${BOX:-$(hostname | sed 's/^highs-//')}; M=${1:-}; say() { echo "$(date -u +%FT%TZ) $BOX: $*"; }; stop() { say "STOPPED: $*"; echo "$*" >> "$P/STOPPED"; exit 9; }
# First of all, so that no fault below can keep the files here or the keys away.
unseal() { local n w l; w=$(sweep) || w="NOT SWEPT, unknown how many"; [ $BOX != t1 ] || { say "$w model texts left in /dev/shm"; return 0; }
  n=$(ls "$P"/corpus/long-wide/*.mps 2>/dev/null | wc -l); rm -rf "$P/corpus/long-wide"; l=$(find "$P/corpus" -path '*long-wide*' -name '*.mps*' 2>/dev/null | wc -l); say "deleted $n sealed files, $l left, and $w model texts left in /dev/shm" | tee -a "$P/deletions.log"
  [ "$l $w" = "0 0" ] || { say "THE OTHER KEYS STAY OFF until nothing is left" | tee -a "$P/deletions.log"; return 0; }
  [ $T = 1 ] || { [ -s ~/.ssh/authorized_keys.sealed-460 ] && mv ~/.ssh/authorized_keys.sealed-460 ~/.ssh/authorized_keys && say "the other keys are back: $(wc -l < ~/.ssh/authorized_keys)" | tee -a "$P/deletions.log"; }; }
[ "$M" != run ] || { trap unseal EXIT; trap 'exit 9' TERM INT HUP; }
cd "$P" || exit 9; . ./lib.sh
export PATH=$HOME/.cargo/bin:$PATH; unset MT_BUILD_PROFILE MT_CANDIDATE MT_BASELINE MT_SANITIZED MT_TRACK_GAP; HARNESS=$(cat HARNESS); sha256sum -c --quiet SHA256 || stop "files differ from SHA256"
C=$P/corpus; { [ $BOX = t1 ] || [ "${2:-}" = guards ]; } && [ $T = 0 ] && C=${MT_CORPUS:-$HOME/.local/share/mip-torture/corpus}; export MT_CORPUS=$C
WHY="Box $BOX of one look: the split verdict of the frozen head, registered in experiments/README.md"
part() { (cd mt; target/release/mip-torture speedup wide --rounds 4 --part $1 --jobs 1 --look "$WHY" ${SEED:+--seed $SEED}) > $2.jsonl 2> $2.err; }
hashes() { awk -v r=$2 '/"event":"timing"/ {if (match($0, /"instance":"[0-9a-f]*"/)) print r, ++n, substr($0, RSTART + 12, 16)}' $1.jsonl; }
case $M in
run) K=${2:-0}; [[ $K = [1-4] || $K = guards ]] || stop "which round?"; G=$(cat SPLIT 2>/dev/null); [ -n "$G" ] || [ $T != 1 ] || G=t1; [[ $G = t1 || $G = b6 ]] || stop "SPLIT names no server for the guards"
  if [ $K = guards ]; then [ $BOX = $G ] && [ $G != t1 ] || stop "the guards belong to $G"; W=0; else W=40; [ $BOX != b6 ] || stop "b6 has no round"; fi
  [ ! -e STARTED ] || stop "started before: a second start would be another look"; ready || stop "START or READY"; same || stop "workers or profiles differ from READY"
  [[ "$("$(dirname "$MT_CANDIDATE")/install/bin/highs" --version)" == *"${h:0:9}"* ]] || stop "worker of another commit"; clean_harness || stop "the harness checkout changed"
  [ $T = 1 ] || { [ "$(ls "$C"/long-wide/*.mps 2>/dev/null | wc -l)" = $W ] && [ "$(ls "$C"/long/*.mps | wc -l)" = 19 ] && [ "$(ls "$C"/*.mps | wc -l)" = 50 ]; } || stop "corpus counts"
  [ $BOX = t1 ] || [ $K = guards ] || { [ "$(stat -c %a corpus)" = 700 ] && (cd corpus && sha256sum -c --quiet ../SEALED.sha256); } || stop "sealed copy: mode or sums"
  for i in $(seq 40); do awk '{exit !($1 < 1.5)}' /proc/loadavg && break; [ $T = 1 ] && break; sleep 30; done; [ $T = 1 ] || awk '{exit !($1 < 1.5)}' /proc/loadavg || stop "not alone, load $(cat /proc/loadavg)"
  date -u +%FT%TZ > STARTED; echo $h > HEAD-RUN; echo $G > GUARDS-BY; say "start, head $h, round $K, guards on $G"
  if [ $BOX = $G ]; then part guards guards; rc=$?; say "guards ended, exit $rc"; [ $rc = 0 ] || stop "the guards ended with exit $rc: no sealed file is opened here, and the rounds of the other servers aren't read"; fi
  [ $K != guards ] || { date -u +%FT%TZ > ENDED; exit 0; }
  part $K round-$K; rc=$?; say "round $K ended, exit $rc, $(grep -c '"event":"timing"' round-$K.jsonl) pairs"; [ $rc -le 1 ] || stop "round $K ended with exit $rc"
  hashes round-$K $K | tee hashes-$K | sed "s/^/$BOX text: round, turn, instance: /"; date -u +%FT%TZ > ENDED ;;
draw) [ -e ENDED ] || stop "no round ended here: nothing to draw"; h=$(cat HEAD-RUN) && . ./upstream.env && . ./$h.env || stop "no run"; S=$(grep '"event":"bench"' round-1.jsonl | grep -m1 '"battery":"long-wide-t8"' | grep -o '"seed":[0-9]*' | cut -d: -f2); [ -n "$S" ] || stop "no seed in round 1"; mkdir -p stand; install -m 755 standin.py stand/standin-shim; export MT_CANDIDATE=$P/stand/standin-shim MT_BASELINE=$P/stand/standin-shim SEED=$S WHY="Redraw of the texts with a stand-in that solves nothing: part of the one look of the split verdict, registered in experiments/README.md"; : > hashes-draw
  for r in 1 2 3 4; do part $r draw-$r; [ $? -le 1 ] || stop "draw of round $r"; hashes draw-$r $r >> hashes-draw; done; say "drew $(wc -l < hashes-draw) texts on one box, seed $S" ;;
read) grep -q '  TAIL$' SHA256 || stop "SHA256 has no sum of TAIL"; h=$(cat HEAD-RUN) && . ./upstream.env && . ./$h.env && export MT_CANDIDATE MT_BASELINE || stop "no run"; cat parts/hashes-[1-4] | sort -n -k1 -k2 > parts/hashes; echo "texts: $(wc -l < parts/hashes), equal to the draw on one box: $(cmp -s parts/hashes <(sort -n -k1 -k2 hashes-draw) && echo yes || echo NO)"
  cmp -s parts/hashes <(sort -n -k1 -k2 hashes-draw) || { echo "no reading: the texts differ"; exit 9; }
  D=$P/parts; (cd mt; target/release/mip-torture speedup wide --rounds 4 ${SEED:+--seed $SEED} --from $D/guards.jsonl,$D/round-1.jsonl,$D/round-2.jsonl,$D/round-3.jsonl,$D/round-4.jsonl) > wide.jsonl 2> wide.err; rc=$?; echo $rc > exit; tail -2 wide.err; python3 -I trigger.py wide.jsonl $rc TAIL | tee TRIGGER.tmp; mv TRIGGER.tmp TRIGGER ;;
*) stop "run, draw or read?" ;; esac
