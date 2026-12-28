#!/bin/bash
# threads: 99
# minutes: 900
# quiet: 0
# T-01a29aa5 HEUR-73, RULE-rootsub-1.md: head and sub on the 30 development files, five seeds, 8 threads, 120 s, one solve at a time, alone on the server. At most 10 hours. Then the reading, and five more seeds on a flagged file. Safe to start again: what has ended is kept.
# usage: count-job.sh FOLDER     FOLDER has the kit, absolute or relative. The models are fetched from MIPLIB, or copied from $FROM, and must have the hashes of develop.txt. MT is a built checkout of mip-torture
# Exit 0: read, the last lines say MET or MISSED. 9: a check failed and nothing ran. 4: a run failed. 5: the reading failed
set -u -o pipefail; cd "$1" || exit 9; exec 9> lock; flock -n 9 || { echo "THIS JOB STILL RUNS"; exit 8; }
O=out; F=develop.files; B=best-early.tsv; S="7721 7722 7723 7724 7725"; A="7731 7732 7733 7734 7735"
if [ "${DRY:-0}" = 1 ]; then O=out-dry; F=dry.files; B=best-dry.tsv; S="1 2"; A="3 4"; export LIMIT=${LIMIT:-60}; else
  "${MT:-$HOME/T-01a2ab16/mt}"/toolchain/preflight.sh --sums "$PWD/SHA256SUMS" --reserved "$PWD/reserved.txt" --models "$PWD/$F" || exit 9
  mkdir -p models; for f in $(cat $F); do g=models/$f.mps.gz; h=$(awk -v f="$f" '$1 == f {print $2}' develop.txt)
    [ -s $g ] || cp "${FROM:-/nowhere}/$f.mps.gz" $g 2> /dev/null || curl -sSfL --retry 5 -o $g "https://miplib.zib.de/WebData/instances/$f.mps.gz" || { rm -f $g; echo "can't get $f"; exit 9; }
    echo "$h  $g" | sha256sum -c --quiet || { echo "$f isn't the drawn file"; exit 9; }; done; fi
export MODELS=${MODELS:-models}; for f in $(cut -d' ' -f1 $F); do [ -s "$MODELS/$f.mps.gz" ] || { echo "no model $f"; exit 9; }; cut -f1 $B | grep -qxF "$f" || { echo "$B lacks $f"; exit 9; }; done
bash build.sh || exit 9
mkdir -p $O; echo "$(hostname) $(nproc) processors $(uptime)"; sha256sum $F $B
python3 -I early_solve.py runs $O $F head,sub $S > $O/runs.log 2>&1 || { tail -3 $O/runs.log; exit 4; }
[ -e $O/read.txt ] || { python3 -I early_read.py $O $F $B sub head $S --rows > $O/read.t 2>&1 || { cat $O/read.t; exit 5; }; mv $O/read.t $O/read.txt; }
cat $O/read.txt
if [ "${DRY:-0}" != 1 ]; then for x in uccase rmatr; do grep -v "^$x" $F > $O/no-$x.files; echo "=== without $x, no line rests on this:"; python3 -I early_read.py $O $O/no-$x.files $B sub head $S | grep -E '^  (first|near|integral|end) '; done; fi
if grep -q '^LINES: MET' $O/read.txt && grep -q '^FLAGGED .' $O/read.txt; then
  grep '^FLAGGED ' $O/read.txt | tr ' ' '\n' | tail -n +2 > $O/flagged; python3 -I early_solve.py runs $O $O/flagged head,sub $A > $O/again.log 2>&1 || exit 4
  python3 -I early_read.py $O $O/flagged $B sub head $A --again | tee $O/again.txt; fi
uptime; echo "COUNT DONE $(date -u +%FT%TZ)"
