#!/usr/bin/env bash
# A complete LP baseline, not a speedup verdict. Run only on an isolated host.
set -euo pipefail
[[ $# == 1 && $1 =~ ^[0-9]+$ ]] || { echo 'usage: ./ci lp SEED' >&2; exit 2; }
seed=$1
: "${MT_CANDIDATE:?build the candidate first}" "${MT_UPSTREAM:?build pinned upstream first}"
[[ -x $MT_CANDIDATE && -x $MT_UPSTREAM && ! $MT_CANDIDATE -ef $MT_UPSTREAM ]] || {
    echo 'LP baseline needs two distinct worker executables' >&2; exit 2;
}
profile=$(head -1 "$(dirname "$MT_CANDIDATE")/profile")
[[ $profile == best-* && $profile == "$(head -1 "$(dirname "$MT_UPSTREAM")/profile")" ]] || {
    echo 'LP baseline needs matching best builds' >&2; exit 2;
}
mkdir -p out
out=$(mktemp -d "out/lp-$seed.XXXXXXXX")
echo "LP reports: $out"
toolchain/lp-large.sh
awk '{print "corpus:" $2}' toolchain/lp-large.sha256 | sort >"$out/expected"
models=29
[[ $(wc -l <"$out/expected") == "$models" ]]
swap() { awk '/^pswp(in|out) / {print}' /proc/vmstat; }
swap >"$out/swap"
for pass in control control-t8 lp-large lp-large-t8 lp-large-ipm lp-large-ipm-t8; do
    battery=${pass/control/lp-large}
    export MT_BASELINE=$MT_UPSTREAM
    if [[ $pass == control* ]]; then export MT_BASELINE=$MT_CANDIDATE; fi
    log=$out/$pass.jsonl
    echo "$pass"
    target/release/mip-torture bench "$battery" --seed "$seed" --jobs 1 --diagnostics >"$log" 2>"$out/$pass.err"
    swap | cmp "$out/swap" -
    n=1
    if [[ $pass == *-t8 ]]; then n=8; fi
    jq -e --argjson n "$n" --argjson models "$models" 'select(.event=="bench") | .ok and .sandboxed and .cases==$models
        and .processors_per_job==$n and (.held_on | length)==$n' "$log"
    cores=$(jq -r 'select(.event=="bench") | .held_on[]' "$log" | while read -r cpu; do
        cat "/sys/devices/system/cpu/cpu$cpu/topology/thread_siblings_list"
    done | sort -u | wc -l)
    [[ $cores == "$n" ]]
    jq -r 'select(.event=="timing") | [.family,.instance] | @tsv' "$log" | sort >"$out/$pass.inputs"
    cut -f1 "$out/$pass.inputs" | cmp "$out/expected" -
    cmp "$out/control.inputs" "$out/$pass.inputs"
    jq -r 'select(.event=="timing" and .states==["unsolved","unsolved"]) | .family' "$log" >"$out/$pass.unsolved"
    if [[ $pass == control* ]]; then
        jq -es 'any(.[]; .event=="comparison" and .verdict=="no difference shown" and .shift==10
            and .low>=0.97 and .high<=1.03) and all(.[] | select(.event=="timing");
            (.seconds|max)+10 <= 1.10*((.seconds|min)+10))' "$log"
    fi
done
