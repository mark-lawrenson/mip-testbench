#!/bin/bash
# finish.sh FOLDER [NAME]: packs the kit of RULE-early-1. FOLDER has experiments/dev-draw with develop.txt and collection.tsv, experiments/held-draw/files.txt, the pool that the held-back files come from, and batteries/. Prints no name of that pool. The tarball goes to b1 ~/handout/NAME.tar (980-early-kit)
set -eu -o pipefail; S=$(realpath "$1"); N=${2:-980-early-kit}; cd "$(dirname "$(readlink -f "$0")")"; K=T-01a2ab16-early; B="ssh -o BatchMode=yes b1"
python3 -I prepare.py "$S"; cp "$S/experiments/held-draw/files.txt" reserved.txt; [ "$(grep -c . reserved.txt)" -ge 30 ]
bash /home/user/workspace/repo/toolchain/preflight.sh --reserved reserved.txt --models order.files --models develop.files > /tmp/pf.txt 2>&1 || { echo "PREFLIGHT: $(grep -c 'is reserved' /tmp/pf.txt) reserved, $(grep -c 'no run may use' /tmp/pf.txt) not permitted"; exit 9; }; echo "preflight ok"
sort -u develop.files order.files > /tmp/all.files; scp -q -o BatchMode=yes /tmp/all.files b1:/tmp/980-all.files
$B "rm -rf ~/pack980 && mkdir -p ~/pack980/$K/models ~/pack980/$K/bin && cd ~/pack980/$K && cp -p ~/$K/bin/trace2-* bin/ && for f in \$(cat /tmp/980-all.files); do cp ~/T-01a29aa5-7fa1/scan/mps/\$f.mps.gz models/ || { echo MISSING \$f; exit 9; }; done; sha256sum bin/* > BINARIES; cd models && sha256sum *.gz > ../models.sums"
scp -q -o BatchMode=yes b1:pack980/$K/models.sums b1:pack980/$K/BINARIES .; bash SUMS.sh
scp -q -o BatchMode=yes $(awk '{print $2}' SHA256SUMS) SHA256SUMS b1:pack980/$K/
$B "cd ~/pack980 && tar cf ~/handout/$N.tar $K && cd ~/handout && sha256sum $N.tar | tee $N.tar.sha256; ls -la $N.tar; rm -rf /tmp/k980 ~/pack980; mkdir /tmp/k980 && tar xf $N.tar -C /tmp/k980 && for i in reached develop; do HOME=/tmp/k980 MT=/home/bench/T-01a2ab16/mt CHECK=1 ITEM=\$i bash /tmp/k980/$K/count-job.sh; done; rm -rf /tmp/k980"
echo "KIT DONE $N"
