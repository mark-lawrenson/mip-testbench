"""read.py ROWS COUNT: reads LINES-pre29.md once"""
import json, math, statistics as st, sys
R = {(r["model"], r["arm"]): r for r in map(json.loads, open(sys.argv[1]))}; n = int(sys.argv[2])
T = {.95: 2.0010, .975: 2.3022}  # t quantiles with 59 degrees of freedom, two-sided
lack = [(f, i, a) for f in ("bpk", "vbp") for i in range(n) for a in ("plain", "raised") if ("%s-%d" % (f, i), a) not in R]
if lack: sys.exit("%d solves are missing" % len(lack))
L = {}; N = {}
for f in ("bpk", "vbp"):
    v = []; w = []; ends = [0, 0]; both = one = 0
    for i in range(n):
        p, r = (R["%s-%d" % (f, i), a] for a in ("plain", "raised")); e = [x["status"] == "Optimal" for x in (p, r)]
        for x in (p, r):
            if x["status"] not in ("Optimal", "Time limit reached") or x["it"] is None: sys.exit("STOP: %s" % x)
        if all(e) and abs(float(p["primal"]) - float(r["primal"])) > 1e-6 * max(1, abs(float(p["primal"]))): sys.exit("STOP, THE OPTIMA DIFFER: %s %s" % (p, r))
        a, b = int(p["it"]), int(r["it"]); ends[0] += e[0]; ends[1] += e[1]
        if not any(e): b = a
        elif not e[1]: b = max(a, b)
        v.append(math.log((b + 100) / (a + 100))); w.append(math.log((int(r["nodes"]) + 10) / (int(p["nodes"]) + 10)))
    L[f] = v; m, s = st.mean(v), st.stdev(v) / n ** .5; ci = lambda q: "%.3f (%.3f to %.3f)" % tuple(math.exp(m + z * T[q] * s) for z in (0, -1, 1))
    print("%s: LP iterations %s, at 97.5%% %s; nodes %.3f; finished plain %d, raised %d of %d; above 1.25: %d, below 0.8: %d" % (f, ci(.95), ci(.975), math.exp(st.mean(w)), *ends, n, sum(x > math.log(1.25) for x in v), sum(x < math.log(.8) for x in v)))
m = (st.mean(L["bpk"]) + st.mean(L["vbp"])) / 2; s = math.hypot(*(st.stdev(L[f]) / n ** .5 for f in L)) / 2; hi = math.exp(m + 2.0010 * s)
print("LINE, both kinds weighted alike: %.3f (%.3f to %.3f): %s" % (math.exp(m), math.exp(m - 2.0010 * s), hi, "MET" if hi < 1 else "MISSED"))
