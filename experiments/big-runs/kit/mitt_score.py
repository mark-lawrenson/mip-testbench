"""mitt_score.py NAMES OUT... [--optima FILE] [--trigger FILE] [--cleared FILE] [--ready FILE] [--provisional]: Mittelmann's score over the files done so far, at 7,200 and 3,600 s. OUT: folders with POSITION.jsonl. Prints positions, never names.

A solve counts as the limit, for the build that earned it, if it didn't end, if it failed a check, if it has any finding wrong.* or lost.optimum whatever the battery records, or if it is a LOOK that nobody has cleared. LOOK: called solved, but the file has a published optimum and the answer has no objective, or one that differs by more than 1e-4 of it; or an objective where the published answer is infeasible. --cleared: lines "POSITION upstream|ours WHY"."""
import json, math, random, sys
from pathlib import Path
a = sys.argv[1:]; opt = {}; prov = "--provisional" in a; a = [x for x in a if x != "--provisional"]
def take(flag):
    if flag in a: i = a.index(flag); v = a[i + 1]; del a[i:i + 2]; return v
f = take("--optima"); trig = take("--trigger"); f_clear = take("--cleared"); f_ready = take("--ready")
for l in open(f) if f else []:
    w = l.split()
    if len(w) == 3 and w[0] == "=opt=": opt[w[1].lower()] = float(w[2])
    if len(w) >= 2 and w[0] == "=inf=": opt[w[1].lower()] = None
clear = {tuple(l.split()[:2]): " ".join(l.split()[2:]) for l in (open(f_clear) if f_clear else []) if l.strip()}
assert all(w in ("upstream", "ours") and why for (_, w), why in clear.items()), "cleared: POSITION upstream|ours WHY"
rows = [l.split() for l in open(a[0])]; data, gap, out, who = [], [], [], {}
for shard in sorted({r[1] for r in rows}):
    mine = [r for r in rows if r[1] == shard]; got = 0
    for i, _, n in mine:
        p = [q for d in a[1:] for e in ("jsonl", "aside") if (q := Path(d, f"{i}.{e}")).exists()]
        assert len(p) <= 1, f"position {i} is in {len(p)} places: {', '.join(q.parent.name + '/' + q.name for q in p)}"
        if not p: why = {(q.parent.name, q.read_text().strip()) for d in a[1:] if (q := Path(d, f"{i}.missing")).exists()}; gap.append((i, "; ".join(f"{w} on {d}" for d, w in sorted(why)))); continue
        if p[0].suffix == ".aside": out.append((i, p[0].read_text().strip())); continue
        lines = [json.loads(l) for l in open(p[0])]; t = [l for l in lines if l.get("event") == "timing"]; b = [l for l in lines if l.get("event") == "bench"]
        assert len(t) == 1 and t[0]["family"].lower() == "corpus:" + n.lower() and len(b) == 1, f"position {i}: not one pair of its own file"
        w = p[0].with_suffix(".who"); assert w.exists() or not f_ready, f"position {i}: no record of the workers"
        who.setdefault((w.read_text().strip() if w.exists() else "", b[0]["baseline"], b[0]["candidate"], str(b[0].get("guard_mb"))), []).append(i); data.append((i, n, t[0])); got += 1
    if not prov: print(f"{shard}: {got} of {len(mine)} files")
assert len(who) <= 1, "rows of different builds: " + " | ".join(f"{k}: positions {' '.join(v)}" for k, v in who.items())
if not f_ready: print("WORKERS NOT CHECKED against READY: no reading of the run")
elif who:
    w = next(iter(who))[0].split(); print(f"one head and one pair of workers in all rows: head {w[0][:9]}, ours {w[1][:16]}, upstream {w[4][:16]}, harness {w[-1][:9]}")
    assert " ".join(w[:6]) in open(f_ready).read().splitlines(), "the workers of the rows aren't those of READY"
if prov: print(f"done: {len(data) + len(out)} of {len(rows)}; by server, timed and set aside:", ", ".join(f"{Path(d).name} {len(list(Path(d).glob('*.jsonl')))}+{len(list(Path(d).glob('*.aside')))}" for d in a[1:]))
over = all(any(Path(d, f"ended-{s}").exists() for d in a[1:]) for s in {r[1] for r in rows} | {q.name[6:] for d in a[1:] for q in Path(d).glob("began-*")})
print(f"{len(data)} of {len(rows)} files; " + ("every file that can be run" if len(data) + len(out) == len(rows) else f"THE RUN HAS ENDED WITHOUT {len(gap)}" if over else "PARTIAL: files not yet timed are left out, which leans to short files"))
if out: print("set aside:", ", ".join(f"{i} {w}" for i, w in out))
if gap and not prov: print("MISSING, no row at positions", *(i for i, _ in gap))
for i, why in gap:
    if why: print("NO PAIR at position", i, "because of", why)
if prov: pass
elif trig is None or not Path(trig).exists(): print("sealed reading: none yet, so this doesn't count yet")
else: print("sealed reading:", *open(trig).read().splitlines()[:2], sep="\n  ")
lost = [set(), set()]; notes = []
for i, n, t in data:
    for k, name in enumerate(("upstream", "ours")):
        solved = t["states"][k] == "solved"; f = t["finish"][k]; key = n.lower()
        kinds = [x for x in t["kinds"][k] if x.startswith("wrong.") or x == "lost.optimum"]
        if kinds or t["states"][k] == "failed": lost[k].add(i); notes.append(f"FAILED {name} position {i} {t['kinds'][k]}: counts as the limit")
        elif solved and key in opt:
            o = opt[key]; what = None
            if o is None: what = "an objective, but the published answer is infeasible" if f else None
            elif not f: what = "solved without an objective, but there is a published optimum"
            elif abs(abs(f["value"]) - abs(o)) > 1e-4 * max(1, abs(o)): what = "objective differs from the published optimum"
            if what and (i, name) in clear: notes.append(f"LOOK {name} position {i} {what}: CLEARED, {clear[(i, name)]}")
            elif what: lost[k].add(i); notes.append(f"LOOK {name} position {i} {what}: counts as the limit until cleared")
    if t["unblamed"]: notes.append(f"NOTE position {i} {t['unblamed']}: blames neither build")
    assert not t["skipped"], f"position {i}: a known bug was skipped, so --no-skips was missing"
if prov:
    both = [t["seconds"] for i, _, t in data if t["states"] == ["solved", "solved"] and i not in lost[0] | lost[1]]; one = [sum(t["states"][k] == "solved" and i not in lost[k] for i, _, t in data) for k in (0, 1)]
    print(f"solved so far, of {len(data)} timed: upstream {one[0]}, ours {one[1]}, both {len(both)}")
    if len(both) >= 5: s = [math.exp(sum(math.log(max(1.0, x[k] + 10)) for x in both) / len(both)) - 10 for k in (0, 1)]; print(f"ratio on the {len(both)} files that both builds finished: {s[1] / s[0]:.4f}, upstream {s[0]:.1f} s, ours {s[1]:.1f} s. It leaves out every file that only one build solved")
    print(f"ratio on all {len(data)} timed files, by the registered rule (not solved = the limit):")
if len(data) < 5: print(*notes, sep="\n"); sys.exit("too few files for a ratio")
sgm = lambda v: math.exp(sum(math.log(max(1.0, x + 10)) for x in v) / len(v)) - 10
for limit in (7200.0, 3600.0):
    d = []
    for i, n, t in data: ok = [s == "solved" and x < limit and i not in lost[k] for k, (s, x) in enumerate(zip(t["states"], t["seconds"]))]; d.append([x if o else limit for x, o in zip(t["seconds"], ok)] + ok)
    q = lambda v: sgm([r[1] for r in v]) / sgm([r[0] for r in v]); g = random.Random(1); b = sorted(q(g.choices(d, k=len(d))) for _ in range(10000))
    print(f"limit {limit:.0f} s: {q(d):.4f} ({b[249]:.4f} to {b[9749]:.4f}), upstream {sgm([r[0] for r in d]):.1f} s, ours {sgm([r[1] for r in d]):.1f} s, solved {sum(r[2] for r in d)} and {sum(r[3] for r in d)}")
for l in notes: print(l)
