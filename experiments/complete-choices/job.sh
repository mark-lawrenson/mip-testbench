#!/bin/bash
# job.sh: CUT-60's complete rows as a separator, by LINES-cut60.md (sha in SHA256SUMS). Not timed. 8 solves at a time, 1 thread each.
#  1 build S (P is S with CP_OFF, which returns before any row: no row, no change)  2 random models: a wrong optimum stops the job  3 the 13 unrun files
set -uo pipefail; cd "$(dirname "$0")" || exit 9; sha256sum -c --quiet SHA256SUMS || exit 9; mkdir -p out bin mps
if [ ! -x bin/S ]; then rm -rf src b; mkdir src; tar xzf src.tgz -C src && (cd src && patch -s -p1 < ../probe.patch) || exit 9
  { cmake -S src -B b -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DBUILD_EXAMPLES=OFF -DZLIB=OFF && cmake --build b -j 8 --target highs-bin; } > out/make.log 2>&1 && cp b/bin/highs bin/S || { tail -5 out/make.log; exit 9; }; fi
printf '#!/bin/bash\nCP_OFF=1 exec %s "$@"\n' "$PWD/bin/S" > bin/P; chmod +x bin/P; sha256sum bin/S; date -u
[ -s out/ptest.txt ] || { seq 1 8 | xargs -P 8 -I{} python3 -s ptest.py bin/S 1500 {} sep > out/ptest.txt 2>&1; }; cat out/ptest.txt; grep -q BAD out/ptest.txt && { echo "WRONG OPTIMUM: stopped"; exit 1; }
[ "$(grep -c "^{'models'" out/ptest.txt)" = 8 ] || { echo "the test on random models did not finish"; exit 1; }; date -u
for f in $(cat files.txt); do [ -s mps/$f.mps ] || gunzip -c /home/bench/T-01a29aa5-7fa1/scan/mps/$f.mps.gz > mps/$f.mps || exit 9; done
python3 -I run.py 8 && python3 -I read.py out/rows.jsonl known.txt; date -u; echo "ALL DONE"
