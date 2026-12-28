#!/usr/bin/env bash
# fetch.sh   gets the files of the develop list, without the one that an earlier team was read on, into new/. Each name goes through `permitted` first, and the sha256 of each archive is the one of the list
set -uo pipefail; . "$(dirname "$0")/common.sh"; mkdir -p new; D=develop.list; grep -v "^neos-5079731-flyers " mt/experiments/dev-draw/develop.txt > $D   # ADDENDUM-1.md
[ "$(wc -l < $D)" = 29 ] || { say "not the list of 29"; exit 9; }; cut -d" " -f1 $D > develop.names
mt/target/release/mip-torture permitted < develop.names | sort > permitted.names; sort develop.names | cmp - permitted.names || { say "a name isn't permitted"; exit 9; }
while read -r f h; do [ -s new/$f.mps ] && continue
  curl -sSfL --retry 5 -o new/$f.gz "https://miplib.zib.de/WebData/instances/$f.mps.gz" && [ "$(sha256sum < new/$f.gz | cut -d' ' -f1)" = "$h" ] || { say "$f isn't the file of the list"; exit 9; }
  gzip -dc new/$f.gz > new/$f.part && mv new/$f.part new/$f.mps && rm new/$f.gz || exit 9; done < $D
say "$(ls new/*.mps | wc -l) files"
