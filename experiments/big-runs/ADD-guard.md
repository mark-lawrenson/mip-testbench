# Addendum to the lines of the two big runs: the guard

Thread T-01a2a1cf-e2cb, 27 December 2026, before either run. The files `mitt.toml`, `trigger.py` and `mitt_score.py` and every line stay as registered.

- **Harness:** `73a85ce0a7a0d86eafc065edc59423eaba47acdc`, which is `b03ad50` and one commit, instead of `b03ad50`. `MT_GUARD=59392` turns the guard on in both runs, for both builds alike.
- **Memory:** each solver process may hold 58 GiB of resident memory, in a cgroup of its own. That is the memory of the smallest server, 62 GiB, less 4. One solve runs at a time on each server. The cap replaces the limits on address space, 16 GB in the four batteries of the sealed run and 48 GB in the Mittelmann-method run.
- **Time:** a solve that is still running 10% after its limit is stopped, or 5 seconds after if that is more: 7,920 s in the Mittelmann-method run, 330 s on the long batteries of the sealed run, 25 s and 15 s on its two fast guards.
- **Score:** a solve that ends either way is unsolved and counts as the limit. It is no failed answer, so it doesn't by itself lose the sealed verdict. Without this change it would be a crash or an overrun, which does. What such a solve had found isn't checked, and its dual bound isn't recorded.
- **Log:** each timing line has the peak memory of both processes and how long a stopped solve had run. The report gives the number of both kinds for each build.
