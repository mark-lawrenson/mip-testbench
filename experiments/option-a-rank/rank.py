"""rank.py OUT files.txt [seeds]: reads the logs of RULE-rank.md. python3 -I"""
import sys, gzip, math, os
from statistics import mean
KINDS = ("heuristics", "root cuts", "node cuts", "branching"); CALLS = 3; NEEDS = (4, 8, 16); EIGHT = 8; EASY = 20  # the files after the first 20 are open or hard: always read by the integral.  the first three kinds have calls that pay or not
def gap(p, d):
    """As HiGHS counts it for the P-D integral in its log: (p - d) / |p|, at most 1."""
    if math.isinf(p) or math.isinf(d): return 1.0
    d = min(p, d)
    return min(1.0, (p - d) / abs(p)) if p else float(d < 0)
def parse(lines):
    """Intervals [wall length, path length, lower, upper at the start, main tallies, round or None, restarted] and the end."""
    I = []; t = path = 0.0; lo, up = -math.inf, math.inf; rnd = None; again = False; base = 0.0; status = end = None
    for l in lines:
        if l.startswith("RANKU "):
            w = l.split(); T, P, a, b = float(w[1]), int(w[2]), float(w[3]), float(w[4]); v = list(map(int, w[6:]))
            if T + base < t or P < path: base = t; path = 0; lo, up = -math.inf, math.inf  # another solve began
            I.append([T + base - t, P - path, lo, up, [v[4 * k:4 * k + 4] for k in range(4)], rnd, again]); t, path, lo, up = T + base, P, a, b
            if rnd: again = False
            rnd = None
        elif l.startswith("RANKR "):
            q = l.split("|"); whole = q[0].split()[1] == "1"; r = []
            for x in q[1:]:
                v = list(map(int, x.split())); r.append((v[0], [v[1 + 4 * k:5 + 4 * k] for k in range(4)]))
            rnd = (whole, r)
        elif l.startswith("RANKP "): again = int(l.split()[3]) > 0
        elif l.startswith("RANKEND "): end = float(l.split()[1])
        elif l.startswith("  Status  "): status = l.split(None, 1)[1].strip()
    if end is not None and end + base > t: I.append([end + base - t, 0, lo, up, [[0] * 4] * 4, None, False])
    return I, status, end is not None, lo, up
def reported(lines): return next((float(l.split()[2]) for l in lines if l.startswith("  P-D integral ")), None)
def saved(iv, take):
    """Path that goes if take(kind, tally) of each worker's work goes."""
    length, main, rnd = iv[1], iv[4], iv[5]; s = sum(take(k, main[k]) for k in range(4))
    if rnd and rnd[0]:
        old = max(f for f, _ in rnd[1]); s += old - max(f - min(f, sum(take(k, v[k]) for k in range(4))) for f, v in rnd[1])
    return min(max(s, 0), max(length, 0))
def score(I, lo, up, cut, limit=None, p=None, d=None):
    """Time and gap integral once cut(i, interval) of an interval's wall time is gone."""
    t = g = 0.0; T = sum(x[0] for x in I)
    for i, x in enumerate(I):
        w = x[0] - cut(i, x); t += w; g += w * gap(x[3] if p is None else p, x[2] if d is None else d)
    return t, g + (T - t) * gap(up if p is None else p, lo if d is None else d)
def wall(x, s): return x[0] * s / x[1] if x[1] > 0 else 0.0
def live(I, k, need):
    """For each interval, whether kind k is held back after `need` unpaid calls, from what the last line knew. Rounds count toward the one in eight."""
    streak = n = 0; held = []; lost = paid = 0
    for x in I:
        parts = [x[4][k]] + ([v[k] for _, v in x[5][1]] if x[5] else []); h = streak >= need
        if h: n += 1; h = n % EIGHT != 0
        held.append(h); c = sum(q[0] for q in parts); g = sum(q[1] for q in parts); paid += g
        if h: lost += g; continue
        if g: streak = n = 0
        else: streak += c
    return held, lost, paid
def ratios(I, status, lo, up, hard=False):
    done = status != "Time limit reached" and not hard; a = score(I, lo, up, lambda i, x: 0.0); R = {}; lost = {}
    if a[0] <= 0: return done, a, {}, {}
    pick = lambda b: (b[0] / a[0] if a[0] else 1.0, b[1] / a[1] if a[1] else 1.0)
    for k, n in enumerate(KINDS):
        col = 2 if n == "branching" else 3
        R["C " + n] = pick(score(I, lo, up, lambda i, x: wall(x, saved(x, lambda j, q: q[col] if j == k else 0))))
        for need in NEEDS if k < CALLS else ():
            held, l, p = live(I, k, need); m = f"{n} after {need}"; lost[m] = (l, p)
            R["L " + m] = pick(score(I, lo, up, lambda i, x: wall(x, saved(x, lambda j, q: q[2] if j == k else 0)) if held[i] else 0.0))
    R["C restarts"] = pick(score(I, lo, up, lambda i, x: x[0] if x[6] and not x[5] else 0.0))
    R["last point from the start"] = (1.0, pick(score(I, lo, up, lambda i, x: 0.0, p=up))[1]); R["last bound from the start"] = (1.0, pick(score(I, lo, up, lambda i, x: 0.0, d=lo))[1])
    return done, a, R, lost
def main():
    out, names = sys.argv[1], open(sys.argv[2]).read().split(); seeds = list(map(int, sys.argv[3:])) or [11001, 11002]; F = {}; L = {}; missing = []
    for i, n in enumerate(names):
        for s in seeds:
            f = f"{out}/{n}.{s}.log.gz"
            if not os.path.exists(f): missing.append((n, s)); continue
            lines = list(gzip.open(f, "rt", errors="replace")); I, status, ended, lo, up = parse(lines); own = reported(lines)
            if not ended or not I: missing.append((n, s)); continue
            done, a, R, lost = ratios(I, status, lo, up, i >= EASY)
            print(f"{n:28} {s} {status[:18]:18} time {a[0]:6.1f} gap integral {a[1]:7.2f} HiGHS's {own} " + ("LOOK: differs " if own is None or abs(a[1] - own) > 0.05 * own + 0.1 else "") + " ".join(f"{k}: {R[k][0 if done else 1]:.3f}" for k in R))
            F.setdefault(n, []).append((done, R))
            for k, (l, p) in lost.items(): q = L.setdefault(k, [0, 0]); q[0] += l; q[1] += p
    print(f"\n{sum(map(len, F.values()))} runs of {len(F)} files; missing or cut: {missing}")
    e = lambda v: math.exp(mean(v)) if v else float("nan"); ln = lambda v: math.log(max(v, 1e-6))
    keys = sorted({k for r in F.values() for _, x in r for k in x}, key=lambda k: (k[0] not in "L", k[0] not in "C", k)); print(f"{'':28} {'ranked':>8} {'read by time':>16} {'read by integral':>24}   paying calls lost")
    rows = []
    for k in keys:
        r = e([mean(ln(x[k][0 if d else 1]) for d, x in v) for v in F.values()])
        t = e([mean(ln(x[k][0]) for d, x in v if d) for v in F.values() if any(d for d, _ in v)]); g = e([mean(ln(x[k][1]) for d, x in v if not d) for v in F.values() if any(not d for d, _ in v)])
        l = L.get(k[2:]) if k.startswith("L ") else None; rows.append((k, r, l)); print(f"{k:28} {r:8.4f} {t:16.4f} {g:24.4f}   " + (f"{l[0]} of {l[1]}" if l else ""))
    ok = [(r, k) for k, r, l in rows if l and r <= 0.97 and l[0] <= 0.1 * l[1]]
    print("WORTH A POLICY:", ", ".join(f"{k[2:]} {r:.4f}" for r, k in sorted(ok)) or "none")
if __name__ == "__main__": main()
