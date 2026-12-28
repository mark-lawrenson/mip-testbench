#!/bin/bash
# threads: 99
# minutes: 2400
# quiet: 0
# T-01a2ab16-early: experiments/early-usability/RULE-early-1.md, one solve at a time at 8 threads, alone on the server (threads: 99 takes all that it has). ITEM=reached: head chooses up to 40 files on which lanes are idle and the user has no solution for 5 s, then head and first run on them, 400 solves of 120 s at most, 13.5 hours. ITEM=develop: head, first and none on develop.files, 450 solves, 15 hours. Then the readings, five fresh seeds for a pair of arms with an unresolved line, and five more on a flagged file. Every step follows from the rule and nothing is read twice. Safe to start again: what has ended is kept. MT is a built checkout of mip-torture. CHECK=1 checks the kit and solves nothing
set -u -o pipefail; ITEM=${ITEM:-reached}; cd ~/T-01a2ab16-early || exit 9; exec 9> lock; flock -n 9 || { echo "THIS JOB STILL RUNS"; exit 8; }
if [ "${DRY:-0}" = 1 ]; then O=out-dry ORDER=dry.files DEV=dry.files BEST=best-dry.tsv N=3; else O=out ORDER=order.files DEV=develop.files BEST=best-early.tsv N=40; fi
case $ITEM in reached) FILES=$O/chosen.files LIST=$ORDER;; develop) FILES=$DEV LIST=$DEV;; *) exit 9;; esac
[ "${DRY:-0}" = 1 ] || [ "$(grep -c . reserved.txt)" -ge 30 ] || { echo "reserved.txt has to be the pool of the held-back files"; exit 9; }
${MT:-$HOME/T-01a2ab16/mt}/toolchain/preflight.sh --sums SHA256SUMS --reserved reserved.txt --models $LIST && sha256sum -c --quiet BINARIES || exit 9
[ "${DRY:-0}" = 1 ] || (cd ${MODELS:-models} && sha256sum -c --quiet ../models.sums) || { echo "a model is missing or changed"; exit 9; }
[ "${CHECK:-0}" = 1 ] && { echo "KIT OK for $ITEM, nothing solved"; exit 0; }
[ -e $O/$ITEM.done ] && { echo "WAS READ BEFORE:"; cat $O/read.$ITEM*.txt; exit 0; }
echo "$(hostname) $(nproc) processors $(uptime)"; mkdir -p $O; L=$O/runs.$ITEM.log
runs() { python3 -I early_solve.py runs $O "$@" > $L 2>&1 && tail -1 $L || { tail -3 $L; exit 4; }; }
reading() { [ -e $1 ] || { python3 -I early_read.py $O "${@:2}" > $1.t 2>&1 || { cat $1.t; exit 5; }; mv $1.t $1; }; cat $1; }
decide() { # decide NEW OLD [--guard]: the readings of one pair of arms, after its five seeds have run
  local r=$O/read.$ITEM.$1-$2 q; reading $r.txt $FILES $BEST $1 $2 7721 7722 7723 7724 7725 "${@:3}" --rows; q=$r.txt
  if grep -q '^LINES: UNRESOLVED' $q; then runs $FILES $1,$2 7726 7727 7728 7729 7730; echo "FRESH SEEDS, THESE DECIDE:"; reading $r-fresh.txt $FILES $BEST $1 $2 7726 7727 7728 7729 7730 "${@:3}" --fresh --rows; q=$r-fresh.txt; fi
  if grep -q '^LINES: MET' $q && grep -q '^FLAGGED .' $q; then grep '^FLAGGED ' $q | tr ' ' '\n' | tail -n +2 > $r.flagged; runs $r.flagged $1,$2 7731 7732 7733 7734 7735; reading $r-again.txt $r.flagged $BEST $1 $2 7731 7732 7733 7734 7735 --again; fi; }
if [ $ITEM = reached ]; then
  [ -e $FILES ] || { python3 -I early_solve.py choose $O $ORDER $N > $O/choose.log 2>&1 && tail -1 $O/choose.log || { tail -3 $O/choose.log; exit 4; }; }
  [ "${DRY:-0}" = 1 ] || [ $(wc -l < $FILES) -ge 20 ] || { echo "FEWER THAN 20 FILES: parked unread"; exit 0; }
  runs $FILES head,first 7721 7722 7723 7724 7725; decide first head
else runs $FILES head,first,none 7721 7722 7723 7724 7725; decide head none; decide first head --guard; fi
touch $O/$ITEM.done; uptime; echo "COUNT $ITEM DONE $(date -u +%FT%TZ)"
