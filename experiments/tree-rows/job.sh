#!/bin/bash
# job.sh: CUT-61 as a separator, by LINES-cut61.md (sha in SHA256SUMS). Untimed, 8 threads a solve, one solve at a time. Safe to start again.
set -uo pipefail; cd "$(dirname "$0")" || exit 9; sha256sum -c --quiet SHA256SUMS || exit 9; mkdir -p out bin
if [ ! -x bin/P ] || [ ! -x bin/S ]; then rm -rf src b; mkdir src; tar xzf src.tgz -C src || exit 9
  for x in S P; do [ $x = P ] && { (cd src && patch -s -R -p1 < ../commit.patch) || exit 9; [ -e src/highs/mip/HighsTreeFlowSeparator.cpp ] && { echo "P holds the change"; exit 9; }; }
    { cmake -S src -B b -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DBUILD_EXAMPLES=OFF -DZLIB=OFF && cmake --build b -j 8 --target highs-bin; } > out/make.$x.log 2>&1 && cp b/bin/highs bin/$x || { tail -5 out/make.$x.log; exit 9; }; done; fi
sha256sum bin/P bin/S; cmp -s bin/P bin/S && { echo "the builds are the same"; exit 9; }; date -u
for f in fixnet6 neos-1225589; do [ -s mps/$f.mps ] || gunzip -c /home/bench/T-01a29aa5-7fa1/scan/mps/$f.mps.gz > mps/$f.mps || exit 9; done
python3 -I run.py 1 && python3 -I read.py out/rows.jsonl; date -u; echo "ALL DONE"
