#!/bin/bash
# threads: 16
# minutes: 540
# quiet: 30
# T-01a2ab25: the final head ed9be6525 against SCIP 10.1.0 in LP iterations, with and without presolve. Rule: LINES.md, registered before this job. ONLY IF THE TOY TEST PICKS PRESOLVE.
# 46 points at 8 threads, 2 at a time, then 612 solves at 1 thread, 600 s, 14 at a time. No time is read. Safe to start again: finished solves aren't run again.
set -u; cd ~/T-01a2ab25/headscip || exit 9; W=$PWD; sha256sum -c --quiet --strict SHA256SUMS JOBSUMS || exit 9
C=~/.local/share/mip-torture/corpus/long; (cd $C && sha256sum -c --quiet --strict $W/models19.sha256) || exit 9; (cd gz && sha256sum -c --quiet --strict $W/models32.sha256) || exit 9
awk -F'\t' 'NR>1{print $1}' kinds.tsv > names51.txt; ~/T-01a2ab25/mt/toolchain/preflight.sh --models names51.txt || exit 9
S=~/.cache/mip-torture/scip/bin/scip; $S --version | head -1 | grep "SCIP version 10.1.0" || exit 9; ./head --version | head -1
mkdir -p mps32; for f in $(cut -c67- models32.sha256 | sed 's/\.mps\.gz$//'); do [ -s mps32/$f.mps ] || { gzip -dc gz/$f.mps.gz > mps32/$f.part && mv mps32/$f.part mps32/$f.mps; } || exit 9; done
python3 -I -B run.py points names51.txt points --head $W/head --models mps32:$C --jobs 2 || exit 9
echo "points $(ls points/*.sol | wc -l) of 46"; [ "$(ls points/*.sol | wc -l)" = 46 ] || exit 9
python3 -I -B run.py solves plan.txt out --head $W/head --scip $S --models mps32:$C --points points --jobs 14 || exit 9
echo "logs $(ls out/*.log | wc -l) of 612"; tar -czf headscip-logs.tgz out points && sha256sum headscip-logs.tgz; echo END
