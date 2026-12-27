# Second addendum to the lines of the two big runs

Thread T-01a2a1cf-e2cb, 27 December 2026, before either run and before any row of either was seen. It holds the split over several servers, the owner's new trigger, the fifth server b6, and the rulings of the coordinator T-01a29a57 on the review by T-01a2ab25. Where it differs from `LINE-big-runs.md` or `ADD-guard.md`, this file counts. The files, the seeds, the limits and the lines of the sealed verdict stay as registered.

By sha256:
- harness commit `9692eaeefa0ffd7627c7b4397196d579459b5841`, the one of the guard addendum and four commits
- `trigger.py` `0f8c4126445888a3be045afe0e904fb142e51010c120cf1e54a26f6046a0e786`
- `mitt_score.py` `9fba78598bebb3be655f811cca6cc84d7d462871c37df594a3d0f23aac958892`
- `mitt.sh` `7093e875ad3b188cb0901e121810bbc3ae1beed74cb1e45f3ca1629ada4a2a10`
- `split.sh` `34e44e40e6c750ac905c1996dfdc75d7edf72757b3fdc5b548b197701e0e6079`
- `lib.sh` `837056a3316b0a57d3163e2aac9dfdc8d277cfd64bfb31f6f1989429d5f57855`
- `sealed.sh` `6341c81e77f944341fd88bdfabf1100cd0edc3c54b58e0bd512f01d128f1150b`
- `boxcheck.py` `f578181903c55d9e8bb5817eca99fc8804f39642512790bea4399e52f9f4c8fe`
- `box-check.sh` `e0cc125fbb6af1e37eefe527d413f9e72f9f4e766614092c6332b4af462a4b80`
- `rebalance.sh` `15be6a4bc2ccdd5d334df3ebadb382b79ee4db6b56e598d105ba900788f13202`
- `decide.sh` `9b8043168f93ed87ca165f97859f79f28915524ce3303b3a1a44542512118d27`
- `name-head.sh` `91c9686550334c32b6d412ba98a8ad380e4b362a81efa4f407ba7c12394da5e9`
- `read-split.sh` `d54ac38da94cb4084c2e43b2006d571a2c65fd9c2c9f71c36fd1efc86d00a0a3`
- `read-all.sh` `05d9a1fc23b27686ac7e7254d722bf11d2372167dd7e9c70362fccfac8385449`
- `seal.sh` `89486701d50ace9468a9715b3d311241e50d6e57b1ba27492801ed85d84a1cc1`
- `drain.sh` `e7ca98cec6f111015d2044627fa61ed284cb2616492b6301aadc9a0a7a4d603a`
- `provisional.sh` `17659b286757f4b55f4e6a771f10aab2bc75e746264a7fd0c93b53b03a8e8ad2`
- `mitt.toml` stays `e1b0e80dad314f2a1a1d08ae2c34365b3afd80e6e054b319c535642d3e69cfa7`

## When the Mittelmann-method run starts
The sealed run starts on Monday as soon as the coordinator has named the head, which needs every check of the head met. It was set for 04:00Z, with the head named by 03:30Z, then for not before 01:15Z; both moves were made before any reading, so that a head whose checks are all met doesn't wait. Nothing else about the run changes. The Mittelmann-method run starts by itself only if both hold:
- the ratio on `long-wide-t8` in the sealed run is below 0.25;
- the frozen head has at least one tail item that is active at default options: the conflict cap or the queue change of T-01a2a9fa-13ac, the early-search pair of T-01a2ab16, STR-14, or TREE-61. A file `TAIL`, written when the head is named, gives the commit of each and says whether it is `on` or `off` at default options. Only `on` counts. A commit that isn't in the head is refused.

`trigger.py` reads this and prints "start" or "wait". No ratio also means "wait", and so does a failed answer of either build on a sealed file: it counts as ten limits, so a wrong answer of upstream would lower our ratio. It prints whether the sealed verdict is held and whether `looser` is empty, and neither changes the start. If the run starts, its score is the result. If not, it waits, and all servers go back to other work after the sealed run. The next go is then the coordinator's, with the Space, at a projection of 0.20 or better. This replaces the 0.20 trigger, the band up to 0.23 and the label "trigger not met". The run no longer goes on whatever the sealed run reads.

## The sealed run on t1, b3, b4 and b5, with the guards on b6
- **What changes:** `speedup wide --rounds 4` has four rounds of the same 40 files. Each server times one whole round, both builds of a pair on the same server: t1 round 1, b3 round 2, b4 round 3, b5 round 4. The seed and so every text are those of a run on one server.
- **Guards:** one server times the three guards, and they decide for all. That is b6 if it met the box line, and then t1 starts round 1 at once, like the others. Otherwise it is t1, before its own round. The name is written into the file `SPLIT` on every server before the run. If a guard fails, there is no reading, and no round is read. The rounds that were running have then opened the sealed files, which a run on one server would not have done: all four with the guards on b6, three with the guards on t1.
- **No sealed file on b6:** the guards read none, and b6 never gets a copy. The script stops if it finds one there.
- **Reading:** once, after all four rounds have ended. The harness reads the parts as one run, by the registered rules, and refuses parts that are missing, doubled or from other workers. After its own round t1 also draws all four rounds alone, with a stand-in that solves nothing. The hash of each text drawn there must equal the one that was timed, in the same place. Otherwise there is no reading. The log has the hashes by server.
- **Looks:** the four parts are one look. `looks.jsonl` gets a line for each part, and t1's redraw, which solves nothing, adds lines that say so.
- **Box line, before any sealed file is copied:** after the 23:00Z cut, `bench long-bench-t8 --seed 20261227 --jobs 1`, the 19 permitted long files once, on all five servers with the kernel-on head at the cut and upstream 1.16.1 (head at the cut, by coordinator ruling 27 Dec 22:06Z, before any reading; the line said "the final kernel-on head". The check compares the servers on the same workers, so the final head may be a later one). For each server take the geometric mean of our time over upstream's, on the pairs that t1 solved with at least one build and where its longer time is 1 second or more. The line is met if b3, b4 and b5 are each within 2% of t1's ratio, the texts are the same, no answer fails, and there are at least 8 such pairs. The first reading counts. If it is missed, t1 makes the whole sealed run alone. b6 is read by the same rule, but only for itself: if it misses, it has no part in the sealed run, t1 times the guards, and b6 only gets a share of the Mittelmann-method run.
- **Sealed copies:** they go to b3, b4 and b5 just before the start, into a directory that only the user of the run can read. Every key but the coordinator's and that of this thread's machine is first taken off these servers, and off b6 if it times the guards. On b6 the other keys come back when its guards have ended. The sha256 of each file is checked against t1's and kept in a file there. When a server ends its round, however it ends, it deletes its copy and the working folders of ended benchmark processes in `/dev/shm`, where a killed one leaves the text of its model. It logs both and counts what is left. The other keys come back only if nothing is.

## What counts as solved in the Mittelmann-method run
- **Known bugs of upstream:** the harness runs with `--no-skips`. Without it, a wrong answer of upstream of a known kind threw away our time on that file as well.
- **Wrong answers:** a solve with any finding `wrong.*`, or `lost.optimum` (0.01 or more worse than a proven point), counts as the limit for the build that earned it and for no other, even where the harness only records the finding.
- **LOOK:** the harness called the answer solved, but it doesn't fit the published one. Either the file has a published optimum and the answer has no objective, or one that differs by more than 1e-4 of it; or the published answer is "infeasible" and there is an objective. A LOOK counts as the limit for that build, unless the exact check or the coordinator's look clears it before the reading. The report names each by position, and who cleared it and why.
- **Which rows:** a reading stops if a file has rows on two servers, or if rows come from different heads, workers or harnesses. It lists every position without a row. Where a pair has no timing line after two tries it names the build that couldn't run. An import that takes over 1,800 s or 48 GB is set aside under a name of its own, apart from a file outside the subset.

## Who solves first in the Mittelmann-method run
Each file is a run of its own there, so our build would have gone first in all 240 pairs. Instead a hash of the seed and the file's name decides (`--first-by-name`). Each timing line says who went first (`first`).

## Moving files between the servers
When a server runs out of files, files that haven't started are moved to it from the server with the most left. A file is claimed on its old server before the new one hears of it, so it runs once, with both builds on one server. A file can move more than once. Each move of a file has a number, and a server ignores a move that isn't newer than the last one it took. A move that is cut off is completed by the next one, and a shard that had ended is started again for the files it got. Every move is logged with its time, by position in the list. Which files are run, and how they are scored, doesn't change.

## The fifth server, b6
The Mittelmann-method run uses b3, b4, b5, t1 and b6. The dealing by the fixed random order stays as it was made for four servers, so b6 begins without files. When the decision is "start", and before any server hears it, files are moved to b6 by the rule above until the numbers differ by one at most. Both builds of a pair still run on one server. b6 stays until the run has ended (the owner, 27 December).

A server can be told to take no new file from a given time on (`drain.sh`). Its running file then finishes, and the next move gives the rest to the other servers, also files that it tried once and has no row for. This is off for every server at the start. It decides only where a file runs, and every change is logged. The rows of every server are copied at each reading, and the last copy counts if a server is gone.

## Provisional readings
`provisional.sh` prints an early look at the Mittelmann-method run every four hours and on Monday at 07:00Z and 20:00Z. It only copies finished rows. It writes, claims and moves nothing on a server, and doesn't touch the sealed run. Each is headed "PROVISIONAL, NOT THE RESULT" and gives the files done by server, the files each build solved, the ratio on the files that both builds solved, the ratio on all timed files by the registered rule, and every failure, LOOK and wrong answer by position. No reading changes the run: not its files, its limits or its end. The result is the score after the last file.

## A worker that starts again
- **After an answer, a stop or a crash:** a worker that starts again within a run is ready before the other build solves. It has started and has solved the two-column model, outside every measured time.
- **Memory:** the other build waits until the memory of a worker that ended is free. Until now that wasn't so after a stop at the time limit: on a test about 5.8 GiB were still held. The harness waits up to 60 seconds. If memory is still held then, it goes on and writes how much to the log, and the report says how often that happened and how much was held.
- **A start that fails** no longer costs the answer before it. The next solve tries once more.
