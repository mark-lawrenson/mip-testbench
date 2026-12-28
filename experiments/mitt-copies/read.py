"""read.py OUT FILES LONG [--rows]: the ratio of times, head over 1.16.1, on originals, shuffled copies and presolved copies, and the two steps.
A unit is one file at one seed: six solves. It counts in the first reading if all six end with an answer and the answers agree.
The second reading takes every unit whose answers don't contradict each other, with a stopped solve at the limit."""
import math, random, re, sys
from collections import defaultdict
from pathlib import Path
from statistics import mean, median, stdev
rows = '--rows' in sys.argv; out, files, long = [z for z in sys.argv[1:] if z != '--rows']; F = Path(files).read_text().split(); LONG = set(Path(long).read_text().split()); LIMIT = 300
ARMS, BUILDS = ('original', 'shuffled', 'presolved'), ('head', 'up')
def solve(p):
    t = p.read_text(errors='replace'); g = lambda e: (re.findall(e, t, re.M) or [None])[-1]
    st, tm, ob, ex = g(r'^  Status +(.+?) *$'), g(r'^  Timing +([\d.]+)'), g(r'^  Primal bound +(\S+)'), g(r'^exit (\S+) wall')
    # HiGHS exits 0 on an answer and 1 at a limit
    if st in ('Optimal', 'Infeasible') and ex == '0' and tm: return st, float(tm), float(ob) if st == 'Optimal' else math.inf
    if st == 'Time limit reached' and ex in ('0', '1') and tm: return 'limit', LIMIT, None
    if ex == 'killed': return 'limit', LIMIT, None
    return 'fault', None, None
def agree(a, b): return a == b or (math.isfinite(a) and math.isfinite(b) and abs(a - b) <= max(1e-6, 1e-5 * max(abs(a), abs(b))))
S = {}; seeds = set(); extra = []
for p in Path(out).glob('*.log'):
    m = re.fullmatch(r'(.+)\.(original|shuffled|presolved)\.(head|up)\.s(\d+)\.log', p.name)
    if not m or m[1] not in F: extra.append(p.name); continue
    S[m[1], int(m[4]), m[2], m[3]] = solve(p); seeds.add(int(m[4]))
seeds = sorted(seeds); whole, some, limits, bad, none = [], [], defaultdict(int), [], set()
for f in F:
    for s in seeds:
        u = {(a, b): S.get((f, s, a, b)) for a in ARMS for b in BUILDS}
        if not u['presolved', 'head'] and not u['presolved', 'up'] and all(u[a, b] for a in ARMS[:2] for b in BUILDS): none.add(f); continue
        if any(v is None or v[0] == 'fault' for v in u.values()): bad.append((f, s, 'fault or missing: ' + ', '.join(f'{a} {b}' for (a, b), v in u.items() if v is None or v[0] == 'fault'))); continue
        ends = {k: v[2] for k, v in u.items() if v[0] != 'limit'}
        if any(not agree(p, q) for p in ends.values() for q in ends.values()): bad.append((f, s, 'ANSWERS DIFFER: ' + ', '.join(f'{a} {b} {v}' for (a, b), v in ends.items()))); continue
        for k, v in u.items(): limits[k] += v[0] == 'limit'
        some.append((f, s, u)); whole += [(f, s, u)] if len(ends) == 6 else []
def interval(v):
    r = random.Random(1); n = len(v); d = sorted(mean(r.choices(v, k=n)) for _ in range(10000)); return math.exp(d[250]), math.exp(d[9749])
def show(name, by):
    v = [mean(z) for z in by.values()]
    if len(v) < 5: print(f'  {name}: {len(v)} files, not read'); return None
    lo, hi = interval(v); print(f'  {name}: {math.exp(mean(v)):.3f} ({lo:.3f} to {hi:.3f}), median {math.exp(median(v)):.3f}, {len(v)} files, {sum(len(z) for z in by.values())} pairs'); return 'moves up' if lo > 1 else 'moves down' if hi < 1 else 'no move shown'
def collect(units, value):
    by = defaultdict(list)
    for f, s, u in units: by[f].append(value(u))
    return by
def reading(units, shift, only=None):
    units = [z for z in units if only is None or z[0] in only]; L = lambda u, a, b: math.log(u[a, b][1] + shift); R = lambda u, a: L(u, a, 'head') - L(u, a, 'up'); say = []
    show('ratio on originals', collect(units, lambda u: R(u, 'original'))); show('ratio on shuffled copies', collect(units, lambda u: R(u, 'shuffled')))
    show("ratio on shuffled and presolved copies, AN ESTIMATE OF WHAT MITTELMANN'S TABLES WILL SHOW", collect(units, lambda u: R(u, 'presolved')))
    say.append(show('step 1, shuffled over original', collect(units, lambda u: R(u, 'shuffled') - R(u, 'original'))))
    say.append(show('step 2, presolved over shuffled', collect(units, lambda u: R(u, 'presolved') - R(u, 'shuffled'))))
    show('both steps', collect(units, lambda u: R(u, 'presolved') - R(u, 'original')))
    for b in BUILDS: show(f"{b}'s own time, shuffled over original", collect(units, lambda u: L(u, 'shuffled', b) - L(u, 'original', b))); show(f"{b}'s own time, presolved over shuffled", collect(units, lambda u: L(u, 'presolved', b) - L(u, 'shuffled', b)))
    return say
print(f'{len(S)} logs, {len(F)} files, seeds {seeds}, {len(whole)} units with six answers, {len(some)} without a fault; other logs: {extra}')
print('without a presolved copy, so in no figure:', sorted(none)); [print('OUT', *b) for b in bad]
print('stopped at the limit:', {f'{a} {b}': n for (a, b), n in sorted(limits.items()) if n})
if len({b[0] for b in bad}) > 5: raise SystemExit('NO READING: more than five files have a fault')
print('\nFIRST READING, shift 1 s: units with six answers'); one = reading(whole, 1)
print('\nSECOND READING, shift 1 s: a stopped solve at the limit'); two = reading(some, 1)
print('\nLINES'); [print(f'  {i}. {n}:', p if p == q else f'NO ANSWER, the two readings differ ({p}; {q})') for i, n, p, q in zip((1, 2), ('shuffling and our ratio', "SCIP's presolve and our ratio"), one, two)]
print('\nBESIDE THEM, without a line')
for n, u, k, o in (('shift 0.1 s', whole, .1, None), ('shift 10 s, as Mittelmann scores', some, 10, None), ('the long files', whole, 1, LONG), ('the others', whole, 1, set(F) - LONG)): print(n); reading(u, k, o)
sd = [stdev(v) for v in collect(whole, lambda u: math.log(u['original', 'head'][1] + 1) - math.log(u['original', 'up'][1] + 1)).values() if len(v) > 1]
if sd: print(f'spread of an original pair over seeds: {math.sqrt(mean(z * z for z in sd)):.3f}')
if rows:
    for f, s, u in some: print(f, s, *(f'{a}:' + '/'.join(('>' if u[a, b][0] == 'limit' else '') + f'{u[a, b][1]:.2f}' for b in BUILDS) for a in ARMS))
