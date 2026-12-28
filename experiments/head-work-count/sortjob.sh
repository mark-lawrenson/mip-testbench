#!/bin/bash
# threads: 4
# minutes: 180
# quiet: 30
# T-01a2ab25: the 102 solves that sort the 51 files of the head count (SPLIT.md and SPLIT-ADDENDUM.md on main): 1.16.1 120 s, SCIP 300 s, 1 thread each, 4 at a time. No time is read. Safe to start again: finished solves aren't run again.
set -u; cd ~/T-01a2ab25/headsort || exit 9; W=$PWD; sha256sum -c --quiet --strict SORTSUMS || exit 9
C=~/.local/share/mip-torture/corpus/long; (cd $C && sha256sum -c --quiet --strict $W/models19.sha256) || exit 9; (cd gz && sha256sum -c --quiet --strict $W/models32.sha256) || exit 9
~/T-01a2ab25/mt/toolchain/preflight.sh --models set32.txt --models long19.txt || exit 9
S=~/.cache/mip-torture/scip/bin/scip; $S --version | head -1 | grep "SCIP version 10.1.0" || exit 9; ./up --version | head -1
mkdir -p mps32 logs; for f in $(cat set32.txt); do [ -s mps32/$f.mps ] || { gzip -dc gz/$f.mps.gz > mps32/$f.part && mv mps32/$f.part mps32/$f.mps; } || exit 9; done
for k in 0 1 2 3; do cat set32.txt long19.txt | awk "NR % 4 == $k" > part$k.txt; python3 -I -B sort.py run part$k.txt logs$k --up $W/up --scip $S --models mps32:$C & done; wait
for k in 0 1 2 3; do cp -p logs$k/*.log logs/; done
echo "sorting logs $(ls logs/*.log | wc -l) of 102"; [ "$(ls logs/*.log | wc -l)" = 102 ] || exit 9; tar -czf headsort-logs.tgz logs && sha256sum headsort-logs.tgz; echo END
