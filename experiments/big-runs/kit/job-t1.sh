#!/bin/bash
# threads: 999
# minutes: 5760
# quiet: 0
# T-01a2a1cf-e2cb: the big runs on t1, from Monday 28 December 04:00Z, approved by the owner. NOTHING ELSE runs here meanwhile. Safe to start again: a second start of the sealed part refuses itself.
# With the file SPLIT (seal.sh on, after the box line was met): round 1 of the sealed run. Then the Mittelmann shard t1, if the sealed reading starts it (decide.sh, from the orb); if not, the job ends and the server is free.
S=~/T-01a2a1cf-e2cb/sealed
if [ -e $S/SPLIT ]; then bash $S/split.sh run 1 && bash $S/split.sh draw; else bash $S/sealed.sh run; fi
exec bash ~/T-01a2a1cf-e2cb/mitt/mitt.sh run t1
