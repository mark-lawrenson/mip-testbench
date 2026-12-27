"""interim.py WIDE_JSONL: how far the sealed run is, and a ratio over whole rounds so far. It changes nothing: the run can't be stopped, extended or read as a verdict on it. Prints no file name."""
import json, math, random, sys
AT, FILES = 20.0, 40
done, now, last = [], [], None
for l in open(sys.argv[1]):
    try: l = json.loads(l)
    except ValueError: continue
    if l.get("event") == "timing": now.append(l)
    elif l.get("event") == "comparison": last = l
    elif l.get("event") == "bench": done.append((l["battery"], last)); last = None; now = [] if l["battery"] != "long-wide-t8" else now
guards = [b for b in done if b[0] != "long-wide-t8"]; print("guards ended:", len(guards), "of 3")
for b, c in guards: print(f"  {b}: no comparison" if c is None else f"  {b}: {c['verdict']}, {c['ratio']} ({c['low']} to {c['high']}), {c['pairs']} pairs of {c['instances']} files" + (" - GUARD SAW TOO LITTLE" if c["verdict"] == "not shown" else ""))
if len(guards) < 3: sys.exit()
k = len(now) // FILES; print(f"sealed pairs timed: {len(now)} of {4*FILES}, whole rounds: {k}")
if not k: sys.exit()
by = {}
for t in now[:k * FILES]:
    a, b = t["seconds"]
    if "failed" in t["states"]: print("a failed answer: state", t["states"])
    if max(a, b) >= AT and t["states"] != ["unsolved", "unsolved"]: by.setdefault(t["family"], []).append(math.log((b + .001) / (a + .001)))
m = [sum(v) / len(v) for v in by.values()]
if len(m) < 5: print(f"{len(m)} files in the bracket: too few for a ratio"); sys.exit()
g = random.Random(1); b = sorted(sum(g.choices(m, k=len(m))) / len(m) for _ in range(4000))
print(f"INTERIM, no verdict: {math.exp(sum(m)/len(m)):.3f} ({math.exp(b[100]):.3f} to {math.exp(b[3899]):.3f}) over {len(m)} files, {sum(map(len, by.values()))} pairs")
