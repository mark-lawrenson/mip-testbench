"""read.py ROWS KNOWN: reads LINES-cut60.md. KNOWN: file, source, best known value (all models minimise)."""
import collections, json, math, sys
K = {l.split()[0]: (l.split()[1], float(l.split()[2])) for l in open(sys.argv[2])}; D = collections.defaultdict(dict)
for r in map(json.loads, open(sys.argv[1])):
    if r['limit'] == 600: D[r['file']][r['build'], r['seed']] = r
T975 = {1: 12.706, 2: 4.303, 3: 3.182, 4: 2.776, 5: 2.571, 6: 2.447, 7: 2.365}; num = lambda x: float(x) if x not in (None, '', 'none') else math.nan
def ci(v):
    m = sum(v) / len(v); s = math.sqrt(sum((x - m) ** 2 for x in v) / (len(v) - 1)) if len(v) > 1 else math.inf; h = T975.get(len(v) - 1, 2.3) * s / math.sqrt(len(v)) if len(v) > 1 else math.inf
    return math.exp(m), math.exp(m - h) if h < 700 else 0, math.exp(m + h) if h < 700 else math.inf
src = collections.defaultdict(list); good = set(); bad = []; half = []
for f, (source, best) in K.items():
    d = D[f]; S = sorted({s for _, s in d}); S = [s for s in S if ('P', s) in d and ('S', s) in d]
    if not S or all(d['S', s]['cuts'] == 0 for s in S) or any(d[b, s]['status'] is None for b in 'PS' for s in S): print('%-24s does not count: seeds %d, cuts %s, status %s' % (f, len(S), [d['S', s]['cuts'] for s in S], {d[k]['status'] for k in d})); continue
    pr = [num(r['primal']) for r in d.values()]; pr = [x for x in pr if math.isfinite(x)]; best = min([best] + pr)
    if math.isinf(best): print('%-24s does not count: no known value and no point' % f); continue
    e = 1e-6 * max(1, abs(best)); ended = all(d[b, s]['status'] == 'Optimal' for b in 'PS' for s in S)
    for (b, s), r in d.items():
        if num(r['dual']) > best + 10 * e: print('CONTRADICTION', f, b, s, r['dual'], best)
        if r['status'] == 'Infeasible': print('CONTRADICTION infeasible', f, b, s)
    q = (lambda r: float(r['it']) + 1) if ended else (lambda r: max(0.0, best - max(num(r['dual']), -1e30)) + e); v = [math.log(q(d['S', s]) / q(d['P', s])) for s in S]; m, lo, hi = ci(v); src[source].append(sum(v) / len(v))
    print('%-24s %-10s %-4s %.3f (%.3f to %.3f)  ended P %d S %d of %d  cuts %s  dual P %s S %s' % (f, source, 'it' if ended else 'gap', m, lo, hi, sum(d['P', s]['status'] == 'Optimal' for s in S), sum(d['S', s]['status'] == 'Optimal' for s in S), len(S), [d['S', s]['cuts'] for s in S], d['P', S[0]]['dual'], d['S', S[0]]['dual']))
    if hi < 1: good.add(source)
    if lo > 1 and m > 1.1: bad.append(f)
    if m <= .5: half.append(f)
v = [sum(x) / len(x) for x in src.values()]
if len(v) > 1: print('mean over %d sources %.3f (%.3f to %.3f)' % ((len(v),) + ci(v))); print('LINE 1', 'met' if ci(v)[2] < 1 and len(good) > 1 else 'MISSED', 'sources with an interval below 1:', sorted(good)); print('LINE 2', 'MISSED ' + ' '.join(bad) if bad else 'met'); print('at most half on:', half)
else: print('fewer than two sources count')
