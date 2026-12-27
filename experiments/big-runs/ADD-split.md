# Second addendum to the lines of the two big runs

Thread T-01a2a1cf-e2cb, 27 December 2026, before either run and before any row of either was seen. It holds the split over four servers, the owner's new trigger, and the rulings of the coordinator T-01a29a57 on the review by T-01a2ab25. Where it differs from `LINE-big-runs.md` or `ADD-guard.md`, this file counts. The files, the seeds, the limits and the lines of the sealed verdict stay as registered.

By sha256:
- harness commit `9692eaeefa0ffd7627c7b4397196d579459b5841`, the one of the guard addendum and four commits
- `trigger.py` `0f8c4126445888a3be045afe0e904fb142e51010c120cf1e54a26f6046a0e786`
- `mitt_score.py` `9e1e10f8ddbf59961394f1190299e904758af55deb35b36765ab368034aed9ba`
- `mitt.sh` `69983d6727fa39e10cfe1eb5d10f8a1898c1cec184b077e079ab28ab40a9ab89`
- `split.sh` `d43d702bafce7b7216953b67447d024a734d6c29115a07d1038eb3edbb74b6f0`
- `lib.sh` `837056a3316b0a57d3163e2aac9dfdc8d277cfd64bfb31f6f1989429d5f57855`
- `sealed.sh` `6341c81e77f944341fd88bdfabf1100cd0edc3c54b58e0bd512f01d128f1150b`
- `boxcheck.py` `655ed987d40f3728985fc0639df5ac2fd6b1de1d9ef89e45766b79e4dea67750`
- `box-check.sh` `4003e9340f94f8d6df524b9e32e773d5374111537c37c6d92ea591d644c4299c`
- `rebalance.sh` `1c9d57540f68b02a8f1b1b14e64a33f44f0c98da6d5e5062715297dad6efd7b9`
- `decide.sh` `bd7d5dbbddc2fb8823ce7e4c71a0ab522cadf227aa5168cbd29f089c110ce1b1`
- `name-head.sh` `54f7354856f463a9bbe316194eee81bcce127bfdc7b15f1bcf7885b61db0dca1`
- `read-split.sh` `e1fd7188bb662b4c966a65d9d2cc0f4bd2f467b14ab0dd52ea0a7a579f80d258`
- `read-all.sh` `dd44e9a114db8ddb0cab052f8b448102adfa5cc3829880ed5dc4146e88d7a2bb`
- `seal.sh` `f925924acbf7cc935a715a4e96e974c134f2c618b87ef7e04fe9bbd93421c9b4`
- `mitt.toml` stays `e1b0e80dad314f2a1a1d08ae2c34365b3afd80e6e054b319c535642d3e69cfa7`

## When the Mittelmann-method run starts
The sealed run goes on Monday at 04:00Z as planned. The Mittelmann-method run starts by itself only if both hold:
- the ratio on `long-wide-t8` in the sealed run is below 0.25;
- the frozen head has at least one tail item that is active at default options: the conflict cap or the queue change of T-01a2a9fa-13ac, the early-search pair of T-01a2ab16, STR-14, or TREE-61. A file `TAIL`, written when the head is named, gives the commit of each and says whether it is `on` or `off` at default options. Only `on` counts. A commit that isn't in the head is refused.

`trigger.py` reads this and prints "start" or "wait". No ratio also means "wait", and so does a failed answer of either build on a sealed file: it counts as ten limits, so a wrong answer of upstream would lower our ratio. It prints whether the sealed verdict is held and whether `looser` is empty, and neither changes the start. If the run starts, its score is the result. If not, it waits, and the four servers go back to other work after the sealed run. The next go is then the coordinator's, with the Space, at a projection of 0.20 or better. This replaces the 0.20 trigger, the band up to 0.23 and the label "trigger not met". The run no longer goes on whatever the sealed run reads.

## The sealed run on t1, b3, b4 and b5
- **What changes:** `speedup wide --rounds 4` has four rounds of the same 40 files. Each server times one whole round, both builds of a pair on the same server: t1 round 1, b3 round 2, b4 round 3, b5 round 4. The seed and so every text are those of a run on one server.
- **Guards:** only t1 times the three guards, and they decide for all. The other servers start their round at once. If a guard fails, t1 opens no sealed file, there is no reading, and the rounds of the other servers are not read. Those three rounds have then opened the sealed files, which a run on one server would not have done.
- **Reading:** once, after all four rounds have ended. The harness reads the parts as one run, by the registered rules, and refuses parts that are missing, doubled or from other workers. After its own round t1 also draws all four rounds alone, with a stand-in that solves nothing. The hash of each text drawn there must equal the one that was timed, in the same place. Otherwise there is no reading. The log has the hashes by server.
- **Looks:** the four parts are one look. `looks.jsonl` gets a line for each part, and t1's redraw, which solves nothing, adds lines that say so.
- **Box line, before any sealed file is copied:** after the 23:00Z cut, `bench long-bench-t8 --seed 20261227 --jobs 1`, the 19 permitted long files once, on all four servers with the final kernel-on head and upstream 1.16.1. For each server take the geometric mean of our time over upstream's, on the pairs that t1 solved with at least one build and where its longer time is 1 second or more. The line is met if b3, b4 and b5 are each within 2% of t1's ratio, the texts are the same, no answer fails, and there are at least 8 such pairs. The first reading counts. If it is missed, t1 makes the whole sealed run alone.
- **Sealed copies:** they go to b3, b4 and b5 just before 04:00Z, into a directory that only the user of the run can read. Every key but the coordinator's and that of this thread's machine is first taken off these servers. The sha256 of each file is checked against t1's and kept in a file there. When a server ends its round, however it ends, it deletes its copy and the working folders of ended benchmark processes in `/dev/shm`, where a killed one leaves the text of its model. It logs both and counts what is left. The other keys come back only if nothing is.

## What counts as solved in the Mittelmann-method run
- **Known bugs of upstream:** the harness runs with `--no-skips`. Without it, a wrong answer of upstream of a known kind threw away our time on that file as well.
- **Wrong answers:** a solve with any finding `wrong.*`, or `lost.optimum` (0.01 or more worse than a proven point), counts as the limit for the build that earned it and for no other, even where the harness only records the finding.
- **LOOK:** the harness called the answer solved, but it doesn't fit the published one. Either the file has a published optimum and the answer has no objective, or one that differs by more than 1e-4 of it; or the published answer is "infeasible" and there is an objective. A LOOK counts as the limit for that build, unless the exact check or the coordinator's look clears it before the reading. The report names each by position, and who cleared it and why.
- **Which rows:** a reading stops if a file has rows on two servers, or if rows come from different heads, workers or harnesses. It lists every position without a row. Where a pair has no timing line after two tries it names the build that couldn't run. An import that takes over 1,800 s or 48 GB is set aside under a name of its own, apart from a file outside the subset.

## Who solves first in the Mittelmann-method run
Each file is a run of its own there, so our build would have gone first in all 240 pairs. Instead a hash of the seed and the file's name decides (`--first-by-name`). Each timing line says who went first (`first`).

## Moving files between the servers
When a server runs out of files, files that haven't started are moved to it from the server with the most left. A file is claimed on its old server before the new one hears of it, so it runs once, with both builds on one server. A move that is cut off is completed by the next one, and a shard that had ended is started again for the files it got. Every move is logged with its time, by position in the list. Which files are run, and how they are scored, doesn't change.

## A worker that starts again
- **After an answer, a stop or a crash:** a worker that starts again within a run is ready before the other build solves. It has started and has solved the two-column model, outside every measured time.
- **Memory:** the other build waits until the memory of a worker that ended is free. Until now that wasn't so after a stop at the time limit: on a test about 5.8 GiB were still held. The harness waits up to 60 seconds. If memory is still held then, it goes on and writes how much to the log, and the report says how often that happened and how much was held.
- **A start that fails** no longer costs the answer before it. The next solve tries once more.
