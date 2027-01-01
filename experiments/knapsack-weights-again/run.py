"""run.py HIGHS MODELDIR ROWS COUNT: LINES-pre29.md. Both arms of a model one after the other, the first one alternating. Finished solves are kept"""
import json, os, re, subprocess, sys, tempfile, time
hb, d, out, count = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
have = {(r["model"], r["arm"]) for r in map(json.loads, open(out))} if os.path.exists(out) else set(); o = open(out, "a")
for i in range(count):
    for f in "bpk", "vbp":
        for arm in ("plain", "raised") if i % 2 == 0 else ("raised", "plain"):
            m = "%s-%d" % (f, i)
            if (m, arm) in have: continue
            t = tempfile.mkdtemp(); open(t + "/o", "w").write("threads = 1\nmip_rel_gap = 0\nmip_abs_gap = 0\nrandom_seed = %d\n" % (2900 + i)); b = time.time()
            x = subprocess.run([hb, "--options_file", t + "/o", "--time_limit", "60", "%s/%s.%s.mps" % (d, m, arm)], capture_output=True, text=True, cwd=t).stdout; x = x[x.rfind("Solving report"):]
            g = lambda p: (lambda q: q[1] if q else None)(re.search(p, x))
            o.write(json.dumps({"model": m, "arm": arm, "status": g(r"\n\s+Status\s+(.+)"), "primal": g(r"Primal bound\s+(\S+)"), "dual": g(r"Dual bound\s+(\S+)"), "nodes": g(r"\n\s+Nodes\s+(\d+)"), "it": g(r"LP iterations\s+(\d+)"), "sec": round(time.time() - b, 2)}) + "\n"); o.flush()
