#!/bin/bash
# threads: 99
# minutes: 2880
# quiet: 0
# T-01a2ab16-early-dev: experiments/early-usability/RULE-early-1.md, the two readings that aren't on the reached files. (1) HEUR-70: head and none on slow.files, 300 solves of 120 s at most, 10 hours. (2) HEUR-71 no worse: first and head on develop.files, 290 solves, 9.7 hours. Each is read once. Five fresh seeds decide a reading with an unresolved line, as long again, and five more ask about a flagged file. One solve at a time at 8 threads, alone on the server (threads: 99 takes all that it has). Safe to queue again: what has ended is kept. MT is a built checkout of mip-torture. CHECK=1 checks the kit and solves nothing
set -u -o pipefail; cd ~/T-01a2ab16-early-dev || exit 9; exec 9> lock; flock -n 9 || { echo "THIS JOB STILL RUNS"; exit 8; }
if [ "${DRY:-0}" = 1 ]; then O=out-dry SLOW=dry.files DEV=dry.files BEST=best-dry.tsv; else O=out SLOW=slow.files DEV=develop.files BEST=best-early.tsv; fi
${MT:-/home/bench/mt-ab16}/toolchain/preflight.sh --sums SHA256SUMS-develop --reserved reserved.txt --models $SLOW --models $DEV && sha256sum -c --quiet BINARIES || exit 9
[ "${DRY:-0}" = 1 ] || (cd models && sha256sum -c --quiet ../models-develop.sums) || { echo "a model is missing or changed"; exit 9; }
[ "${CHECK:-0}" = 1 ] && { echo "KIT OK for develop, nothing solved"; exit 0; }
[ -e $O/done ] && { echo "WAS READ BEFORE:"; cat $O/read.*.txt; exit 0; }
echo "$(hostname) $(nproc) processors $(uptime)"
part() { # part NEW OLD FILES [--guard]: solves and readings of one pair of arms. Its runs have a folder of their own, so that both arms always run back to back
  local new=$1 old=$2 files=$3 d=$O/$1-$2 r=$O/read.$1-$2 q; shift 3; mkdir -p $d
  runs() { python3 -I early_solve.py runs $d "$@" > $d.log 2>&1 && tail -1 $d.log || { tail -3 $d.log; exit 4; }; }
  reading() { [ -e $1 ] || { python3 -I early_read.py $d "${@:2}" > $1.t 2>&1 || { cat $1.t; exit 5; }; mv $1.t $1; }; cat $1; }
  runs $files $new,$old 7721 7722 7723 7724 7725; q=$r.txt; reading $q $files $BEST $new $old 7721 7722 7723 7724 7725 "$@" --rows
  if grep -q '^LINES: UNRESOLVED' $q; then runs $files $new,$old 7726 7727 7728 7729 7730; echo "FRESH SEEDS, THESE DECIDE:"; q=$r-fresh.txt; reading $q $files $BEST $new $old 7726 7727 7728 7729 7730 "$@" --fresh --rows; fi
  if grep -q '^LINES: MET' $q && grep -q '^FLAGGED .' $q; then grep '^FLAGGED ' $q | tr ' ' '\n' | tail -n +2 > $r.flagged; runs $r.flagged $new,$old 7731 7732 7733 7734 7735; reading $r-again.txt $r.flagged $BEST $new $old 7731 7732 7733 7734 7735 --again; fi; }
part head none $SLOW; part first head $DEV --guard
touch $O/done; uptime; echo "COUNT develop DONE $(date -u +%FT%TZ)"
