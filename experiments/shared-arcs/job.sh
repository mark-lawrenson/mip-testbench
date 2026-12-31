#!/bin/bash
# job.sh: CUT-73, third kind, by LINES-arcs.md (3cb6af24) and AMENDMENT-1.md. Not timed. 8 solves at a time, 1 thread each. Read once.
set -uo pipefail; cd "$(dirname "$0")" || exit 9; sha256sum -c --quiet SHA256SUMS || exit 9; mkdir -p out bin
if [ ! -x bin/highs ]; then rm -rf src b; mkdir src; tar xzf src.tgz -C src || exit 9
  { cmake -S src -B b -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DBUILD_EXAMPLES=OFF -DZLIB=OFF && cmake --build b -j 8 --target highs-bin; } > out/make.log 2>&1 && cp b/bin/highs bin/ || { tail -5 out/make.log; exit 9; }; fi
sha256sum bin/highs; date -u; for f in $(cat files.txt); do [ -s mps/$f.mps ] || gunzip -c mps/$f.mps.gz > mps/$f.mps || exit 9; done
python3 -s run.py 8 texts || exit 1; tail -n +1 out/*.sep; date -u
for f in $(cat files.txt); do [ ! -s mps/$f.S.mps ] && { echo "$f no S text"; continue; }; python3 -s check.py mps/$f.mps mps/$f.S.mps || exit 1; done
python3 -s run.py 8 && python3 -I read.py out/rows.jsonl known.txt; date -u; echo "ALL DONE"
