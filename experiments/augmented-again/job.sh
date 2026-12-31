#!/bin/bash
# job.sh: LP-53 again on t1, by LINES-lp53.md. 8 threads, one solve at a time, nothing to build or download. Safe to start again: finished solves are kept.
set -uo pipefail; cd "$(dirname "$0")" || exit 9; sha256sum -c --quiet SHA256SUMS || exit 9; mkdir -p out roots
for z in gz/*.gz; do f=roots/$(basename "${z%.gz}"); [ -s "$f" ] || { gunzip -c "$z" > "$f.part" && mv "$f.part" "$f"; } || exit 9; done
(cd roots && sha256sum -c --quiet) < roots.sha || { echo "a root LP differs"; exit 9; }
export LD_LIBRARY_PATH=$PWD/lib; ldd bin/M | grep -q "$PWD/lib/libopenblas.so.0" || { echo "not the BLAS of the kit"; exit 9; }; ldd bin/M | grep 'not found' && exit 9
C=$(lscpu -p=CPU,CORE | grep -v '^#' | awk -F, '!s[$2]++ {print $1}' | head -8 | paste -sd,); [ "$(tr , '\n' <<< "$C" | wc -l)" = 8 ] || { echo "fewer than 8 cores"; exit 9; }
echo "cores $C"; lscpu | grep 'Model name'; hostname; sha256sum bin/M; uptime; date -u
taskset -c "$C" python3 -I run.py bin/M roots out && python3 -I read.py out/rows.jsonl; uptime; date -u; echo "ALL DONE"
