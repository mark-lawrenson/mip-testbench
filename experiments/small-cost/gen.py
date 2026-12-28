"""gen.py N SEED NAME=HIGHS_PROGRAM... (PRE=1 in the environment: presolve on and off): MIPs in which every column follows from y >= 0 (no upper bound) and binaries z by a chain of equations, so the objective is
exactly value(z) + slope * y. The slope is drawn: exactly zero (costs that cancel, in decimals that doubles round), positive or negative of 1e-12 to 1e-8.
Negative: unbounded. Else the optimum is min over z at y = 0. Verdicts: ok, FALSE-OPTIMAL (unbounded model with an optimum), FALSE-UNBOUNDED (bounded
model called unbounded or infeasible), WORSE/BETTER (objective off by more than 1e-6 relative), or the status."""
import sys, os, random, itertools, subprocess, tempfile
from fractions import Fraction as F
from collections import Counter
n, seed, tags = int(sys.argv[1]), int(sys.argv[2]), [a.split("=", 1)[0] for a in sys.argv[3:]]
bins = dict(a.split("=", 1) for a in sys.argv[3:]); keep = os.path.dirname(os.path.abspath(__file__)) + "/keep"; os.makedirs(keep, exist_ok=True)
def dec(f):
    f = F(f); s = "-" if f < 0 else ""; f = abs(f); k = 0
    while f.denominator != 1:
        f *= 10; k += 1
        assert k < 200
    return f"{s}{f.numerator}e-{k}" if k else f"{s}{f.numerator}"
def draw(r):
    k = r.randint(1, 4); m = r.randint(1, 3); wide = r.random() < .5
    num = lambda: F(r.randint(1, 999), 10 ** r.randint(0, 3)) * (F(10) ** r.randint(-4, 2) if wide else 1)
    rows, val, sl = [], [], []   # x_i = side + a y + sum b z + sum e x_j
    for i in range(k):
        a = num() if r.random() < .7 or i == 0 else F(0); b = [F(r.randint(0, 9)) for _ in range(m)]; e = [num() if r.random() < .5 else F(0) for _ in range(i)]; side = F(r.randint(0, 99), 10)
        rows.append((a, b, e, side)); sl.append(a + sum(q * t for q, t in zip(e, sl)))
    c = [r.choice([-1, 1]) * num() for _ in range(k)]; cz = [F(r.randint(-90, 90), 10) for _ in range(m)]
    kind = r.choice("zzpn"); want = {"z": F(0), "p": F(1), "n": F(-1)}[kind] * F(r.randint(1, 99), 10) * F(10) ** r.randint(-12, -8)
    base = sum(q * t for q, t in zip(c, sl)); cy = want - base
    if kind != "z" and abs(want) < abs(base) * F(1, 10 ** 13): kind = "skip"
    best = None
    for z in itertools.product((0, 1), repeat=m):
        x = []
        for a, b, e, side in rows: x.append(side + sum(p * q for p, q in zip(b, z)) + sum(p * q for p, q in zip(e, x)))
        v = sum(p * q for p, q in zip(c, x)) + sum(p * q for p, q in zip(cz, z)); best = v if best is None or v < best else best
    L = ["NAME w", "ROWS", " N obj"] + [f" E r{i}" for i in range(k)] + ["COLUMNS"]; P = []
    for i in range(k):
        P.append([f" x{i} obj {dec(c[i])}", f" x{i} r{i} 1"] + [f" x{i} r{j} {dec(-rows[j][2][i])}" for j in range(i + 1, k) if rows[j][2][i]])
    P.append([f" y obj {dec(cy)}"] * (cy != 0) + [f" y r{i} {dec(-rows[i][0])}" for i in range(k) if rows[i][0]]); r.shuffle(P)
    for p in P: L += p
    L += [" M 'MARKER' 'INTORG'"]
    for j in range(m): L += [f" z{j} obj {dec(cz[j])}"] + [f" z{j} r{i} {dec(-rows[i][1][j])}" for i in range(k) if rows[i][1][j]]
    L += [" M 'MARKER' 'INTEND'", "RHS"] + [f" RHS r{i} {dec(rows[i][3])}" for i in range(k)] + ["BOUNDS"] + [f" UP BND z{j} 1" for j in range(m)] + [f" FR BND x{i}" for i in range(k) if r.random() < .3] + ["ENDATA"]
    return "\n".join(L) + "\n", kind, best
r = random.Random(seed); C = {t: Counter() for t in tags}; tmp = tempfile.mkdtemp(dir="/dev/shm"); f = tmp + "/m.mps"; open(tmp + "/o", "w").write("log_file = \nmip_rel_gap=0\nmip_abs_gap=0\ntime_limit=20\nthreads=1\n")
for i in range(n):
    text, kind, best = draw(r)
    if kind == "skip": continue
    open(f, "w").write(text)
    for t in tags:
        p = os.path.abspath(os.path.expanduser(bins[t]))
        for pre in ("on", "off") if "PRE" in os.environ else ("on",):
            o = subprocess.run([p, "--options_file", tmp + "/o", "--presolve", pre, f], capture_output=True, text=True, cwd=tmp).stdout; st = ob = None
            for l in o.splitlines():
                w = l.split()
                if l.startswith("  Status"): st = " ".join(w[1:])
                if l.startswith("  Primal bound"): ob = float(w[2])
            if st in ("Unbounded", "Primal infeasible or unbounded"): v = "ok" if kind == "n" else "FALSE-UNBOUNDED"
            elif st == "Optimal":
                d = ob - float(best); e = max(1e-6, 1e-6 * abs(float(best))); v = "FALSE-OPTIMAL" if kind == "n" else "WORSE" if d > e else "BETTER" if d < -e else "ok"
            else: v = str(st)
            C[t][kind + " " + pre + " " + v] += 1
            if v != "ok": open(f"{keep}/c{seed}-{i}.mps", "w").write(text)
            if v != "ok" and t == tags[-1]: print(f"c{seed}-{i}", kind, t, pre, v, ob, float(best), flush=True)
for t in tags: print(t, dict(sorted(C[t].items())))
