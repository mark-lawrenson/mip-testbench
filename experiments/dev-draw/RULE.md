# New development files: 30 to develop on, 30 held back

Ordered by the coordinator on 28 December 2026. 195 of the 460 ledger rows since 22 December name the same 16 to 19
long files, so gains are being fitted to them.

## Which file is for what

- `develop.txt`: 30 files. Profile, tune and count on them as on any development file.
- `held-back.txt`: 30 files. **They are read for one thing: how much of a gain found elsewhere carries over to them.**
  Nobody profiles, traces or tunes on them, or picks between variants by them. A repair of a wrong answer or a hang is
  the exception that AGENTS.md makes for every file kept for checking.
- **In both lists the first 20 files are ones that MIPLIB calls easy: an ordinary solver has solved them, within about an
  hour. They can be read by solve time.** The last 10 are open or hard. They are read by the gap or by a count to a fixed point, and a line that uses them names
  that reading.
- No other record names a held-back file: no ledger row, catalog entry, log or report. Give the count and the ratio.
  Only the draw's own input names them, among all the files that could be drawn.
- A job that must not touch them starts with `toolchain/preflight.sh --models LIST --reserved experiments/dev-draw/held-back.txt`.
- A line in either list is a name and the sha256 of the archive at `https://miplib.zib.de/WebData/instances/NAME.mps.gz`.

## How the draw works

`draw.py` makes it, and this file and the scripts were committed before the filter solved anything. The seed is the
commit hash of the build that filters, `ed9be652504e49a33009903def85848cb95e6ada`, read as a number.

1. **Which files can be drawn.** `collection.tsv` has MIPLIB's own table of the 2017 collection, with only the files that
   `mip-torture permitted` prints. Every file of `banned.txt`, `holdout-stems.txt` and `long-wide.txt` was taken out,
   and `draw.py` refuses a table that has one. Of the rest, a file can be drawn if no development set installs it and it
   has at most 5,000,000 nonzeros.
2. **The share: 40 easy files, and 20 that are open or hard.** Each list gets 20 and 10.
3. **Energy models, 8 of the 60.** Ten files are models of power or natural gas: unit commitment, dispatch, upkeep of
   hydropower generators, and gas supply. Their five families come in a drawn order, and each gives up to two files
   until there are eight. Each counts as easy, or as open or hard, by its status. If fewer pass the filter, other files
   take their places.
4. **The other files.** Those that at most two ledger rows name and that are on no closed list a registered count was
   read on, at `ee54609`, in a drawn order. One of each MIPLIB group is taken. If that leaves a share short, a group
   gives a second one, to the list that has the first. Energy models are too few for this rule, so some of them are on
   such lists.
5. **The filter.** Each file in turn is solved once by `ed9be6525` with 8 threads, seed 0 and zero gaps. It passes if
   HiGHS doesn't end within 60 s. One that ends, or that HiGHS can't read, is passed over. A file whose share is full
   isn't solved. The filter stops when 60 have passed.
6. **The halves.** The easy files that pass go to the two lists by turns, in the drawn order, and so do the open and hard
   ones. An energy family goes whole to the list that has fewer energy files. So no MIPLIB group is in both lists.
7. **17 files are never held back** (added on 28 December, before the filter solved anything). `draw-touched.txt` names
   them: sha256 `533da1fc643fa7ac696bfdf9a9a4b84911fe5f30acec43b511ca986e516178ba`, copied from b1
   `~/T-01a2ab25/bigtree/draw-touched.txt`. [T-01a2ab25](https://ampcode.com/threads/T-01a2ab25-e7f3-727c-ac72-047f6c1739c9)
   solved them with `ed9be6525` at seed 11, and part of them at seed 12, and read the counts of each file. The
   [proof-tree study](https://ampcode.com/threads/T-01a29ff3-acd2-731f-8d6d-37bbc04b3d64) of 23 December had solved them
   too. If one would go to `held-back.txt`, it is passed over for the next file in the drawn order for that list and
   share, as one that the filter passes over is. It may go to `develop.txt`. The seed and the drawn order are unchanged.

`filter.jsonl` has the filter's row for every file it solved, except those held back. `draw.py HARNESS check` says
whether the two lists are what the draw gives.

## What the lists can't show

- The filter is one solve a file on a shared server. A file that takes about 60 s could have gone either way.
- "Easy" is said of the best solvers, not of HiGHS. Some of the 40 may run to any limit used here.
- "New" means on no list of a development set and mostly unnamed in the ledger, not never solved: the screen of
  20 December 2026 solved 440 files that MIPLIB calls easy, and some of these are among them.
