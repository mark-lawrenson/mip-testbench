"""prepare.py CHECKOUT: writes the lists of RULE-early-1 from experiments/dev-draw of a mip-torture checkout. It refuses a name that banned.txt, holdout-stems.txt or long-wide.txt of that checkout has. It never opens the held-back list: the job's preflight compares the names with it.
  develop.files   the 30 names
  order.files     the order in which HEUR-71's files are chosen: those 30, then first-order.files without the ten energy models that the draw could take, and without files that MIPLIB gives as infeasible or unbounded
  best-early.tsv  name, MIPLIB group, source, best value or nothing"""
import math, sys
A = ".."; ENERGY = "sing5 sing11 sing17 uccase7 uccase10 hgms30 hgms62 ofi ofi2 minutedispatchstrategy".split()
rows = lambda p: [l.rstrip("\n").split("\t") for l in open(p, encoding="utf-8")]
D = sys.argv[1] + "/experiments/dev-draw"; C = {w[0]: w for w in rows(f"{D}/collection.tsv")[1:]}; K = {w[0]: w for w in rows(f"{A}/best-corrected.tsv")}; Q = {w[0]: w for w in rows(f"{A}/first53/best71.tsv")}
S = {w[1]: w for w in (l.split() for l in open(f"{A}/first53/miplib2017-v38.solu")) if len(w) > 1}
dev = [l.split()[0] for l in open(f"{D}/develop.txt") if l.strip() and l[0] != "#"]; assert len(dev) == len(set(dev)) == 30, len(dev)
mine = [l.split()[0] for l in open(f"{A}/first53/first-order.files")]; assert not set(dev) & set(mine) - set(ENERGY)
def number(x):
    try: return math.isfinite(float(x))
    except ValueError: return False
def value(f):
    if f in Q and Q[f][2] != "none": return Q[f][1:4]
    g = C[f][9] if f in C and C[f][9] not in ("–", "") else K[f][1] if f in K else Q[f][1] if f in Q else f
    if f in K and K[f][3] in ("Infeasible", "Unbounded"): return [K[f][1], K[f][3], ""]
    if f in K and number(K[f][3].strip("*")): return [K[f][1], "corrected", K[f][3].strip("*")]
    if f in S and S[f][0] in ("=opt=", "=best="): return [g, "solu", S[f][2]]
    if f in S and S[f][0] in ("=inf=", "=unbd="): return [g, S[f][0].strip("="), ""]
    return [g, "collection", C[f][10]] if f in C and number(C[f][10]) else [g, "none", ""]
V = {f: value(f) for f in dict.fromkeys(dev + mine)}; none = {f for f, v in V.items() if v[1] in ("infeasible", "Infeasible", "Unbounded", "inf", "unbd")}
order = dev + [f for f in mine if f not in ENERGY and f not in dev]; order = [f for f in order if f not in none]
entries = lambda f: [l.split()[0].lower() for l in open(f"{sys.argv[1]}/batteries/{f}") if l.strip() and l[0] != "#"]
closed = set(entries("banned.txt")) | set(entries("long-wide.txt")); stems = tuple(entries("holdout-stems.txt"))
bad = [f for f in dev + mine if f.lower() in closed or f.lower().startswith(stems)]
if bad: sys.exit(f"{len(bad)} names are on a list that no run may use")
open("develop.files", "w").write("".join(f + "\n" for f in dev if f not in none)); open("order.files", "w").write("".join(f + "\n" for f in order))
open("best-early.tsv", "w").write("".join("\t".join([f, *(V[f] if f not in none else [V[f][0], V[f][1], ""])]) + "\n" for f in V))
print(len(dev), "develop,", len(order), "in order; passed over as infeasible or unbounded:", sorted(none), "| develop without a value:", [f for f in dev if not V[f][2]], "| all without:", sum(not v[2] for v in V.values()))
