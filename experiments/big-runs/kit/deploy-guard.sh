#!/bin/bash
# deploy-guard.sh [BOX...]: from the orb, once the coordinator has pushed. The install of the kit, a step of its own: puts the files on each box, builds the harness in mitt and sealed (nice, 2 threads), checks both against SHA256 and logs every hash in install.log here and there. Not beside a timed job. Runs no solve, fetches no model; names.txt stays.
# COPY=1: only copies the files (b5 while it times something; its own job 370-t-460-guard-b5 builds)
set -euo pipefail; cd "$(dirname "$0")"; P=T-01a2a1cf-e2cb; sha256sum -c --quiet KIT.sha256
[ "$(git bundle list-heads guard.bundle | cut -d' ' -f1)" = "$(cat HARNESS)" ] || { echo "guard.bundle doesn't end in HARNESS"; exit 1; }
for x in ${*:-$(cat boxes)}; do ssh -n $x "cd $P && mkdir -p sealed mitt && [ ! -e sealed/STARTED ] && [ ! -e mitt/HEAD-RUN ]" || { echo "$x: a run has started there, nothing installed"; exit 1; }
  scp -q mitt.sh lib.sh mitt.toml HARNESS guard.bundle HOLDOUT OWNER-YES START mitt_score.py box-check.sh $x:$P/mitt/; scp -q SHA256.mitt $x:$P/mitt/SHA256; scp -q job-$x.sh $x:$P/mitt/job.sh
  scp -q sealed.sh split.sh standin.py lib.sh trigger.py HARNESS guard.bundle START interim.py $x:$P/sealed/; scp -q SHA256.sealed $x:$P/sealed/SHA256
  # b6 needs a drain time, or off, which drain.sh can change
  [ $x != b6 ] || { scp -q DRAIN $x:$P/mitt/DRAIN.new; ssh -n $x "cd $P/mitt && { [ -s DRAIN ] || cp DRAIN.new DRAIN; rm DRAIN.new; echo b6: drain \$(cat DRAIN); }"; }
  [ "${COPY:-}" != 1 ] || { echo "$x: files copied"; continue; }
  for d in mitt sealed; do ssh -n $x "cd $P/$d && export PATH=\$HOME/.cargo/bin:\$PATH CARGO_BUILD_JOBS=2 HARNESS=\$(cat HARNESS) && nice bash -c '. ./lib.sh; harness' && . ./lib.sh && clean_harness && sha256sum -c --quiet SHA256 && systemd-run --user --scope -q -p MemoryMax=\${MT_GUARD}M -- true && { echo \"== \$(date -u +%FT%TZ) $x $d installed, harness \$(git -C mt rev-parse HEAD), binary \$(sha256sum < mt/target/release/mip-torture | cut -c1-16)\$([ ! -e names.txt ] || echo , names \$(sha256sum < names.txt | cut -c1-8))\"; cat SHA256; } | tee -a install.log" | tee -a install.log | grep '^=='; done; done
