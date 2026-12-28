"""read_on_tours.py DIR: line 1 of CUT-79 on by default. DIR/tours.10301.jsonl to tours.10320.jsonl of `bench tours`, 20 models each, option off (baseline) against on.
A seed's figure is the geometric mean over its models of (LP iterations + 10) with the rows over without, as in read_tours.py. Met: 20 seeds of 20 models, no failed answer, and the whole 95% interval by t over the seeds is below 0.70"""
import json, math, sys
T19 = 2.0930; L = []; failed = []; short = []; ends = [0, 0]
for s in range(10301, 10321):
    try: X = [r for r in (json.loads(l) for l in open(f'{sys.argv[1]}/tours.{s}.jsonl') if l.startswith('{')) if r.get('event') == 'timing']
    except FileNotFoundError: X = []
    if len(X) != 20: short.append((s, len(X))); continue
    failed += [(s, r['instance'], r['states']) for r in X if any(q not in ('solved', 'unsolved', 'stopped') for q in r['states']) or None in r['lp_iterations']]
    q = [math.log((r['lp_iterations'][1] + 10) / (r['lp_iterations'][0] + 10)) for r in X if None not in r['lp_iterations']]; L.append(sum(q) / len(q))
    for k in (0, 1): ends[k] += sum(r['states'][k] == 'solved' for r in X)
if short or len(L) != 20: sys.exit(f'line 1: NOT READ, seeds without 20 models: {short}; failed answers {failed}')
m = sum(L) / 20; h = T19 * math.sqrt(sum((x - m) ** 2 for x in L) / 19 / 20); hi = math.exp(m + h)
print('by seed', ' '.join(f'{math.exp(x):.3f}' for x in L)); print(f'solved off:on {ends[0]}:{ends[1]} of 400, failed answers {failed}')
print(f'line 1: {math.exp(m):.3f} ({math.exp(m - h):.3f} to {hi:.3f}):', 'MISSED, a failed answer' if failed else 'MET' if hi < 0.70 else 'MISSED' if math.exp(m - h) > 0.70 else 'UNRESOLVED')
