"""Reads RULE-rootsub-1, by the reader of RULE-early-1: sub over head has lines on near and integral alone, and an interval that reaches 1.00 misses.
Reads RULE-early-1. usage: early_read.py OUT FILES BEST NEW OLD SEED... [--guard] [--fresh | --again] [--rows]
NEW over OLD: first over head (HEUR-71), or head over none (the early search with its chains, HEUR-70). Figures in seconds, limit 120:
  first    the first solution that the user gets
  near     the first one within 1% of the best value: |z-z*| <= 0.01 max(|z|,|z*|,1), same sign. A file counts as unchanged if nobody has published a value and no run ends with a proof
  integral of the gap |U-L|/|U|, at most 1, as HiGHS defines it, but U is the best solution that the user has, early ones too. 1 without a solution or a bound
  end      the proof, over the seeds of a file that at least one arm ends, as the harness compares times: a pair that neither ends says nothing. Read from 8 such pairs of 5 files on
What isn't reached counts as 120. A ratio is the geometric mean of (new + 1)/(old + 1): seeds, then the files of a MIPLIB group averaged first in logarithms, 95% bootstrap over the groups. --guard: every figure only has to be no worse. --fresh: these seeds decide alone. --again: only asks whether the files are flagged once more"""
import glob, math, os, random, sys
a = sys.argv[1:]; fresh, again, rows, guard = ("--" + x in a for x in ("fresh", "again", "rows", "guard")); out, files, tsv, NEW, OLD, *seeds = [x for x in a if x[:2] != "--"]; H = float(os.environ.get("LIMIT", 120)); FIG = ("first", "near", "integral", "end")
BELOW = (1.05, 1.05, 1.05) if guard else {("first", "head"): (1., 1.05, 1.05), ("sub", "head"): (math.inf, 1., 1.)}[NEW, OLD]
B = {w[0]: w for w in (l.rstrip("\n").split("\t") for l in open(tsv))}; F = [l.split()[0] for l in open(files) if l.strip()]
def far(a, b): return abs(a - b) > max(1e-6, 1e-5 * max(abs(a), abs(b)))  # the kernel's room between two objective values
def read(path):
    r = dict(T=[], D=[], e=None, rc=None, reached=False)
    for l in open(path, errors="replace"):
        w = l.split()
        if w[:1] in (["T"], ["D"]) and len(w) == 3: r[w[0]].append((float(w[1]), float(w[2])))
        elif l.startswith("FIRST window"): r["reached"] = True
        elif w[:1] == ["END"]: r["e"] = dict(t=float(w[1]), status=w[5], primal=float(w[7]), dual=float(w[9]), point=int(w[11]), row=float(w[13]), integer=float(w[14]), s=-1 if w[-1] == "max" else 1)
        elif w[:1] == ["rc"]: r["rc"] = int(w[1])
    e = r["e"]
    if e and e["point"] == 2 and not any(v == e["primal"] for _, v in r["T"]): r["T"].append((e["t"], e["primal"]))
    return r
def fault(r, z):
    e = r["e"]
    if e is None or r["rc"] != 0: return f"ended with rc {r['rc']}"
    if e["status"] not in ("Optimal", "Time_limit_reached"): return "status " + e["status"]
    s = e["s"]
    if e["point"] == 2 and (e["row"] > 1e-6 * (1 + 1e-7) or e["integer"] > 1e-5): return f"point violates by {e['row']} {e['integer']}"
    if r["T"]:
        b = s * min(s * v for _, v in r["T"])
        if e["point"] != 2 or (s * e["primal"] > s * b and far(e["primal"], b)): return "returns a worse point than it reported"
    if z is not None and s * (e["dual"] - z) > 0 and far(e["dual"], z): return f"dual bound {e['dual']} beyond {z}"
    if z is not None and e["status"] == "Optimal" and s * (e["primal"] - z) > 0 and far(e["primal"], z): return f"optimal at {e['primal']}, known {z}"
def figures(r, z):
    s = r["e"]["s"]; first = min((t for t, _ in r["T"]), default=H); end = r["e"]["t"] if r["e"]["status"] == "Optimal" else H
    near = min((t for t, v in r["T"] if z is not None and v * z >= 0 and abs(v - z) <= .01 * max(abs(v), abs(z), 1)), default=H)
    U, L, at, gap, area = None, None, 0., 1., 0.
    for t, k, v in sorted([(t, "T", v) for t, v in r["T"]] + [(t, "D", v) for t, v in r["D"]]):
        t = min(t, H, end); area += gap * (t - at); at = t
        if k == "T": U = v if U is None or s * v < s * U else U
        else: L = v
        gap = 1. if U is None or L is None else 0. if s * L >= s * U else 1. if U == 0 else min(1., abs(U - L) / abs(U))
    return min(first, H), min(near, H), area + gap * (min(end, H) - at), min(end, H)
R, faults, flagged, missing, dropped, unknown = [], [], [], [], [], []
for f in F:
    P = {(x, k): f"{out}/{f}.{k}.{x}" for x in (NEW, OLD) for k in seeds}
    if not all(os.path.exists(p) for p in P.values()): missing.append(f); continue
    runs = {q: read(p) for q, p in P.items()}; every = [read(p) for p in glob.glob(glob.escape(f"{out}/{f}") + ".*") if not p.endswith(".t")]
    s = next((r["e"]["s"] for r in every if r["e"]), 1); z = float(B[f][3]) if B[f][3] else None
    # A published point can use the tolerances: then our bounds pass it, in the old arm too, and it is no value to reach
    if z is not None and any(r["e"] and s * (r["e"]["dual"] - z) > 0 and far(r["e"]["dual"], z) for (x, _), r in runs.items() if x == OLD): dropped.append((f, z)); z = None
    known = z is not None or any(r["e"] and r["e"]["status"] == "Optimal" for r in every)
    found = [s * v for r in every for _, v in r["T"]]
    if found and (z is None or min(found) < s * z): z = s * min(found)
    bad = [(f, *q, b) for q, r in runs.items() if (b := fault(r, z))]; faults += bad
    if bad: continue
    if not known: unknown.append(f)
    has = {x: sum(bool(runs[x, k]["T"]) for k in seeds) for x in (NEW, OLD)}; ends = {x: sum(runs[x, k]["e"]["status"] == "Optimal" for k in seeds) for x in (NEW, OLD)}
    if has[OLD] - has[NEW] >= 3 or ends[OLD] - ends[NEW] >= 3: flagged.append(f)
    v = {q: figures(r, z if known else None) for q, r in runs.items()}; ended = [k for k in seeds if any(runs[x, k]["e"]["status"] == "Optimal" for x in (NEW, OLD))]
    R.append(dict(f=f, g=B[f][1], has=has, ends=ends, reached=any(runs[NEW, k]["reached"] for k in seeds), m={x: [sum(v[x, k][i] for k in seeds) / len(seeds) for i in range(4)] for x in (NEW, OLD)}, x=[sum(math.log((v[NEW, k][i] + 1) / (v[OLD, k][i] + 1)) for k in K) / len(K) if K else None for i in range(4) for K in [seeds if i < 3 else ended]], pairs=len(ended)))
if missing: print("NOT RUN:", missing); sys.exit(3)
own = [x for x in faults if x[1] == NEW and not any(y[0] == x[0] and y[1] == OLD for y in faults)]
print(f"{NEW} over {OLD}, seeds {' '.join(seeds)}: {len(R)} files in {len({r['g'] for r in R})} groups, reached {sum(r['reached'] for r in R)}")
if again:
    print("FLAGGED AGAIN, which misses:", flagged, "| faults of", NEW, "alone", own, "| all faults", faults); sys.exit(0)
res = []
for i, name in enumerate(FIG):
    g = {}; Q = [r for r in R if r["x"][i] is not None]; pairs = sum(r["pairs"] for r in Q)
    for r in Q: g.setdefault(r["g"], []).append(r["x"][i])
    if name == "end" and (pairs < 8 or len(Q) < 5): res.append("met"); print(f"  end      not read: {pairs} pairs of {len(Q)} files that an arm ends, 8 of 5 needed. No slowdown shown"); continue
    v = {k: sum(x) / len(x) for k, x in g.items()}; w = list(v.values()); n = len(w); rnd = random.Random(7721)
    d = sorted(sum(rnd.choices(w, k=n)) / n for _ in range(10000)); m, lo, hi = sum(w) / n, d[249], d[9749]; b = min(v, key=v.get)
    if name == "end": state = "missed: slower" if math.exp(m + 2 * (lo - m)) > 1.01 else "met"; line = f"{pairs} pairs of {len(Q)} files; not slower, by the interval at twice its width"
    else: line = f"whole interval below {BELOW[i]:.2f}" if BELOW[i] < math.inf else "reported, no line"; state = "met" if math.exp(hi) < BELOW[i] else "missed"
    res.append(state.split(":")[0])
    print(f"  {name:<9}{math.exp(m):.4f} ({math.exp(lo):.4f} to {math.exp(hi):.4f}), without {b} {math.exp((sum(w) - v[b]) / max(1, n - 1)):.4f}; lower on {sum(r['x'][i] < -.02 for r in Q)}, higher on {sum(r['x'][i] > .02 for r in Q)}; {line}: {state}")
if own: res.append("missed")
print("  faults of", NEW, "alone", own, "| all faults", faults, "| published values that our bounds pass", dropped, "| no best value known", unknown)
print("LINES:", "MISSED" if "missed" in res else "MET, unless a file is flagged twice" if "unresolved" not in res else "UNRESOLVED ON FRESH SEEDS TOO" if fresh else "UNRESOLVED: five fresh seeds decide alone")
print("FLAGGED", *flagged)
if rows:
    for r in sorted(R, key=lambda r: r["x"][2]): print(f"{r['f'][:32]:<32} " + " | ".join(f"{n} {r['m'][OLD][i]:6.1f} {r['m'][NEW][i]:6.1f} {'  -  ' if r['x'][i] is None else format(math.exp(r['x'][i]), '.3f')}" for i, n in enumerate(FIG)) + f" | solutions {r['has'][OLD]} {r['has'][NEW]}, proofs {r['ends'][OLD]} {r['ends'][NEW]}{' reached' if r['reached'] else ''}")
