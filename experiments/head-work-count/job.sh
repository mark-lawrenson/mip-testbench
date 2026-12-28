#!/bin/bash
# threads: 16
# minutes: 300
# quiet: 30
# T-01a2ab25: the final head ed9be6525 against 1.16.1 in LP iterations and branchings, both with a probe that only counts. Rule: LINES.md, registered before this job.
# 32 files, then the 19 long ones; default search, 8 threads, seeds 2801 to 2803, 600 s, 306 solves, 2 at a time. No time is read. Safe to start again: finished solves aren't run again.
# It takes the place of 990-ab25-bigtree.sh.
set -u; cd ~/T-01a2ab25/headcount || exit 9; W=$PWD; sha256sum -c --quiet --strict SHA256SUMS JOBSUMS || exit 9
C=~/.local/share/mip-torture/corpus/long; (cd $C && sha256sum -c --quiet --strict $W/models19.sha256) || exit 9
(cd ../size/mps && sha256sum -c --quiet --strict $W/models32.sha256) || exit 9
~/T-01a2ab25/mt/toolchain/preflight.sh --models set32.txt --models long19.txt || exit 9
mkdir -p bin mps32; for f in $(cat set32.txt); do [ -s mps32/$f.mps ] || { gzip -dc ../size/mps/$f.mps.gz > mps32/$f.part && mv mps32/$f.part mps32/$f.mps; } || exit 9; done
for t in head up; do
  [ -x bin/$t ] && continue
  rm -rf src-$t b-$t; mkdir src-$t; tar -xzf src-$t.tgz -C src-$t --no-same-owner || exit 9
  { cmake -S src-$t -B b-$t -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DBUILD_EXAMPLES=OFF -DZLIB=OFF -DHIGHS_BUILD_GITHASH=bt$t && cmake --build b-$t -j 16 --target highs-bin; } > build-$t.log 2>&1 && cp b-$t/bin/highs bin/$t || { grep -E "error" -A4 build-$t.log | head -30; exit 9; }
done
sha256sum bin/*
python3 -I run.py plan-32.txt out --bins bin --models mps32 --jobs 2 || exit 9
echo "logs $(ls out/*.log | wc -l) of 192"; python3 -I read.py out set32.txt
python3 -I run.py plan-19.txt out19 --bins bin --models $C --jobs 2 || exit 9
echo "logs $(ls out19/*.log | wc -l) of 114"; python3 -I read.py out19 long19.txt
tar -czf headcount-logs.tgz out out19 && sha256sum headcount-logs.tgz; echo END
