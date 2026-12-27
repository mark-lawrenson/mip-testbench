"""boxcheck.py NAME=FILE...: the box line. FILEs are `bench long-bench-t8` with one seed on each box, t1 first. Each box's ratio, ours over upstream's, must lie within 2% of t1's, over the same pairs: those that t1 solved with at least one build and where its longer time is 1 second or more."""
import json, math, sys
runs = {}
for a in sys.argv[1:]: n, f = a.split("=", 1); runs[n] = [json.loads(l) for l in open(f) if '"event":"timing"' in l]
t1 = next(iter(runs)); base = {t["instance"]: t for t in runs[t1]}; bad = []
use = [i for i, t in base.items() if "solved" in t["states"] and max(t["seconds"]) >= 1]
def ratio(ts, which): return math.exp(sum(math.log((ts[i]["seconds"][which[0]] + .001) / (ts[i]["seconds"][which[1]] + .001)) for i in use) / len(use))
r1 = ratio(base, (1, 0)); print(f"{t1}: ratio {r1:.4f} over {len(use)} of {len(base)} pairs")
for n, ts in runs.items():
    d = {t["instance"]: t for t in ts}
    if any("failed" in t["states"] for t in ts): bad.append(f"{n}: a failed answer")
    if set(d) != set(base) or len(d) != len(ts): bad.append(f"{n}: other texts"); continue
    if n == t1: continue
    r = ratio(d, (1, 0)); q = r / r1 - 1; s = [math.exp(sum(math.log((d[i]["seconds"][k] + .001) / (base[i]["seconds"][k] + .001)) for i in use) / len(use)) for k in (0, 1)]
    print(f"{n}: ratio {r:.4f}, {100 * q:+.2f}% against {t1}; upstream takes {s[0]:.4f} and ours {s[1]:.4f} of the time there; {sum(d[i]['states'] != base[i]['states'] for i in base)} pairs with another state")
    if abs(q) > .02: bad.append(f"{n}: {100 * q:+.2f}% is outside 2%")
if len(runs) < 4 or len(use) < 8: bad.append("fewer than 4 boxes or 8 pairs")
for b in bad: print("MISS", b)
print("BOX LINE", "MISSED: t1 runs alone" if bad else "MET: the split may run"); sys.exit(bool(bad))
