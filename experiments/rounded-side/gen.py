"""gen.py N SEED NAME=HIGHS_PROGRAM... (PRE=1 in the environment: presolve on and off): small MIPs whose row side loses digits to a large term, with singleton columns of small coefficients.
A large column K at its bound (or fixed) makes the side of 'r' about -c*K; the side is met exactly by one drawn subset of the
binaries. Exact optimum by enumeration in rationals. A run is WORSE if its objective is worse than that by more than 1e-6
relative (min 1e-6), better = a gain from the tolerance, else its status. Files with a WORSE or no answer stay in keep/."""
import sys, os, random, itertools, subprocess, tempfile
from fractions import Fraction as F
from collections import Counter
n, seed, tags = int(sys.argv[1]), int(sys.argv[2]), [a.split("=", 1)[0] for a in sys.argv[3:]]
bins = dict(a.split("=", 1) for a in sys.argv[3:])
here = os.path.dirname(os.path.abspath(__file__)); keep = here + "/keep"; os.makedirs(keep, exist_ok=True)
def dec(f):
    f = F(f); s = "-" if f < 0 else ""; f = abs(f); k = 0
    while f.denominator != 1: f *= 10; k += 1
    return f"{s}{f.numerator}e-{k}" if k else f"{s}{f.numerator}"
def draw(r):
    m = r.randint(3, 8); sense = r.choice([1, -1]); sc = F(r.choice([1, 10, 100]))
    big = r.choice([0, 1, 1, 1]); K = r.choice([57, 31, 9, 123]) * 10 ** r.randint(3, 7); cK = F(r.randint(1, 999), 100)
    a = []
    for j in range(m):
        k = r.random()
        if k < .35: v = F(r.randint(1, 99), 10 ** r.randint(8, 11))
        elif k < .5: v = F(r.randint(1, 99), 10 ** r.randint(5, 8))
        else: v = F(r.randint(1, 99), 100)
        a.append(v if r.random() < .8 else -v)
    if r.random() < .3: a = [r.choice([a[0], a[-1]]) for _ in a]
    c = [F(r.randint(-90, 90), 10) for _ in a]; sub = [r.random() < .5 for _ in a]
    side = sum(v for v, s in zip(a, sub) if s) + (F(r.randint(0, 9), 10 ** r.randint(9, 11)) if r.random() < .3 else 0)
    # sum a x <= side, plus a second row on some columns now and then, which ends that they are singletons
    two = [(j, F(r.randint(1, 9))) for j in range(m) if r.random() < .3] if r.random() < .4 else []
    lim = F(r.randint(0, 12))
    best = None
    for x in itertools.product((0, 1), repeat=m):
        if sum(v for v, y in zip(a, x) if y) <= side and (not two or sum(v * x[j] for j, v in two) <= lim):
            z = sum(v for v, y in zip(c, x) if y); best = z if best is None or z < best else best
    s = sense
    L = ["NAME w", "ROWS", " N obj", f" {'L' if s > 0 else 'G'} r"] + ([" L q"] if two else []) + ["COLUMNS", " MARKER 'MARKER' 'INTORG'"]
    td = dict(two)
    order = list(range(m)); r.shuffle(order)
    for j in order:
        L += [f" x{j} obj {dec(c[j])}", f" x{j} r {dec(s * a[j] * sc)}"] + ([f" x{j} q {dec(td[j])}"] if j in td else [])
    if big: L += [f" K r {dec(-s * cK * sc)}"]
    L += [" MARKER 'MARKER' 'INTEND'", "RHS", f" RHS r {dec(s * sc * (side - (cK * K if big else 0)))}"] + ([f" RHS q {dec(lim)}"] if two else [])
    L += ["BOUNDS"] + [f" UP BND x{j} 1" for j in order] + ([f" UP BND K {K}"] if big else []) + ["ENDATA"]
    return "\n".join(L) + "\n", best
r = random.Random(seed); C = {t: Counter() for t in tags}; tmp = tempfile.mkdtemp(dir="/dev/shm")
for i in range(n):
    text, best = draw(r); f = f"{tmp}/m.mps"; open(f, "w").write(text)
    for t in tags:
        p = os.path.abspath(os.path.expanduser(bins[t]))
        for pre in ("on", "off") if "PRE" in os.environ else ("on",):
            open(tmp + "/o", "w").write("log_file = \nmip_rel_gap=0\nmip_abs_gap=0\ntime_limit=20\nthreads=1\n")
            o = subprocess.run([p, "--options_file", tmp + "/o", "--presolve", pre, f], capture_output=True, text=True, cwd=tmp).stdout
            st = ob = None
            for l in o.splitlines():
                w = l.split()
                if l.startswith("  Status"): st = " ".join(w[1:])
                if l.startswith("  Primal bound"): ob = float(w[2])
            if best is None: v = "ok-infeasible" if st == "Infeasible" else "point-of-infeasible" if st == "Optimal" else str(st)
            elif st != "Optimal": v = f"NO-{st}"
            else:
                d = ob - float(best); e = max(1e-6, 1e-6 * abs(float(best))); v = "WORSE" if d > e else "gain" if d < -e else "ok"
            C[t][pre + " " + v] += 1
            if v == "WORSE" or v.startswith("NO-"): open(f"{keep}/g{seed}-{i}-{t}-{pre}.mps", "w").write(text); print(f"g{seed}-{i}", t, pre, v, ob, float(best), flush=True)
for t in tags: print(t, dict(C[t]))
