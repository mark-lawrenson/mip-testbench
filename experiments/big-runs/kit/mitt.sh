#!/bin/bash
# mitt.sh prep | run SHARD | clean. The Mittelmann run on b3 b4 b5 t1 b6, with nobody at hand.
# prep: builds the pinned harness, fetches the LIST of names and deals it out: names.txt, "position shard name", the same on every server. No model is fetched.
# run SHARD: waits for START and HEAD (lib.sh), then one file at a time in the order of names.txt: fetch it, check it, time the pair, delete it. So a model is on one server only, and only for its own pair.
#   out/N.jsonl is a finished file, never run again; out/N.aside one that can't be run, and why. A file that was cut off or couldn't be fetched is tried once more after the others. A file PAUSE holds the shard before the next pair.
#   Which build solves first is set by the seed and the file's name (--first-by-name), and each timing line says it.
#   claim/N is made at once and whole, by the shard before a file starts ("run") or by `give` ("given BOX MOVE"), whoever is first, so no file runs twice. give N BOX: takes the file from this shard if it hasn't started, and numbers the move: one more than the last move of that file, which hop/N holds. take N NAME FROM MOVE: adds one that another box gave, or opens it again if this shard had it before; a move that isn't newer than hop/N does nothing. Both log to moves.log. Run by rebalance.sh from the orb, which also starts a shard that has ended again.
#   out/N.who: head, both workers and harness of that file, checked before and after its pair. out/N.missing: the build that a pair without a timing line failed for. out/ended-SHARD: the shard has nothing left.
#   DRAIN holds a time, or off: from then on the shard claims no new file and ends after the one it runs. drained: "no", "soon" while that file runs, or "yes"; a "yes" frees the files that were tried here once and have no row, so that rebalance.sh can move them too. b6, which is in no line of names.txt and gets all its files by moves, doesn't run without DRAIN; it holds off, since b6 stays to the end.
#   The harness runs with --no-skips: a known bug of upstream counts against upstream alone. mitt_score.py gives the build that earned a wrong answer the limit.
#   It starts only on the decision that decide.sh writes after the sealed reading (trigger.py). Once started it goes on to its end. At the end, however it ends, no model is left here, also none in the bank.
# TEST=1: permitted files from SRC, any profile. No output line names a file.
set -uo pipefail; K=$(cd "$(dirname "$0")" && pwd); cd "$K" || exit 9; T=${TEST:-0}; say() { echo "$(date -u +%FT%TZ) $*"; }; die() { say "STOPPED: $*" | tee -a stops; exit 9; }
export PATH=$HOME/.cargo/bin:$PATH; unset MT_BUILD_PROFILE MT_CANDIDATE MT_BASELINE MT_SANITIZED MT_TRACK_GAP; SEED=20261228 HARNESS=$(cat HARNESS) HOLDOUT=$(cat HOLDOUT)
sha256sum -c --quiet SHA256 || die "a file of the kit changed"; [ -s OWNER-YES ] || die "no OWNER-YES: nothing downloads or runs"; . ./lib.sh
clean() { rm -rf one models; [ ! -d bank ] || find bank -name '*.mps*' -delete; left=$(sweep); }
# waits for decide.sh, from the orb: the run starts only on "start HEAD". On "wait", or after 3 hours without a word, the server is free again
decided() { local d k; for k in $(seq ${DECIDE_N:-540}); do d=$(cat DECISION 2>/dev/null); case $d in "start $h") return 0 ;; "") ;; *) say "the full run doesn't start: $d"; return 1 ;; esac; [ $k != 1 ] || say "waiting for the decision"; sleep 20; done; say "no decision in time: the full run doesn't start"; return 1; }
due() { local t e; t=$(cat DRAIN 2>/dev/null); [ -n "$t" ] && [ "$t" != off ] || return 1; e=$(date -u -d "$t" +%s 2>/dev/null) || { say "DRAIN can't be read: no new file"; return 0; }; [ "$(date +%s)" -ge "$e" ]; }
claim() { local r; echo "$2" > claim/.$1.$$; ln claim/.$1.$$ claim/$1 2>/dev/null; r=$?; rm -f claim/.$1.$$; return $r; }
fetch() { # position name: 0 and one/mitt-one/NAME.mps, 1 not fetched, 2 set aside
  local i=$1 n=$2 f=one/mitt-one/$2.mps p k; rm -rf one; mkdir -p one/mitt-one
  if [ "$HOLDOUT" = leave ]; then while read -r p; do [[ $n != "$p"* ]] || { echo holdout > out/$i.aside; return 2; }; done < <(grep -v '^#' mt/batteries/holdout-stems.txt | awk 'NF{print $1}'); fi
  if [ $T = 1 ]; then cp "$SRC/$n.mps" "$f" || return 1; else for k in 1 2 3; do curl -sSfL --retry 3 --max-time 1800 -o "$f.gz" "https://miplib.zib.de/WebData/instances/$n.mps.gz" 2>> log/fetch && gunzip -f "$f.gz" 2>> log/fetch && break; rm -f "$f" "$f.gz"; sleep $((k * 60)); done; [ -s "$f" ] || return 1; fi
  ! grep -q '^INDICATORS' "$f" || { echo indicators > out/$i.aside; return 2; }
  (ulimit -v ${IMPORT_KB:-50331648}; exec timeout ${IMPORT_S:-1800} mt/target/release/mip-torture import "$f") > /dev/null 2> log/import; k=$?
  case $k in 0) ;; 1|2) echo refused > out/$i.aside; return 2 ;; 124) echo import-over-1800-s > out/$i.aside; return 2 ;; *) if grep -qi 'memory allocation' log/import; then echo import-over-48-GB; else echo "import-exit-$k"; fi > out/$i.aside; return 2 ;; esac
  sha256sum < "$f" | cut -c1-64 > out/$i.sum; }
case ${1:-} in
prep) [ ! -e names.txt ] || die "prepared already"; mkdir -p log out; harness || die "harness build"
  if [ $T = 1 ]; then cp "$SRC/list" list.txt; cp "$SRC/optima.solu" . 2>/dev/null; else curl -sSfL --retry 5 -o list.txt https://miplib.zib.de/downloads/benchmark-v1.test || die "no list"; curl -sSfL --retry 5 -o optima.solu https://miplib.zib.de/downloads/miplib2017-v31.solu || say "no optima file"; fi
  sed 's/\.mps\.gz$//' list.txt | awk 'NF' | sort -u > listed; [ $T = 1 ] || [ "$(wc -l < listed)" = 240 ] || die "$(wc -l < listed) names, want 240"
  # a random order fixed by the seed, dealt in turn; t1 starts about 5.5 hours late, so it gets none of the first 24
  while read -r n; do echo "$(printf '%s %s' $SEED "$n" | sha256sum | cut -c1-64) $n"; done < listed | sort | awk '{i=NR-1; s=(i<24)?i%3:(i-24)%4; split("b3 b4 b5 t1",a," "); print NR, a[s+1], $2}' > names.tmp; mv names.tmp names.txt
  say "prepared: $(wc -l < names.txt) names, names.txt sha256 $(sha256sum < names.txt | cut -c1-64)" ;;
run) s=$2; [ -s names.txt ] || die "prep has not run"; [ $s != b6 ] || [ -s DRAIN ] || die "b6 has no DRAIN"; mkdir -p out log bank; exec 9> run.lock; flock -n 9 || die "it runs already"; trap clean EXIT; trap 'exit 9' TERM INT HUP
  ready || die "START or READY"; decided || exit 0; [ ! -e HEAD-RUN ] || [ "$(cat HEAD-RUN)" = $h ] || die "HEAD was another one when this shard began"; echo $h > HEAD-RUN; clean_harness || die "the harness checkout changed"; say "start, shard $s, head ${h:0:9}, $(awk -v s=$s '$2==s' names.txt | wc -l) files, load $(cut -d' ' -f1 /proc/loadavg)"
  mkdir -p claim; touch extra.txt; rm -f out/ended-$s; touch out/began-$s; clean; who="$R harness $HARNESS"
  # the next file: own ones in their order, then those taken over; one that failed is tried once more after the others
  next() { local t i n c; for t in 0 1; do while read -r i n; do [ ! -e out/$i.jsonl ] && [ ! -e out/$i.aside ] && [ "$(cat claim/$i.pass 2>/dev/null || echo 0)" = $t ] || continue; c=$(cat claim/$i 2>/dev/null); [ "$c" = run ] || { [ -z "$c" ] && claim $i run; } || continue; echo $((t + 1)) > claim/$i.pass; echo "$i $n $((t + 1))"; return; done < <(awk -v s=$s '$2==s {print $1, $3}' names.txt; awk '{print $1, $3}' extra.txt); done; return 1; }
  while while [ -e PAUSE ]; do sleep 30; done; ! due && read -r i n pass < <(next); do o=out/$i.jsonl
    same || die "workers or profiles differ from READY"; fetch $i "$n"; case $? in 1) echo "not fetched" > out/$i.missing; say "file $i NOT FETCHED, pass $pass" | tee -a stops; continue ;; 2) say "file $i set aside: $(cat out/$i.aside)"; continue ;; esac
    (cd mt && MT_CORPUS=$K/one target/release/mip-torture bench "$K/mitt.toml" --seed $SEED --jobs 1 --first-by-name --no-skips --bank "$K/bank" --look "Mittelmann-method run of head ${h:0:9}, file $i of $(wc -l < ../names.txt), experiments/README.md. $(head -1 ../OWNER-YES)") > $o.tmp 2> log/$i.err < /dev/null; rc=$?
    same || die "a worker changed during file $i"
    if [ "$(grep -c '"event":"timing"' $o.tmp)" = 1 ]; then echo "$who" > out/$i.who; rm -f out/$i.missing; mv $o.tmp $o; say "file $i done, rc $rc, $(grep -o '"first":"[a-z]*' $o | cut -d'"' -f4) first"; else mv $o.tmp log/$i.broken.$pass; case $(grep -oE '(cannot (run|start)|^mip-torture:) (baseline|candidate)-t8|(baseline|candidate)-t8 died' log/$i.err | grep -oE 'baseline|candidate' | sort -u | tr '\n' ' ') in "baseline ") b=upstream ;; "candidate ") b=ours ;; "baseline candidate ") b=both ;; *) b="no build named" ;; esac; echo "$b, exit $rc" > out/$i.missing; say "file $i has NO TIMING LINE because of: $b, rc $rc, pass $pass" | tee -a stops; fi; done
  ! due || say "drained: no new file from $(cat DRAIN) on"; clean; date -u +%FT%TZ > out/ended-$s; say "shard ended: $(ls out/*.jsonl 2>/dev/null | wc -l) files timed, $(ls out/*.aside 2>/dev/null | wc -l) set aside, $(find . -path ./mt -prune -o -name '*.mps*' -print | wc -l) models left, and $left in /dev/shm" ;;
clean) clean ;;
give) i=$2; mkdir -p claim hop; k=$(($(cat hop/$i 2>/dev/null || echo 0) + 1)); claim $i "given $3 $k" || [ "$(cat claim/$i)" = "given $3 $k" ] || exit 1; echo "$(date -u +%FT%TZ) gave $i to $3, move $k" >> moves.log; echo "$k $(awk -v i=$i '$1==i {print $3}' names.txt)" ;;
given) grep -s '^given ' claim/[0-9]* /dev/null | sed -nE 's/^claim.([0-9]+):given ([a-z0-9]+) ([0-9]+)$/\1 \2 \3/p' | while read -r i b k; do echo "$i $b $k $(awk -v i=$i '$1==i {print $3}' names.txt)"; done; true ;; # what this shard gave, to whom, and the number of the move
take) mkdir -p claim hop; [ "$5" -gt "$(cat hop/$2 2>/dev/null || echo 0)" ] || exit 0 # an old move, taken before
  if [ "$(cat claim/$2 2>/dev/null)" != run ]; then grep -qs "^$2 " extra.txt || echo "$2 $4 $3" >> extra.txt; rm -f claim/$2.pass; rm -f claim/$2; fi; echo $5 > hop/$2; echo "$(date -u +%FT%TZ) took $2 from $4, move $5" >> moves.log ;;
drained) due || { echo no; exit 0; }; exec 9> run.lock; flock -n 9 || { echo soon; exit 0; }; for f in claim/[0-9]*; do i=${f#claim/}; [[ $i =~ ^[0-9]+$ ]] && [ "$(cat $f)" = run ] && [ ! -e out/$i.jsonl ] && [ ! -e out/$i.aside ] || continue; rm -f $f.pass $f; echo "$(date -u +%FT%TZ) freed $i, no row here" >> moves.log; done; echo yes ;;
left) { awk '{print $1}' extra.txt 2>/dev/null; awk -v s=$2 '$2==s {print $1}' names.txt; } | awk '!seen[$1]++' | while read -r i; do [ -e claim/$i ] || echo $i; done; true ;;
*) die "prep, run or clean?" ;; esac
