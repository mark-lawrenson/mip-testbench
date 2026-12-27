#!/bin/bash
# sealed.sh prep ON OFF | sealed.sh run. The sealed run on t1, with nobody at hand. Not yet run on t1.
# prep (after the joining cut, before 03:30Z): fetches stack.bundle, builds upstream 1.16.1 and both heads in the `best` profile, writes READY. Solves no sealed file.
# run (first half of t1's queue job): waits for START (04:00Z) and for HEAD (one line, 40 digits, ON or OFF of prep), checks everything, then `speedup wide --rounds 4`, one look. Then trigger.py writes TRIGGER with "start" or "wait" for the full run. A run that was cut off is NOT started again: each start is a look.
set -uo pipefail; P=${KIT:-$HOME/T-01a2a1cf-e2cb/sealed}; cd "$P" || exit 9; say() { echo "$(date -u +%FT%TZ) $*"; }; stop() { say "STOPPED: $*"; echo "$*" > STOPPED; [ $M != run ] || [ -e TRIGGER ] || printf "wait\nno reading: the sealed run stopped. The full run waits\n" > TRIGGER; exit 9; }; M=${1:-}
export PATH=$HOME/.cargo/bin:$PATH MT_BUILD_PROFILE=best; unset MT_CANDIDATE MT_BASELINE MT_SANITIZED MT_TRACK_GAP; N=$(nproc); HARNESS=$(cat HARNESS); . ./lib.sh
sha256sum -c --quiet SHA256 || stop "files differ from SHA256"
case ${1:-} in
prep) on=$2 off=$3
  harness || stop "no harness $HARNESS"
  [ -d highs.git ] || git clone -q --bare https://github.com/mark-lawrenson/HiGHS highs.git || stop clone; git -C highs.git fetch -q "$P/stack.bundle" '+refs/heads/*:refs/x/*' || stop bundle
  cd mt; toolchain/build.sh upstream > ../upstream.env 2> ../upstream.log || stop "upstream build"
  for h in $on $off; do [ ${#h} = 40 ] || stop "a full hash, please"; [ -d ../src-$h ] || git -C ../highs.git worktree add -q --detach "$P/src-$h" $h || stop "no commit $h"
    CANDIDATE_SRC=$P/src-$h toolchain/build.sh candidate > ../$h.env 2> ../$h.log || stop "build of $h"; done; cd ..
  for h in $on $off; do (. ./upstream.env; . ./$h.env; echo "$h $(sha256sum < "$MT_CANDIDATE" | cut -d' ' -f1) $(cat "$(dirname "$MT_CANDIDATE")/profile") upstream $(sha256sum < "$MT_BASELINE" | cut -d' ' -f1) $(cat "$(dirname "$MT_BASELINE")/profile")"); done | tee READY ;;
run) [ ! -e STARTED ] || stop "started before: a second start would be another look"; ready || stop "START or READY"; same || stop "workers or profiles differ from READY"
  [[ "$("$(dirname "$MT_CANDIDATE")/install/bin/highs" --version)" == *"${h:0:9}"* ]] || stop "worker of another commit"
  clean_harness || stop "the harness checkout changed"
  C=${MT_CORPUS:-$HOME/.local/share/mip-torture/corpus}; [ "$(ls "$C"/long-wide/*.mps | wc -l)" = 40 ] && [ "$(ls "$C"/long/*.mps | wc -l)" = 19 ] && [ "$(ls "$C"/*.mps | wc -l)" = 50 ] || stop "corpus counts"
  for i in $(seq 40); do awk '{exit !($1 < 1.5)}' /proc/loadavg && break; sleep 30; done; awk '{exit !($1 < 1.5)}' /proc/loadavg || stop "not alone, load $(cat /proc/loadavg)"
  date -u +%FT%TZ > STARTED; say "start, head $h"; cd mt; target/release/mip-torture speedup wide --rounds 4 --jobs 1 --look "The verdict of the frozen head ${h:0:9}, registered in experiments/README.md" > ../wide.jsonl 2> ../wide.err; rc=$?; cd ..; echo $rc > exit; say "exit $rc, $(sweep) model texts left in /dev/shm"
  python3 -I trigger.py wide.jsonl $rc TAIL | tee TRIGGER.tmp; mv TRIGGER.tmp TRIGGER ;;
*) stop "prep or run?" ;; esac
