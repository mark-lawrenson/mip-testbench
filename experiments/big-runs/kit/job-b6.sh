#!/bin/bash
# threads: 999
# minutes: 5760
# quiet: 0
# T-01a2a1cf-e2cb: the big runs on b6, from Monday 28 December 04:00Z, approved by the owner. NOTHING ELSE runs here meanwhile. Safe to start again: a second start of the sealed part refuses itself.
# With the file SPLIT (seal.sh on b6, after b6 met the box line): the three guards of the sealed run, which open no sealed file; there is none here. Then the Mittelmann shard b6, if the sealed reading starts it (decide.sh, from the orb); if not, the job ends and the server is free. From the time in mitt/DRAIN on it claims no new file.
S=~/T-01a2a1cf-e2cb/sealed
[ -e $S/SPLIT ] || [ -s $S/../mitt/DECISION ] || { echo "no split and no decision yet: the server is free"; exit 0; }
[ ! -e $S/SPLIT ] || bash $S/split.sh run guards
exec bash ~/T-01a2a1cf-e2cb/mitt/mitt.sh run b6
