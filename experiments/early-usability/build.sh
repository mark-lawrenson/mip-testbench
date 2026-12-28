#!/bin/bash
# The two programs of RULE-early-1, from the commits in COMMITS: trace2-head and trace2-first print every solution and bound that a user sees, and the reach (probe.py). build.sh FOLDER: FOLDER has COMMITS, probe.py, trace2.cpp and tree-head.tar.gz and tree-first.tar.gz, `git archive` of the two commits
set -u; cd "$1" || exit 9; mkdir -p bin log; J=${J:-8}
for n in head first; do
  [ -e b-$n/.done ] || { rm -rf b-$n s-$n; mkdir s-$n; tar xzf tree-$n.tar.gz -C s-$n && rm -f s-$n/check/instances/sp150x300d.mps* && python3 -I probe.py s-$n || exit 4
    cmake -S s-$n -B b-$n -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DBUILD_EXAMPLES=OFF -DZLIB=ON -DBUILD_TESTING=OFF > log/cmake-$n.log 2>&1 && ninja -j $J -C b-$n bin/highs > log/build-$n.log 2>&1 && touch b-$n/.done || { echo "BUILD $n FAILED"; exit 4; }; }
  g++ -O2 -std=c++11 -I s-$n/highs -I b-$n -I s-$n/extern trace2.cpp -o bin/trace2-$n b-$n/lib/libhighs.a -static-libstdc++ -static-libgcc -lz -lpthread || exit 4
done; sha256sum bin/trace2-head bin/trace2-first
