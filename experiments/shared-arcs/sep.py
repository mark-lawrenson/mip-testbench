"""sep.py HIGHS MODEL OUT ROUNDS: adds the rows of CUT-73's third kind that the LP breaks, as text. Round 0 adds the row of the whole network alone.
Contract places into classes. The open binaries must join the classes that a demand spans, so the sum over binaries y of (classes that y touches - 1) y >= classes - components of the demand graph on the classes.
Proof: a flow column needs its binary, so open binaries join each demand's places. k classes in c components of the demand graph need joins that lower the components from k to at most c; y lowers them by at most its classes less 1.
Every such row is a consequence of the model's rows and integrality: no integer solution is cut off."""
import gzip, os, re, subprocess, sys, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from arcs import scan, comps
H, M, OUT, R = os.path.abspath(sys.argv[1]), sys.argv[2], os.path.abspath(sys.argv[3]), int(sys.argv[4]); net = {}; q = scan(M, net)
if not net.get('dem'): print('no demands that share arcs', q); sys.exit(3)
n, E, D = net['n'], net['ends'], net['dem'];
if os.environ.get('FAULT') == '4': E = {y: s for y, s in {tuple(s): (y, s) for y, s in E.items()}.values()} # a fault: binaries with the same ends count as one without an equation
text = (gzip.open if M.endswith('.gz') else open)(M, 'rt').read(); d = tempfile.mkdtemp()
def row(joined):
    c = comps(range(n), joined); K = set(c.values()); dem = [(c[g[0]], c[v]) for g in D for v in g[1:]]; e = {y: len({c[v] for v in s}) - 1 for y, s in E.items()}
    # only classes that hold a demand place count: others may stay alone
    if os.environ.get('FAULT') == '3': e = {y: min(v, 1) for y, v in e.items()} # a fault: one join a binary, however many classes it touches
    T = {v for p in dem for v in p}; k = comps(T, dem); return {y: v for y, v in e.items() if v > 0}, len(T) - len(set(k.values()))
def put(rows, p):
    lines = text.split('\n'); i = next(j for j, l in enumerate(lines) if l.startswith('COLUMNS')); col = {}
    for a, (e, b) in enumerate(rows):
        for y, v in e.items(): col.setdefault(y, []).append('    %s arcs%d %d' % (y, a, v))
    out = lines[:i] + [' G  arcs%d' % a for a in range(len(rows))]; sec = 'COLUMNS'; last = None; seen_rhs = False
    for l in lines[i:]:
        t = l.split()
        if sec == 'COLUMNS':
            c = t[0] if l[:1] in ' \t' and t and "'MARKER'" not in l else None
            if c != last and last in col: out += col.pop(last)
            last = c
        if l[:1] not in ' \t*' and t:
            if t[0] in ('RANGES', 'BOUNDS', 'ENDATA') and not seen_rhs: out += ([] if sec == 'RHS' else ['RHS']) + ['    RHS arcs%d %d' % (a, b) for a, (e, b) in enumerate(rows)]; seen_rhs = True
            sec = t[0]
        elif sec == 'RHS' and t and rhsname[0] is None: rhsname[0] = t[0] if len(t) % 2 else ''
        out.append(l)
    assert not col, 'binaries without entries'
    s = '\n'.join(out)
    if rhsname[0] not in (None, 'RHS'): s = re.sub(r'(?m)^    RHS (arcs\d+)', '    %s \\1' % rhsname[0], s)
    open(p, 'w').write(s)
def lp(p):
    open(d + '/o', 'w').write('solve_relaxation = true\nthreads = 1\nwrite_solution_to_file = true\nsolution_file = %s/s\n' % d); r = subprocess.run([H, '--options_file', d + '/o', p], cwd=d, capture_output=True, text=True).stdout
    z = re.findall(r'Objective value\s*:\s*(\S+)', r); s = open(d + '/s').read()
    if '# Columns' not in s: return None, {}
    c = s.split('# Columns')[1].split('\n# Rows')[0].split('\n')[1:]; return float(z[-1]) if z else None, {a.split()[0]: float(a.split()[1]) for a in c if a.strip()}
rhsname = [None]; have = {}; e, b = row([]); rows = [(e, b)] if b > 0 else []; have[tuple(sorted(e.items()))] = b; plain = d + '/m.mps'; open(plain, 'w').write(text); z0, y = lp(plain); zs = [z0]
for k in range(R + 1):
    new = 0
    if k:
        done = []; es = sorted(E, key=lambda v: -y.get(v, 0.0))
        for v in es:
            done += [(E[v][0], w) for w in E[v][1:]]; e, b = row(done)
            if b <= 0: break
            t = tuple(sorted(e.items()))
            if t not in have and b - sum(c * y.get(u, 0.0) for u, c in e.items()) > 1e-6: have[t] = b; rows.append((e, b)); new += 1
        if not new: break
    put(rows, OUT); z, y = lp(OUT); zs.append(z)
    if z is None: break
print('%s places %d binaries %d demands %d rows %d need %d LP %s' % (os.path.basename(M), n, len(E), len(D), len(rows), rows[0][1] if rows else 0, ' '.join('%.8g' % v if v is not None else 'none' for v in zs)))
