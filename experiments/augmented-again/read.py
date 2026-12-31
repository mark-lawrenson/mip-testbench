"""read.py ROWS: the two lines of LINES-lp53.md"""
import collections, json, statistics as st, sys
R = collections.defaultdict(dict)
for r in map(json.loads, open(sys.argv[1])): R[r['f']][r['arm'], r['k']] = r
short = sum(len(v) for v in R.values()); n = 0; one = agree = True
for f, v in R.items():
    D, F = ([v[a, k] for k in range(3) if (a, k) in v] for a in 'DF')
    if len(D) < 3 or len(F) < 3: sys.exit(f'NOT READ: {f} has {len(D)} and {len(F)} solves')
    d = [r['wall'] for r in D]; q = st.median(b['wall'] / a['wall'] for a, b in zip(D, F)); noisy = max(d) > 1.2 * min(d)
    ok = [r['status'] == 'Optimal' and r['ran'] not in (None, 'Not run') and (not r['simplex'] or r['simplex'] < (r['crossover'] or 0)) for r in F]
    obj = [r['objective'] for r in D + F if r['status'] == 'Optimal']
    if len(obj) < 6 or max(obj) - min(obj) > 1e-6 * max(1, abs(obj[0])): agree = False
    if '-dfp-' in f: one &= all(ok)
    good = q <= .8 and all(r['status'] == 'Optimal' for r in D + F) and not noisy; n += good
    print('%-44s F/D %.3f%s  D %s  F %s  F simplex %s crossover %s  basis kept %s' % (f, q, ' UNREADABLE, D varies' if noisy else '', d, [r['wall'] for r in F], [r['simplex'] for r in F], [r['crossover'] for r in F], all(ok)))
if len(R) != 5 or sum('-dfp-' in f for f in R) != 2: sys.exit('NOT READ: files missing')
wrong = [r for v in R.values() for r in v.values() if (r['system'] or '').startswith('AS requested') != (r['arm'] == 'F')]
if wrong: sys.exit('NOT READ: an arm used the wrong system: ' + str(wrong[0]))
print('CHECK objectives agree and every solve is Optimal:', 'yes' if agree else 'NO, find the fault first')
print('LINE 1', 'MET' if one else 'MISSED'); print('LINE 2', 'MET' if n >= 3 else 'MISSED', f'({n} of 5)')
