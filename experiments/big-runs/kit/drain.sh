#!/bin/bash
# drain.sh BOX TIME|off: from the orb. From TIME (such as 2026-12-29T16:00:00Z) the Mittelmann shard on BOX claims no new file; what runs then finishes, and the next rebalance.sh moves the rest to the others. Can be set later or taken away during the run. Logged here and there.
set -euo pipefail; x=$1 t=$2; [ "$t" = off ] || { [[ "$t" =~ ^20[0-9-]{8}T[0-9:]{8}Z$ ]] && date -u -d "$t" > /dev/null; } || { echo "a time such as 2026-12-29T16:00:00Z, or off"; exit 1; }
timeout 30 ssh -n $x "cd T-01a2a1cf-e2cb/${MITT:-mitt}${DIRS:+-$x} && echo $t > DRAIN.part && mv DRAIN.part DRAIN && echo \"\$(date -u +%FT%TZ) drain set to $t\" >> moves.log && echo $x: \$(cat DRAIN)" | tee -a "$(dirname "$0")/drain.log"
