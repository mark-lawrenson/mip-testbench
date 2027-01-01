#!/bin/bash
# threads: 4
# minutes: 240
# T-01a2c026, PRE-20: is the crash of joined set 5030 the parent's? Address sanitizer, both builds, with one failed allocation in HPresolve::addToMatrix. Untimed. Safe to start again
. $HOME/T-01a2c026/pre20/env.sh; mt/toolchain/preflight.sh --models join/names.txt || exit 9
for x in "s0f d22815be78" "s3f 0789733e3ab4f68ddf94e12f76de0d2f7dc3ea0a"; do set -- $x
  [ -d src-$1 ] || git -C $HOME/HiGHS worktree add -q --detach $P/src-$1 $2 || die tree
  grep -q MT_FAIL_ADD src-$1/highs/presolve/HPresolve.cpp || python3 -I failadd.py src-$1 || die edit
  cmake -S src-$1 -B b-$1 -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_FLAGS_RELEASE="-O1 -g1 -DNDEBUG -fsanitize=address -fno-omit-frame-pointer" -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DBUILD_EXAMPLES=OFF > out/build.$1.log 2>&1 && ninja -C b-$1 -j4 highs >> out/build.$1.log 2>&1 || die "build $1"
  L=$(find b-$1 -name libhighs.a | head -1); g++ -O1 -fsanitize=address -std=c++17 -Isrc-$1/highs -Isrc-$1/extern -Ib-$1 join/join.cpp $L -lpthread -lz -ldl -o join-$1 || die join; done; say "built s0f s3f"
M=""; for n in drayage-100-12 lectsched-4-obj misc07 mik-250-20-75-2 flugpl neos-3045796-mogo; do M="$M $T/models/$n.mps"; done; mkdir -p out/fail
for k in 0 1 2 3 5 8 13 21 34 55; do for a in s0 s3; do f=out/fail/$a.$k; MT_FAIL_ADD=$k ASAN_OPTIONS=detect_leaks=0 timeout 400 ./join-${a}f 5030 4 150 1e-4 s $M > $f.out 2> $f.err; r=$?
  say "fail $k $a rc $r $(grep ADDROWS $f.err | tail -1) | $(grep -m1 -o 'AddressSanitizer: [a-z-]*' $f.err) | $(grep -m4 -oE '#[0-3] 0x[0-9a-f]+ in [A-Za-z:_]+' $f.err | sed 's/.* in //' | tr '\n' ' ')"; done; done
say "FAILADD DONE"
