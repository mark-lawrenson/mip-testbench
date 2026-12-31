"""read.py OUT files.txt [seeds]: reads STR-17's count (ledger row of 2026-12-28). python3 -I
Lines of the log, times in wall seconds since the solver began: AGAINB t lower upper | AGAINE t objective of the early search | AGAINC t place signal steps paid, one for each chance (R a root cut round, U a tree round of the start-up, T a later one) | AGAINEND t status steps paid."""
import gzip, math, os, random, sys
from statistics import mean
LIMIT = 300.0; SEEDS = (11021, 11022, 11023); CAP = 60; NEED = 40; DONE = ("Optimal", "Infeasible", "Unbounded", "Primal infeasible or unbounded")
def gap(p, d):
    if math.isinf(p) or math.isinf(d): return 1.0
    d = min(p, d); return min(1.0, (p - d) / abs(p)) if p else float(d < 0)
class Run:
    def __init__(self, lines):
        self.B, self.C, self.end, self.status, self.primal, self.began = [], [], None, None, None, False
        for l in lines:
            w = l.split()
            if l.startswith("AGAINS "): self.began = True
            elif l.startswith("AGAINB "): self.B.append((float(w[1]), float(w[2]), float(w[3])))
            elif l.startswith("AGAINE "): self.B.append((float(w[1]), None, float(w[2])))
            elif l.startswith("AGAINC ") and len(w) == 6: self.C.append((float(w[1]), w[2], w[3] == "1", int(w[4]), int(w[5])))
            elif l.startswith("AGAINEND ") and len(w) == 5: self.end = float(w[1])
            elif l.startswith("  Status  "): self.status = l.split(None, 1)[1].strip()
            elif l.startswith("  Primal bound "): self.primal = float(w[2])
        self.finished = self.end is not None and self.status in DONE; self.time = max(self.end, 1e-3) if self.finished else LIMIT
        self.passed = sum(s and not n for _, _, s, n, _ in self.C); self.added = sum(s and n > 0 for _, _, s, n, _ in self.C)
    def integral(self):
        """Of the gap between the dual bound and the best solution the user has; a run that didn't finish counts to the limit."""
        t = s = 0.0; lo, up = -math.inf, math.inf; end = self.time
        for at, l, u in self.B + [(end, None, math.inf)]:
            at = min(max(at, t), end); s += (at - t) * gap(up, lo); t = at; lo = lo if l is None else l; up = min(up, u)
        return max(s, 1e-3)
def load(out, name, seed, arm):
    f = f"{out}/{name}.{seed}.{arm}.log.gz"
    return Run(gzip.open(f, "rt", errors="replace")) if os.path.exists(f) else None
def reached(out, names):
    """The first CAP files, in the list's order, where the signal stands in the default's run and a chance passes without a step; and how many files were looked at, and couldn't be read"""
    R, looked, unread = [], 0, []
    for n in names:
        r = load(out, n, SEEDS[0], "off")
        if r is None: break
        if not r.began: unread.append(n); continue
        looked += 1
        if r.passed: R.append(n)
        if len(R) == CAP: break
    return R, looked, unread
def boot(x):
    q = random.Random(1); b = sorted(mean(q.choices(x, k=len(x))) for _ in range(10000)); return math.exp(mean(x)), math.exp(b[250]), math.exp(b[9749])
def score(off, on): return math.log(on.time / off.time) if off.finished and on.finished else math.log(on.integral() / off.integral())
def verdict(D):
    """D: {file: [(off, on) for each seed]}. Lines 2 and 3 and their figures"""
    V = {n: mean(score(a, b) for a, b in v) for n, v in D.items()}; r = boot(list(V.values())); best = min(V, key=V.get); rest = [x for n, x in V.items() if n != best]; w = math.exp(mean(rest)) if rest else math.inf
    T = {n: [math.log(b.time / a.time) for a, b in v if a.finished and b.finished] for n, v in D.items()}; T = {n: mean(v) for n, v in T.items() if v}; h = boot(list(T.values())) if T else None
    lost = [n for n, v in D.items() for a, b in v if a.finished and not b.finished]; won = [n for n, v in D.items() for a, b in v if b.finished and not a.finished]
    differ = [n for n, v in D.items() for a, b in v if a.finished and b.finished and (a.status != b.status or (a.primal is not None and b.primal is not None and abs(a.primal - b.primal) > 1e-5 * max(1.0, abs(a.primal))))]
    return dict(V=V, ratio=r, best=best, without=w, finished=h, pairs=sum(a.finished and b.finished for v in D.values() for a, b in v), lost=lost, won=won, differ=differ,
                line2=r[0] <= 0.97 and r[2] < 1.0 and w <= 0.985, line3=h is not None and h[2] < 1.02 and not lost and not differ)
def table(out, names, seeds):
    return {n: [(a, b) for s in seeds for a, b in [(load(out, n, s, "off"), load(out, n, s, "on"))] if a and b] for n in names}
def main():
    out, names = sys.argv[1], open(sys.argv[2]).read().split(); seeds = tuple(map(int, sys.argv[3:])) or SEEDS; R, looked, unread = reached(out, names)
    print(f"LINE 1: {len(R)} files reached, {NEED} needed: {'met' if len(R) >= NEED else 'MISSED'}. Looked at {looked}; couldn't read {len(unread)}: {' '.join(unread)}")
    if len(R) < NEED: return
    D = table(out, R, seeds); short = [n for n, v in D.items() if len(v) != len(seeds)]
    if short: print("NOT COMPLETE:", " ".join(short)); sys.exit(1)
    v = verdict(D)
    for n, x in sorted(v["V"].items(), key=lambda q: q[1]):
        print(f"{n:32} {math.exp(x):.3f}  " + "  ".join(f"{(a.status or 'no status')[:10]} {a.time:.0f}/{b.time:.0f} s, integral {a.integral():.1f}/{b.integral():.1f}, passed {a.passed}, added {b.added}" for a, b in D[n]))
    print("LINE 2: %.4f (%.4f to %.4f), " % v["ratio"] + f"without {v['best']} {v['without']:.4f}: {'met' if v['line2'] else 'MISSED'}")
    print("LINE 3: finished pairs %d, %s; lost %s, won %s, other answers %s: %s" % (v["pairs"], "%.4f (%.4f to %.4f)" % v["finished"] if v["finished"] else "none", v["lost"], v["won"], v["differ"], "met" if v["line3"] else "MISSED"))
    for n in R[:5]:
        a, b = load(out, n, SEEDS[0], "off"), load(out, n, SEEDS[0], "drift")
        if b: print(f"drift {n}: the default again, later: {math.exp(score(a, b)):.3f}")
if __name__ == "__main__": main()
