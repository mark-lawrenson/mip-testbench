#!/usr/bin/env bash
# step.sh JOB MINUTES   what one job does. It keeps what is finished; exit 75: start it again
set -uo pipefail; . "$(dirname "$0")/common.sh"; exec 9> step.$1.lock; flock -n 9 || { say "$1 runs already"; exit 9; }
M=$2; left() { echo $((M - SECONDS / 60 - 5)); }
long() { mt/toolchain/preflight.sh --models "$1" --reserved mt/experiments/dev-draw/held-back.txt > /dev/null || exit 9; }
case $1 in
  probe)   # what the team could save at its kindest, and the 16 new files. The team is off in every solve
    bash build.sh twin && python3 -I teamtime.py check && python3 -I pick.py check || exit 9; bash fetch.sh || exit 9; long develop.names
    python3 -I teamtime.py probe bin/twin "$C" old16.txt out/probe-old --seed 7601 --limit 120 --minutes $(left) || exit $?
    python3 -I teamtime.py probe bin/twin new develop.names out/probe-new --seed 7601 --limit 120 --minutes $(left) || exit $?
    python3 -I pick.py out/probe-new > new16.part && mv new16.part new16.txt && python3 -I teamtime.py ceiling out/probe-old out/probe-new --new new16.txt ;;
  pairs)   # line 2 to 5. It starts only if the ceiling lets it
    python3 -I teamtime.py ceiling out/probe-old out/probe-new --new new16.txt > /dev/null || { say "the ceiling stops this"; exit 1; }
    bash build.sh twin && long new16.txt || exit 9
    python3 -I teamtime.py pairs bin/twin "$C" old16.txt out/pairs-old --seeds 7801,7802,7803 --limit 900 --reps 2 --minutes $(left) || exit $?
    python3 -I teamtime.py pairs bin/twin new new16.txt out/pairs-new --seeds 7801,7802,7803 --limit 120 --minutes $(left) || exit $?
    python3 -I teamtime.py read out/pairs-old out/pairs-new ;;
  paths)   # lines 6 to 8
    bash build.sh s0 terms team forced terms0 team0 || exit 9; r=0
    THREADS=1 SETNAME=one JOBS=${JOBS:-4} python3 path69.py terms=$P/bin/terms team=$P/bin/team || r=1
    THREADS=1 SETNAME=one JOBS=${JOBS:-4} python3 path69.py s0=$P/bin/s0 team=$P/bin/team || say "s0 has another path: read by line 6"
    THREADS=8 SETNAME=eight python3 path69.py terms=$P/bin/terms team=$P/bin/team || r=1
    THREADS=8 SETNAME=eight python3 path69.py terms=$P/bin/terms forced=$P/bin/forced || r=1
    THREADS=8 SETNAME=eight python3 path69.py s0=$P/bin/s0 terms=$P/bin/terms || say "s0 has another path: read by line 6"
    SETNAME=kernel-off JOBS=${JOBS:-4} python3 path69.py terms0=$P/bin/terms0 team0=$P/bin/team0 || r=1
    for x in "4000 20280101 8" "4000 20280102 4" "3000 20280103 8 --near" "1500 20280104 2"; do o=out/models-$(echo $x | tr -d ' -'); [ -s $o ] || { set -- $x; python3 -I pairs.py $1 $2 $3 bin/terms bin/team bin/forced ${4:-} > $o.part 2>&1; [ $? -le 1 ] && mv $o.part $o; }; tail -n 4 $o; grep -q "^team 0 of" $o && grep -q "^forced 0 of" $o && grep -q "^0 runs without" $o || { say "$o MISSED"; r=1; }; done; exit $r ;;
  tests) bash tests.sh team; r=$?; bash tsan.sh || r=1; exit $r ;;
  gates) bash gates.sh team portable light wide edge tree corpus gate ;;
  gates8) bash gates.sh team portable light-t8 wide-t8 tree-t8; r=$?; bash gates.sh forced portable light-t8 wide-t8 tree-t8 || r=1; exit $r ;;
  *) echo "no such job"; exit 9 ;;
esac
