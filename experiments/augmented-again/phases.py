"""phases.py OUT: where the seconds go, D against F, median of three repeats. Exploratory, after the lines were read."""
import glob, math, re, statistics as st, sys, os, json
out = sys.argv[1]; R = [json.loads(l) for l in open(out + '/rows.jsonl')]; T = {}
one = lambda t, p, c=float: (lambda m: c(m[-1]) if m else None)(re.findall(p, t))
for r in R:
    t = open('%s/%s.%s.%d.log' % (out, r['f'], r['arm'], r['k'])).read()
    h = t.split('Factorisation statistics', 1)[1]; it = re.findall(r'(?m)^\s+(\d+)\s+\S+e[+-]\d+\s+\S+e[+-]\d+\s+\S+\s+\S+\s+\S+\s+([\d.]+)\s*$', h.split('Interior point solve')[0])
    T.setdefault((r['f'], r['arm']), []).append(dict(analyse=one(t, r'Analyse time:\s+([\d.]+)'), flops=one(t, r'Flops:\s+(\S+)'), s0=one(t, r'(?m)^\s+0\s+\S+ (?:Ph1|Pr): .* ([\d.]+)s\s*$'), start=(one(t, r'(?m)^\s+0\s+\S+ (?:Ph1|Pr): .* ([\d.]+)s\s*$') or 0), nnz=one(t, r'(?m)^Nnz:\s+(\S+)'), n=max(int(i) for i, _ in it), first=it and float(it[0][1]), last=it and float(it[-1][1]), hipo=one(t, r'HiPO runtime:\s+([\d.]+)'), run=one(t, r'HiGHS run time\s*:\s*([\d.]+)'), wall=r['wall'], simplex=r['simplex']))
m = lambda k, x: st.median(v[x] for v in T[k]); g = []
for f in sorted({k[0] for k in T}):
    print(f)
    for a in 'DF':
        k = f, a; ip = m(k, 'last') - m(k, 'first')
        print('  %s flops %.1e nnz %.1e analyse %.2f  hipo iterations %d in %.1f s = %.3f s each  after them (IPX, crossover) %.1f  after HiPO (simplex, postsolve) %.1f  total %.1f  first simplex line at %.1f' % (a, m(k, 'flops'), m(k, 'nnz'), m(k, 'analyse'), m(k, 'n'), ip, ip / m(k, 'n'), m(k, 'hipo') - m(k, 'last'), m(k, 'run') - m(k, 'hipo'), m(k, 'run'), m(k, 'start')))
    g.append(math.log(st.median(y['wall'] / x['wall'] for x, y in zip(T[f, 'D'], T[f, 'F']))))
print('geomean F/D %.3f' % math.exp(sum(g) / len(g)))
