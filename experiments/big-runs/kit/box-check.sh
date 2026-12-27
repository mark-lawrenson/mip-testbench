#!/bin/bash
# threads: 999
# minutes: 75
# quiet: 1
# T-01a2a1cf-e2cb, for T-01a29a57: the box line of ADD-split.md. The 19 permitted long files, one round, one seed, the same on t1, b3, b4, b5 and b6, after the 23:00Z cut and before any sealed copy leaves t1. NOTHING ELSE runs here meanwhile. No sealed and no Mittelmann file.
set -uo pipefail; cd ~/T-01a2a1cf-e2cb/mitt || exit 9; export PATH=$HOME/.cargo/bin:$PATH HARNESS=$(cat HARNESS); unset MT_BUILD_PROFILE MT_CANDIDATE MT_BASELINE MT_SANITIZED MT_TRACK_GAP MT_CORPUS; say() { echo "$(date -u +%FT%TZ) $*"; }
sha256sum -c --quiet SHA256 && . ./lib.sh && clean_harness || { say "kit or harness changed"; exit 9; }
h=$(cat BOXHEAD); R=$(grep "^$h " READY) && . ./upstream.env && . ./$h.env && export MT_BASELINE MT_CANDIDATE && same || { say "workers differ from READY"; exit 9; }
[ "$(cd ~/.local/share/mip-torture/corpus && sha256sum long/*.mps | sha256sum | cut -c1-16)" = ec739ac2fe2a00ca ] || { say "other long files"; exit 9; }
for i in $(seq 20); do awk '{exit !($1 < 1.5)}' /proc/loadavg && break; sleep 30; done; awk '{exit !($1 < 1.5)}' /proc/loadavg || { say "not alone, load $(cat /proc/loadavg)"; exit 9; }
[ ! -e box.jsonl ] || { say "checked before: the first reading counts"; exit 9; }
say "start, head ${h:0:9}"; (cd mt && target/release/mip-torture bench long-bench-t8 --seed 20261227 --jobs 1) > box.tmp 2> box.err; rc=$?; mv box.tmp box.jsonl; say "exit $rc, $(grep -c '"event":"timing"' box.jsonl) pairs"; [ $rc -le 1 ]
