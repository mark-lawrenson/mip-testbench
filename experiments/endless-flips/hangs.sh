#!/bin/bash
# hangs.sh NAME:KERNEL...: 3ce1's three models that never ended (proof/hang3), seeds 0 to 9 at 1, 3, 5 threads, presolve on and off, default gaps, then the runs in which 3ce1 found them. 10 s limit.
# ended: before the limit. MOVES: at the limit, with more nodes or LP iterations than after 4 s, so the search goes on. STILL: at the limit with the same counts as after 4 s, so one LP doesn't end. HANG: still there after 40 s. At most 6 runs at once
cd $HOME/T-01a2a528-d01a/proof || exit 9; O=$PWD/out/hangs; mkdir -p $O; export O
go() { printf "threads = $t\npresolve = $p\nmip_node_lp_kernel = $k\nrandom_seed = $s\ntime_limit = $1\nlog_file = \n" > $o; [ $e = 0 ] || printf "mip_root_sepa_rounds_factor = $e\n" >> $o; timeout -k 2 40 bin/highs-$b --options_file $o hang3/huge-$m.mps > $o.l 2>/dev/null; c=$?; r=$(awk '/^  Status/{s=$2"_"$3} /^  Primal bound/{q=$3} /^  Dual bound/{d=$3} /^  Nodes/{n=$2} /^  LP iterations/{i=$3} END{print s, q, d, n, i}' $o.l); }
one() { b=$1 k=$2 m=$3 t=$4 p=$5 s=$6 e=$7; o=$(mktemp); go 10; x=ended; r1=$r; [ $c -gt 1 ] && x=EXIT$c; [ $c = 124 ] || [ $c = 137 ] && x=HANG
case "$r1" in Time*) [ $x = ended ] && { go 4; x=MOVES; [ "$(echo $r | cut -d' ' -f4,5)" = "$(echo $r1 | cut -d' ' -f4,5)" ] && x=STILL; };; esac
echo "STALL $b kernel=$k $m threads=$t presolve=$p seed=$s rounds=$e $x $r1"; rm -f $o $o.l; }
export -f one go
for x in "$@"; do b=${x%:*} k=${x#*:}; for m in 1000200331 1000200011 1000200895; do for t in 1 3 5; do for p in on off; do for s in 0 1 2 3 4 5 6 7 8 9; do echo $b $k $m $t $p $s 0; done; done; done; done
echo $b $k 1000200331 1 on 85444 0; echo $b $k 1000200011 5 on 47794 0; echo $b $k 1000200895 5 off 99590 0
# "off values" of 3ce1: kernel off and root rounds factor 2
for t in 1 5; do for s in 0 1 7 85444; do echo $b false 1000200331 $t on $s 2; done; for s in 0 47794; do echo $b false 1000200011 $t on $s 2; done; done; done | xargs -P 6 -L1 bash -c 'one "$@"' _ | sort > $O/all.txt
for x in "$@"; do b=${x%:*}; echo "HANGS $b $(grep "^STALL $b " $O/all.txt | awk '{print $9}' | sort | uniq -c | tr -s ' \n' ' ')"; done
awk '{print $2,$4,$6,$9,$10,$11}' $O/all.txt | sort | uniq -c; echo HANGS-END
