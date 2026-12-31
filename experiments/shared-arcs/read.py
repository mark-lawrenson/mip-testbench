"""read.py ROWS KNOWN: the reading of LINES-arcs.md with amendment 1. KNOWN: file, source, value of the collection or INF (all models minimise)."""
import collections, json, math, sys
K = {l.split()[0]: (l.split()[1], float(l.split()[2])) for l in open(sys.argv[2])}; D = collections.defaultdict(dict)
for r in map(json.loads, open(sys.argv[1])): D[r['file']][r['build'], r['seed']] = r
T = {1: 12.706, 2: 4.303, 3: 3.182, 4: 2.776}; num = lambda x: float(x) if x not in (None, '', 'none') else math.nan
SEEDS = sorted({s for d in D.values() for _, s in d}); src = collections.defaultdict(list); below = collections.defaultdict(list); bad = []; wrong = []; ENDED = ('Optimal', 'Solution limit reached')
for f, (source, coll) in K.items():
    d = D[f]; pr = [x for x in (num(r['primal']) for r in d.values()) if math.isfinite(x)]; du = [(num(r['dual']), k) for k, r in d.items() if math.isfinite(num(r['dual']))]; best = min(pr + [coll]); e = 1e-6 * max(1, abs(best)) if math.isfinite(best) else 0
    if pr and du and max(du)[0] > min(pr) + 1e-6 * max(1, abs(min(pr))): wrong.append((f, max(du), min(pr)))
    if any(r['status'] == 'Infeasible' for r in d.values()): wrong.append((f, 'Infeasible'))
    if math.isfinite(coll) and du and max(du)[0] > coll + 1e-5 * max(1, abs(coll)): print('NOTE a bound lies above the collection\'s value', f, max(du), coll)
    if not any(b == 'S' for b, _ in d): print('%-20s does not count: S adds no row' % f); continue
    miss = [(b, s) for s in SEEDS for b in 'PS' if (b, s) not in d or d[b, s]['status'] not in ENDED or not math.isfinite(num(d[b, s]['dual']))]
    if miss: print('%-20s does not count: root not ended in %s' % (f, [(b, s, d.get((b, s), {}).get('status')) for b, s in miss])); continue
    if not math.isfinite(best): print('%-20s does not count: no value known and no point' % f); continue
    gap = lambda r: abs(best - num(r['dual'])) + e; v = [math.log(gap(d['S', s]) / gap(d['P', s])) for s in SEEDS]; n = len(v); m = sum(v) / n; h = T[n - 1] * math.sqrt(sum((x - m) ** 2 for x in v) / (n - 1) / n); lo, hi = math.exp(m - h), math.exp(m + h)
    print('%-20s %-10s %.3f (%.3f to %.3f)  best %.8g%s  dual P %s S %s' % (f, source, math.exp(m), lo, hi, best, '' if math.isfinite(coll) else ' from these runs', d['P', SEEDS[0]]['dual'], d['S', SEEDS[0]]['dual']))
    src[source].append(m); below[source].append(hi < 1)
    if lo > 1 and math.exp(m) > 1.10: bad.append(f)
R = {k: math.exp(sum(v) / len(v)) for k, v in src.items()}; print('sources', {k: round(v, 3) for k, v in R.items()}); win = [k for k, v in R.items() if v <= .5 and any(below[k])]
print('LINE 1', 'met' if len(win) >= 2 else 'MISSED', win); print('LINE 2', 'MISSED %s' % bad if bad else 'met'); print('LINE 3', 'MISSED %s' % wrong if wrong else 'met')
