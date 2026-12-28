"""recount.py KITDIR OUT files.txt: the evidence and the reach of STR-17 under three signals. python3 -I
 old: a gain above 0.1%.  any: the last heuristic step lowered the search's incumbent, in the original objective (as accepted).  best: it lowered the best solution the user has, the early search's included.
A chance is a tree round or a root cut round. A run is reached if the signal stands and the default lets a chance pass without a heuristic step."""
import sys, math, random, gzip, os, re
from statistics import mean
sys.path.insert(0, sys.argv[1]); import rank
num = re.compile(r"^\s*([A-Z])\s+\d+\s+\d+\s+\d+\s+[\d.]+%\s+(\S+)\s+(\S+)\s+\S+.*?([\d.]+)s\s*$")
heur = lambda x: [x[4][0]] + ([q[0] for _, q in x[5][1]] if x[5] else [])
def early(L, I, up):
    prim = next((float(l.split()[2]) for l in L if l.startswith("  Primal bound") and l.split()[2] not in ("inf", "-inf")), up); sg = -1 if abs(prim + up) < abs(prim - up) else 1; t = 0.0; tf = math.inf; E = []
    for x in I:
        if sum(q[0] for q in heur(x)): tf = t; break
        t += x[0]
    for l in L:
        m = None if l.startswith("RANK") else num.match(l)
        if m and m[1] in "HJ" and float(m[4]) <= tf: E.append((float(m[4]), sg * float(m[3])))
    return E
def steps(I, up, sig, e0):
    """for each interval: calls, whether the signal follows it, and the relative gain"""
    R = []; b = e0
    for i, x in enumerate(I):
        a = I[i + 1][3] if i + 1 < len(I) else up; q = heur(x); c = sum(v[0] for v in q); p = sum(v[1] for v in q) > 0; g = (math.inf if math.isinf(x[3]) else (x[3] - a) / max(abs(x[3]), 1e-300)) if a < x[3] else 0.0
        R.append((c, bool(c and p and (g > 1e-3 if sig == "old" else a < x[3] if sig == "any" else a < min(x[3], b))), g))
    return R
def pieces(I, up, S):
    P = []
    for i, x in enumerate(I):
        a = I[i + 1][3] if i + 1 < len(I) else up; d = I[i + 1][2] if i + 1 < len(I) else None; q = heur(x); w = min(x[1], q[0][2] + max([v[2] for v in q[1:]] or [0])); h = x[0] * w / x[1] if x[1] else 0.0
        if S[i][0]: P += [[x[0] - h, None, d, False, False], [h, a if a < x[3] else None, None, True, S[i][1]]]
        else: P.append([x[0], a if a < x[3] else None, d, False, False])
    return P
def now(P):
    P = list(P); i = 0
    while i < len(P):
        if P[i][4]:
            k = next((k for k in range(i + 1, len(P)) if P[k][3]), None)
            if k and k > i + 1: P.insert(i + 1, P.pop(k))
        i += 1
    return P
def integral(P, E):
    t = s = 0.0; u, l = math.inf, -math.inf
    for w, x, d, *_ in P:
        at = t
        for c in sorted(c for c, _ in E if t < c < t + w) + [t + w]: s += (c - at) * rank.gap(min([u] + [v for q, v in E if q <= at]), l); at = c
        t += w; u = min(u, x) if x is not None else u; l = max(l, d) if d is not None else l
    return s
D = []
for n in open(sys.argv[3]).read().split():
    if n == "bts4-cta": continue
    for s in (11001, 11002):
        L = list(gzip.open(f"{sys.argv[2]}/{n}.{s}.log.gz", "rt", errors="replace")); I, st, e, lo, up = rank.parse(L); D.append((n, s, L, I, lo, up, early(L, I, up)))
gains = [g for n, s, L, I, lo, up, E in D for c, y, g in steps(I, up, "any", math.inf) if y]; print("steps with any strict gain:", len(gains), "of them first solutions", sum(math.isinf(g) for g in gains), "; relative gain at most 1e-9:", sum(g <= 1e-9 for g in gains), ", 1e-6:", sum(g <= 1e-6 for g in gains), ", 1e-4:", sum(g <= 1e-4 for g in gains), ", 1e-3:", sum(g <= 1e-3 for g in gains))
for sig in ("old", "any", "best"):
    T = [[0, 0] for _ in range(4)]; files = [{} for _ in range(4)]; reach = {}; first = {}; V = {}; passed = later = never = ramp = 0; more = 0
    for n, s, L, I, lo, up, E in D:
        S = steps(I, up, sig, min([v for _, v in E] or [math.inf])); k = None; R = 0; seen = any(S[i][1] for i in range(len(S)))
        for i, (c, y, g) in enumerate(S):
            if not c or math.isinf(I[i][3]) and not y: continue
            if k is not None and c: b = min(k, 3); T[b][0] += y; T[b][1] += 1; files[b].setdefault(n, []).append(y)
            k = 0 if y else None if k is None else k + 1
            if y:
                j = next((j for j in range(i + 1, len(S)) if S[j][0]), len(S)); B = [x for x in I[i + 1:j] if x[5] or x[4][1][0]]
                if B: R += 1; passed += 1; later += j < len(S); never += j == len(S); ramp += I[i][5] is None and any(x[5] for x in B) and not any(x[5] for x in I[:i + 1])
        if seen: first.setdefault(n, set()).add(s)
        if R: reach.setdefault(n, set()).add(s)
        P = pieces(I, up, S); V.setdefault(n, []).append(math.log(integral(now(P), E) / integral(P, E)))
    print(f"\n== {sig}\nnext step pays after 0, 1, 2, 3+ vain steps: " + ", ".join(f"{a}/{b} = {a / max(b, 1):.3f} ({len(f)} files)" for (a, b), f in zip(T, files)))
    print(f"signal on {len(first)} files; reached {len(reach)} of 29 files, {sum(1 in {1 for q in v if q == 11001} for v in reach.values())} at seed 11001, {sum(11002 in v for v in reach.values())} at 11002; {passed} times ({later} with a later step, {never} with none, {ramp} into the start of the tree)")
    x = [mean(v) for v in V.values()]; q = random.Random(1); b = sorted(mean(q.choices(x, k=len(x))) for _ in range(10000)); k = [y for y in x if abs(y) > 1e-3]; m = min(V, key=lambda m: mean(V[m]))
    print(f"replay {math.exp(mean(x)):.4f} ({math.exp(b[250]):.4f} to {math.exp(b[9749]):.4f}); on the {len(k)} files it changes {math.exp(mean(k)):.4f}, sd of log {(sum((y - mean(k)) ** 2 for y in k) / (len(k) - 1)) ** .5:.3f}; without {m} {math.exp(mean(mean(v) for f, v in V.items() if f != m)):.4f}; reached: {' '.join(sorted(reach))}")
