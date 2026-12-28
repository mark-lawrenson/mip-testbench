"""How often would RULE-early-1's figures pass, if the new files behaved like the old ones? Draws n groups from the effects that oldfig.py wrote, and reads each draw as early_read.py does. Exploratory: one seed, 30 or 60 s in place of 120, older builds. power2.py JSON N SHARE: SHARE of the files are like those of the JSON, the rest don't change"""
import json, math, random, sys
E = json.load(open(sys.argv[1])); n = int(sys.argv[2]); share = float(sys.argv[3]); r = random.Random(5); K = list(E); m = len(E["first"]); hit = {(k, b): 0 for k in K for b in (1., 1.05)}; allthree = own = 0; S = 1500
for _ in range(S):
    pick = [r.randrange(m) if r.random() < share else None for _ in range(n)]; up = {}
    for k in K:
        w = [0. if i is None else E[k][i] for i in pick]; d = sorted(sum(r.choices(w, k=n)) / n for _ in range(400)); up[k] = math.exp(d[389])
        for b in (1., 1.05): hit[k, b] += up[k] < b
    allthree += all(u < 1 for u in up.values()); own += up["first"] < 1 and up["near"] < 1.05 and up["integral"] < 1.05
print(sys.argv[1:], {f"{k} below {b:g}": round(h / S, 2) for (k, b), h in hit.items()}, "all three below 1:", round(allthree / S, 2), "| first below 1, the others below 1.05:", round(own / S, 2))
