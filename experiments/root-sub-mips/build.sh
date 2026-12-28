#!/bin/bash
# build.sh: the two programs of RULE-rootsub-1 from public HiGHS and the bundle: head = ed9be6525, sub = 4c3507ae7 with the option on by its default
set -u; cd "$(dirname "$0")" || exit 9; mkdir -p bin log; J=${J:-8}
[ -d highs.git ] || { git clone -q --bare https://github.com/mark-lawrenson/TurboHiGHS highs.part && mv highs.part highs.git; } || exit 9
git -C highs.git fetch -q "$PWD/root-side-user.bundle" '+refs/heads/root-side-user:refs/x/sub' || exit 9
for n in head sub; do
  c=$(sed -n "s/^${n^^}=//p" COMMITS); [ -n "$c" ] || exit 9
  [ -e bin/trace2-$n ] && continue
  rm -rf s-$n b-$n; mkdir s-$n; git -C highs.git archive $c | tar x -C s-$n || exit 4; rm -f s-$n/check/instances/sp150x300d.mps*
  cmake -S s-$n -B b-$n -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DBUILD_EXAMPLES=OFF -DZLIB=ON -DBUILD_TESTING=OFF > log/cmake-$n.log 2>&1 && ninja -j $J -C b-$n highs > log/build-$n.log 2>&1 || { echo "BUILD $n FAILED"; exit 4; }
  g++ -O2 -std=c++11 -I s-$n/highs -I b-$n -I s-$n/extern trace2.cpp -o bin/trace2-$n.t b-$n/lib/libhighs.a -static-libstdc++ -static-libgcc -lz -lpthread && mv bin/trace2-$n.t bin/trace2-$n || exit 4
done
grep -q 'advanced, &mip_heuristic_run_root_sub_mips, true)' s-sub/highs/lp_data/HighsOptions.h || { echo "the option isn't on by default"; exit 4; }
sha256sum bin/trace2-head bin/trace2-sub
