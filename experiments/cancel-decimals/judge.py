# judge.py FILE HEAD MASTER OTHER...: newly wrong, lost, shared and cured of HEAD against MASTER, by the decimals
import sys, collections
f, h, m, *o = sys.argv[1:]; R = {tuple(l.split()[:3]): l.split()[3:] for l in open(f)}
T = sorted({k[1:] for k in R if k[0] == h} & {k[1:] for k in R if k[0] == m}); W = lambda n, t: R.get((n,) + t, ['-'] * 6)[-1] == 'WRONG'
opt = lambda n, t: R[(n,) + t][1] == 'Optimal' and not W(n, t)
for n in (m, h, *o): print(n, dict(collections.Counter((R[(n,) + t][0], 'wrong' if W(n, t) else 'Optimal' if opt(n, t) else 'no answer') for t in T if (n,) + t in R)))
p = lambda L: (len(L), [' '.join(t) for t in L])
new = [t for t in T if W(h, t) and not W(m, t)]; print('NEWLY WRONG', *p(new)); [print('  ', *t, n, *R[(n,) + t]) for t in new[:40] for n in (m, h, *o) if (n,) + t in R]
print('LOST', *p([t for t in T if opt(m, t) and not opt(h, t)])); print('both Optimal, other value', *p([t for t in T if opt(m, t) and opt(h, t) and abs(float(R[(m,) + t][2]) - float(R[(h,) + t][2])) > max(1e-6, 1e-5 * abs(float(R[(m,) + t][2])))]))
S = [t for t in T if W(h, t) and W(m, t)]; print('SHARED', len(S), 'of which 1.16.1 too', sum(W('v1161', t) for t in S)); print('CURED', sum(W(m, t) and not W(h, t) for t in T), 'of which Optimal', sum(W(m, t) and opt(h, t) for t in T))
open('shared.txt', 'w').write(''.join(f"{' '.join(t)} {R[(h,) + t][1]} 1.16.1 {R.get(('v1161',) + t, ['-', '-'])[1]} {'WRONG' if W('v1161', t) else 'ok'}\n" for t in S))
