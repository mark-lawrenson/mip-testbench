#!/bin/bash
# seal.sh on [b6] | off | keys | copy | state: from the orb, for b3, b4 and b5, and b6 if it times the guards. Order: on (as soon as the box line is met, before the jobs are queued), keys, copy (both just before 04:00Z).
# on: writes SPLIT on all four boxes, or on none; with b6 on b6 too. SPLIT holds the name of the server that times the guards, b6 or t1: only with it does a job run its round of the sealed run. off: takes it away. split.sh on each box deletes the files when it ends and then puts the keys back.
# b6 gets no sealed file. Its keys go like those of b3 to b5, and come back when its guards have ended.
# keys: keeps only the coordinator's key and this orb's own in bench's authorized_keys (the old file beside it), and ends every other login. root's file isn't touched.
# copy: the corpora from t1, the 40 sealed files among them, into sealed/corpus, mode 700, with the sha256 of each checked against t1. Nothing is stored in the orb. Refuses a box whose keys are still there.
set -uo pipefail; cd "$(dirname "$0")"; P=T-01a2a1cf-e2cb/sealed; L=seal.log; me=$(cut -d' ' -f2 ~/.ssh/*.pub | head -1); [ -n "$me" ] || exit 9; note() { echo "$(date -u +%FT%TZ) $*" | tee -a $L; }
g6() { local s; s=$(timeout 30 ssh -n t1 "cat $P/SPLIT 2>/dev/null; true") || return 1; [ "$s" != b6 ] || echo b6; }
case ${1:-} in
on) g=${2:-t1}; [[ $g = t1 || $g = b6 ]] || { echo "on, or on b6"; exit 9; }; X="t1 b3 b4 b5"; [ $g = t1 ] || X="$X b6"
  for x in $X; do timeout 30 ssh -n $x "cd $P && [ ! -e STARTED ] && sha256sum -c --quiet SHA256 && . ./lib.sh && HARNESS=\$(cat HARNESS) && clean_harness && [ -s READY ] && [ -s ../mitt/box.jsonl ]" || { note "$x: not ready, SPLIT written nowhere"; exit 1; }; done
  for x in $X; do timeout 30 ssh -n $x "echo $g > $P/SPLIT" || { note "$x: SPLIT NOT WRITTEN, taking it back"; exec bash ./seal.sh off; }; done; note "SPLIT on $X, guards on $g"; exit 0 ;;
off) r=0; for x in $(cat boxes); do timeout 30 ssh -n $x "rm -f $P/SPLIT" || { note "$x: SPLIT NOT REMOVED"; r=1; }; done; note "SPLIT off, $r"; exit $r ;;
keys|copy|state) ;; *) echo "on, off, keys, copy or state?"; exit 9 ;; esac
X="b3 b4 b5"; [ $1 = copy ] || { g=$(g6) || { note "t1 can't be read, so nobody knows whether b6 has a part: nothing done"; exit 1; }; X="$X $g"; }; for x in ${BOXES:-$X}; do case $1 in
keys) timeout 60 ssh $x "set -e; cd ~/.ssh; [ ! -e authorized_keys.sealed-460 ] || { echo already; exit 0; }; [ \$(grep -cF '$me' authorized_keys) -ge 1 ] && [ \$(grep -c 'highs-coord\$' authorized_keys) -ge 1 ] || { echo 'my key or the coordinator key is missing'; exit 1; }
  { grep -F '$me' authorized_keys | head -1; grep 'highs-coord\$' authorized_keys; } > new-460; chmod 600 new-460; cp -p authorized_keys authorized_keys.sealed-460; mv new-460 authorized_keys; n=0; for s in \$(loginctl list-sessions --no-legend | awk '\$3==\"bench\" {print \$1}'); do [ \$s = \"\$XDG_SESSION_ID\" ] || [ \"\$(loginctl show-session \$s -p Service --value)\" != sshd ] || { sudo -n loginctl terminate-session \$s; n=\$((n + 1)); }; done; echo \"keys \$(wc -l < authorized_keys.sealed-460) to \$(wc -l < authorized_keys), \$n logins ended\"" | sed "s/^/$x: /" | while read -r l; do note "$l"; done ;;
copy) timeout 30 ssh -n $x "[ -e ~/.ssh/authorized_keys.sealed-460 ] && cd $P && rm -rf corpus && mkdir -m 700 corpus && [ ! -e STARTED ]" || { note "$x: NOT READY for the copy"; continue; }
  ssh -n t1 'cd ~/.local/share/mip-torture/corpus && tar -cf - *.mps *.cert.json long/*.mps long-wide/*.mps' | ssh $x "umask 077; tar -xf - -C $P/corpus && chmod 700 $P/corpus"
  ssh -n t1 'cd ~/.local/share/mip-torture/corpus && sha256sum *.mps long/*.mps long-wide/*.mps' | ssh $x "umask 077; cat > $P/SEALED.sha256; cd $P/corpus && sha256sum -c --quiet ../SEALED.sha256 && echo \"\$(ls long-wide/*.mps | wc -l) sealed files, sums equal to t1's, list \$(grep long-wide ../SEALED.sha256 | sha256sum | cut -c1-16), mode \$(stat -c %a .)\"" | while read -r l; do note "$x: $l"; done ;;
state) timeout 20 ssh -n $x "cd $P; ls corpus/long-wide 2>/dev/null | wc -l; wc -l < ~/.ssh/authorized_keys; ls ~/.ssh/authorized_keys.sealed-460 2>/dev/null; cat deletions.log 2>/dev/null; ps -u bench -o args= | grep -vE 'bulkq|sshd|systemd|sd-pam|dbus|^ps|^bash -c' | cut -c1-80 | head" | sed "s/^/$x: /" ;;
esac; done
