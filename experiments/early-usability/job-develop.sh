#!/bin/bash
# threads: 99
# minutes: 2400
# quiet: 0
# T-01a2ab16-early: RULE-early-1, HEUR-70 and HEUR-71 on the 30 development files: at most 15 hours, 35 with fresh seeds. Alone on the server. Safe to queue again: what has ended is kept
export ITEM=develop MT=${MT:-/home/bench/mip-torture}; exec bash ~/T-01a2ab16-early/count-job.sh
