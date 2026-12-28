# New development files: 30 to develop on, and none left to hold back

Ordered by the coordinator on 28 December 2026. 195 of the 460 ledger rows since 22 December name the same 16 to 19
long files, so gains are being fitted to them. He asked for 60 files, half of them held back.

**The held-back half can't come from the MIPLIB 2017 collection.** By his ruling of the same day, a file counts as
read when any thread has solved it. Of the 322 files that this draw could take, 303 have been solved. The filter asked
`ed9be6525` about the other 19, and it can't read any of them: most have an `INDICATORS` section, which its MPS reader
doesn't take. So `held-back.txt` is empty. Held-back files come from outside MIPLIB instead, under [a rule of their
own](../held-draw/RULE.md).

## Which file is for what

- `develop.txt`: 30 files. Profile, tune and count on them as on any development file.
- `held-back.txt`: what is left to hold back, at most 30 files, and its first line gives the count. It isn't filled up
  with files that have been read. **Held-back files are read for one thing: how much of a gain found elsewhere carries
  over to them.** Nobody profiles, traces or tunes on them, or picks between variants by them. A repair of a wrong
  answer or a hang is the exception that AGENTS.md makes for every file kept for checking.
- **The first 20 files of `develop.txt` are ones that MIPLIB calls easy: an ordinary solver has solved them, within
  about an hour. They can be read by solve time.** The last 10 are open or hard. They are read by the gap or by a
  count to a fixed point, and a line that uses them names that reading.
- No other record names a held-back file: no ledger row, catalog entry, log or report. Give the count and the ratio.
  Only the draw's own input names them, among all the files that could be drawn.
- A job that must not touch them starts with `toolchain/preflight.sh --models LIST --reserved
  experiments/dev-draw/held-back.txt`.
- A line in either list is a name and the sha256 of the archive at
  `https://miplib.zib.de/WebData/instances/NAME.mps.gz`.

## How the draw works

`draw.py` makes it. This file and the scripts were first committed before the filter solved anything, and item 7 says
what changed since. The seed is the commit hash of the build that filters, `ed9be652504e49a33009903def85848cb95e6ada`,
read as a number.

1. **Which files can be drawn.** `collection.tsv` has MIPLIB's own table of the 2017 collection, with only the files
   that `mip-torture permitted` prints. Every file of `banned.txt`, `holdout-stems.txt` and `long-wide.txt` was taken
   out, and `draw.py` refuses a table that has one. Of the rest, a file can be drawn if no development set installs it
   and it has at most 5,000,000 nonzeros.
2. **The share: at most 20 easy files, and 10 that are open or hard, in each list.**
3. **Energy models, 8 files.** Ten files are models of power or natural gas: unit commitment, dispatch, upkeep of
   hydropower generators, and gas supply. Their five families come in a drawn order, and each gives up to two files
   until there are eight. Each counts as easy, or as open or hard, by its status. If fewer pass the filter, other
   files take their places.
4. **The other files.** Those that at most two ledger rows name and that are on no closed list a registered count was
   read on, at `ee54609`, in a drawn order. One of each MIPLIB group is taken. If that leaves a share short, a group
   gives a second one, to the list that has the first. Energy models are too few for this rule, so some of them are on
   such lists.
5. **The filter.** Each file in turn is solved once by `ed9be6525` with 8 threads, seed 0 and zero gaps. It passes if
   HiGHS doesn't end within 60 s. One that ends, or that HiGHS can't read, is passed over. A file whose share is full
   isn't solved. The filter stops when `develop.txt` is full and no file is left that could be held back.
6. **The halves.** The easy files that pass go to the two lists by turns, in the drawn order, and so do the open and
   hard ones. An energy family goes whole to the list that has fewer energy files. So no MIPLIB group is in both
   lists. A solved file (item 7) can only go to `develop.txt`, and so can its whole family if it is an energy model.
7. **A solved file is never held back.** `draw-touched.txt` names the 303 of them: sha256
   `7a52285baa1fe26b1e5d028a0aa8fef1f8ad81e5c19fd861eeb98c69982abe36`. A file is on it if, before this draw, a thread
   ran HiGHS or SCIP on it, to the end or to a limit, or if the screen of 20 December solved it. A run that only did
   presolve doesn't count unless presolve ended the solve. The list comes from the solve logs and result rows on b1,
   b2, c1 and c2 and from that screen's records. It holds the 17 files of
   [T-01a2ab25](https://ampcode.com/threads/T-01a2ab25-e7f3-727c-ac72-047f6c1739c9) that were named first. That
   thread's full list, 484 names with 228 of the 322, came after the filter had ended, and so did its list of 177
   names it had solved without reading the results of each, 36 of the 322. Both add nothing: the 303 have every one of
   them (b1 `~/T-01a2ab25/bigtree/draw-touched-all.txt`, sha256
   `69d22b82f3bdc398dab1b9d086db8ad0c5e7a4e4fbcca47a6d63ff26a183572c`, and `draw-solved-only.txt`, sha256
   `93562d612fd3acf8915be0c93e7569e43f9c0b4331adca5f66c56b58016f617b`). b3 to b6, t1 and the threads' own orbs weren't
   searched. Solves there could only shorten the list of 19.

Item 7 first named only the 17 files. The wider ruling came before the filter started, and the list of 303 was finished
when the filter had solved three energy models. It rests on other threads' records alone, and the seed and the drawn
order never changed.

`filter.jsonl` has the filter's row for every file it solved, except any that are held back. `draw.py HARNESS check` says
whether the two lists are what the draw gives.

## What the filter found

It ran on 28 December 2026 on c2 and was asked about 65 files. 30 didn't end within 60 s and are `develop.txt`: 20
easy files, 7 open and 3 hard ones, with all 8 energy files among them. 14 ended, one of them after 59.4 s. HiGHS
could not read 21: the 19 unsolved files and two solved ones.

## What the lists can't show

- The filter is one solve a file on a shared server. A file that takes about 60 s could have gone either way.
- "Easy" is said of the best solvers, not of HiGHS. Some of the 20 may run to any limit used here.
- "New" means on no list of a development set and mostly unnamed in the ledger, not never solved. Every file of
  `develop.txt` has been solved by some thread before.
