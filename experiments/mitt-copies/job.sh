#!/bin/bash
# threads: 16
# minutes: 140
# quiet: 15
# T-01a2ab25: does shuffling a file, or SCIP's quick presolve after it, change our ratio of times? The frozen head ed9be6525 against 1.16.1, 8 threads, 300 s.
# Rule: LINES.md, registered before this job. ALONE on c1: it reads times. 68 files, three arms, seeds 41 to 43, and 44 if there is time: 1,224 or 1,632 solves, two at a time, each on 8 cores of its own.
# Safe to start again: a pair that is there isn't solved again.
set -u; cd ~/T-01a2ab25/copies || exit 9; W=$PWD; began=$(date +%s); sha256sum -c --quiet --strict SHA256SUMS JOBSUMS || exit 9
ln -sfn ~/T-01a2ab25/mt/target target; C=~/.local/share/mip-torture/corpus
mkdir -p models bin; for f in $(cat files.txt); do for d in $C $C/long; do [ ! -e $d/$f.mps ] || ln -sfn $d/$f.mps models/$f.mps; done; done
(cd models && sha256sum -c --quiet --strict $W/models68.sha256) || exit 9; toolchain/preflight.sh --models files.txt --models models || exit 9
for t in head up; do
  [ -x bin/$t ] && continue
  rm -rf src-$t b-$t; mkdir src-$t; tar -xzf src-$t.tgz -C src-$t --no-same-owner || exit 9
  { cmake -S src-$t -B b-$t -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DBUILD_EXAMPLES=OFF -DZLIB=OFF -DHIGHS_BUILD_GITHASH=$t && cmake --build b-$t -j 16 --target highs-bin; } > build-$t.log 2>&1 && cp b-$t/bin/highs bin/$t || { grep -E "error" -A4 build-$t.log | head -30; exit 9; }
done
sha256sum bin/*
# The copies made here have to be, byte for byte, those whose hashes were registered.
for s in 41 42 43 44; do for o in "" --scip-presolve; do toolchain/mitt-copies.sh $o models $s || exit 9; done; done
for k in shuffled scip-presolved; do for s in 41 42 43 44; do echo "$(sha256sum < models/$k-$s/SHA256SUMS | cut -c-64)  $k-$s"; done; done | diff copies.sha256 - || { echo "the copies differ from the registered ones"; exit 9; }
echo "ready after $((($(date +%s) - began) / 60)) minutes"; ulimit -v 28000000
python3 -I -B run.py out --bins bin --models models --files files.txt --seeds 41,42,43 --fourth 44 --by 82 || exit 9
echo "logs $(ls out/*.log | wc -l)"; python3 -I -B read.py out files.txt long18.txt --rows > reading.txt; echo "read $?"
tar -czf copies-logs.tgz out reading.txt && sha256sum copies-logs.tgz reading.txt; echo END
