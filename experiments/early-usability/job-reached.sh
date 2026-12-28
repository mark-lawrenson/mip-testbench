#!/bin/bash
# threads: 99
# minutes: 2160
# quiet: 0
# T-01a2ab16-early: RULE-early-1, HEUR-71 on up to 40 files where the user waits over 5 s: at most 14.5 hours, 28 with fresh seeds. Alone on the server. Safe to queue again: what has ended is kept
export ITEM=reached MT=${MT:-/home/bench/mip-torture}; exec bash ~/T-01a2ab16-early/count-job.sh
