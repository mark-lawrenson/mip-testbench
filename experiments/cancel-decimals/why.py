# KIT=DIR why.py LIST OUT SECONDS BIN (KIT: the folder real-point of real-point-kit-4.tgz): for each line "text presolve value" (value: what master, BIN, calls optimal) look first at the POINT of BIN, by the rule of the
# real-point kit: the integers rounded, the other columns free, in exact arithmetic on the DECIMALS. "wrongpoint": it misses a row or bound by more than 1e-6
# (the smallest tolerance that it needs is printed), so the answer is wrong, whatever its value. "nopoint": BIN gave none in 30 s. Only for the others ask z3:
#   better: is there a point below value - tol?   reach: is there one at or below value + tol?   tol = max(1e-6, 1e-5 |value|), the kernel's
# right = no better point and reachable; toohigh = a better point exists; toolow = value can't be reached; open = z3 doesn't decide in time
import sys, os
import z3 # needs the package z3-solver on PYTHONPATH, so run it without -I
from multiprocessing import Pool
K = os.path.dirname(os.path.abspath(__file__)); LST, OUT, SEC, BIN = sys.argv[1:5]
sys.argv = ['planted.py', '/dev/null', '1', '1']; s = open(K + '/planted.py').read(); __file__ = K + '/planted.py'; exec(s[:s.index('def task(')])
def parse(s):
    sec = ''; typ = {}; A = {}; rhs = {}; rng = {}; lo = {}; up = {}; ints = set(); I = False
    for l in s.split('\n'):
        t = l.split()
        if not t: continue
        if l[0] != ' ': sec = t[0]; continue
        if sec == 'ROWS': typ[t[1]] = t[0]
        elif sec == 'COLUMNS':
            if 'MARKER' in l: I = 'INTORG' in l; continue
            if t[0] not in lo: lo[t[0]] = F(0); up[t[0]] = None
            if I: ints.add(t[0])
            for a, b in zip(t[1::2], t[2::2]): A.setdefault(a, []).append((t[0], F(b)))
        elif sec == 'RHS':
            for a, b in zip(t[1::2], t[2::2]): rhs[a] = F(b)
        elif sec == 'RANGES': raise Exception('ranges')
        elif sec == 'BOUNDS':
            k, c = t[0], t[2]
            if k == 'FR': lo[c] = up[c] = None
            elif k == 'MI': lo[c] = None
            elif k == 'PL': up[c] = None
            elif k == 'BV': lo[c], up[c] = F(0), F(1)
            else:
                if k in ('LO', 'FX'): lo[c] = F(t[3])
                if k in ('UP', 'FX'): up[c] = F(t[3])
    return typ, A, rhs, lo, up, ints
import subprocess, tempfile, importlib.util
spec = importlib.util.spec_from_file_location('kit4', os.environ['KIT'] + '/real_point.py'); kit = importlib.util.module_from_spec(spec); spec.loader.exec_module(kit)
def needs(m, p):  # the smallest tolerance with which some real point has the integers of BIN's answer, and the answer's status
    with tempfile.TemporaryDirectory(dir='/dev/shm') as d:
        open(d + '/m.mps', 'w').write(m); open(d + '/o', 'w').write(f'threads = 1\npresolve = {p}\nrandom_seed = 0\nmip_rel_gap = 0\nmip_abs_gap = 0\ntime_limit = 30\nlog_file = /dev/null\n')
        o = subprocess.run([BIN, '--options_file', d + '/o', '--solution_file', d + '/s', d + '/m.mps'], capture_output=True, text=True, errors='replace').stdout
        if '  Status            Optimal' not in o: return None
        b = open(d + '/s').read().split('# Columns')[1].split('# Rows')[0]; x = {l.split()[0]: F(l.split()[1]) for l in b.split('\n')[1:] if len(l.split()) == 2}; rows, cols = kit.read(d + '/m.mps')
    return kit.smallest_tolerance(rows, cols, {j: F(round(x[j])) for j in cols if cols[j][0]})
q = lambda f: z3.Q(f.numerator, f.denominator)
def ask(M, limit, strict):
    typ, A, rhs, lo, up, ints = M; S = z3.Solver(); S.set('timeout', int(SEC) * 1000); X = {c: z3.Int(c) if c in ints else z3.Real(c) for c in lo}
    R = lambda c: z3.ToReal(X[c]) if c in ints else X[c]
    for r, k in typ.items():
        a = z3.Sum([q(v) * R(c) for c, v in A.get(r, [])] or [z3.RealVal(0)]); b = q(rhs.get(r, F(0)))
        if k == 'N': S.add(a < q(limit) if strict else a <= q(limit))
        else: S.add(a == b if k == 'E' else a <= b if k == 'L' else a >= b)
    for c in lo:
        if lo[c] is not None: S.add(R(c) >= q(lo[c]))
        if up[c] is not None: S.add(R(c) <= q(up[c]))
    return str(S.check())
def go(l):
    t, p, v = l.split()[:3]; m, kind, z = text(t); v = F(v); tol = max(F(1, 10**6), abs(v) / 10**5); M = parse(m); n = needs(m, p)
    if n is None or n > F(1, 10**6): return f'{t} {p} {kind} {float(v):.12g} planted {z:.12g} needs ' + ('- - nopoint' if n is None else f'{float(n):.3g} - wrongpoint')
    b = ask(M, v - tol, True); r = 'sat' if F(z) <= v + tol else ask(M, v + tol, False)
    c = 'toohigh' if b == 'sat' else 'toolow' if r == 'unsat' else 'right' if b == 'unsat' and r == 'sat' else 'open'
    return f'{t} {p} {kind} {float(v):.12g} planted {z:.12g} needs {float(n):.3g} better {b} reach {r} {c}'
if __name__ == '__main__':
    with Pool(4) as ex, open(OUT, 'w') as f:
        for r in ex.imap_unordered(go, [l for l in open(LST) if l.strip()]): print(r, file=f, flush=True)
