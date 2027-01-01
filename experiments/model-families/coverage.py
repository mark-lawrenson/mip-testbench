# Writes coverage.md, the map of model families, and prints its counts. Run: python3 coverage.py
# The sizes of MIPLIB files come from its public table, only for files that `mip-torture permitted` passes.
import json, re, statistics as st, sys, os
H = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, H); sys.dont_write_bytecode = True
load = lambda name: json.load(open(f'{H}/data/{name}.json'))
from families import F, LP
from sources import M as CAT
from trawl_mip import NEW, MIPLIB, NEWLP, CODE
groups, stats, dims, PAPERS = load('miplib_groups'), load('miplib_sizes'), load('draws'), load('papers')
at = {g: f for f, gs in MIPLIB.items() for g in gs.split()}
names = {v[0] for _, vs in F for v in vs} | {n[1] for n in NEW}
assert not (set(MIPLIB) - names - {'Not placed'}), set(MIPLIB) - names - {'Not placed'}
assert not ({v[0] for _, vs in F for v in vs} & {n[1] for n in NEW})
placed = [x for x in groups if at.get(x['group'], 'Not placed') != 'Not placed']
print('MIPLIB groups', len(groups), 'files', sum(x['files'] for x in groups), 'in a family', len(placed), 'files', sum(x['files'] for x in placed),
      'not placed', sum(at.get(x['group']) == 'Not placed' for x in groups), 'say nothing', sum(x['group'] not in at and not x['says'] for x in groups), file=sys.stderr)
print('UNASSIGNED', [x['group'] for x in groups if x['group'] not in at and x['says']], file=sys.stderr)
print('no such group', sorted(set(at) - {x['group'] for x in groups}), file=sys.stderr)
real = {}
for x in stats:
    f = at.get(x['group'] if x['group'] not in ('–', '-', '') else x['name'])
    if f and f != 'Not placed': real.setdefault(f, []).append(x)
k = lambda n: str(n) if n < 1000 else (f'{n/1000:.1f}k' if n < 10000 else f'{n/1000:.0f}k' if n < 1e6 else f'{n/1e6:.1f}M')
def shown(f):
    v = sorted(real.get(f, []), key=lambda x: x['nnz'])
    if not v: return 'None found yet'
    pick = [v[len(v) // 2]] + ([v[-1]] if len(v) > 1 and v[-1]['name'] != v[len(v) // 2]['name'] else [])
    return '; '.join(f"[{x['name']}](https://miplib.zib.de/instance_details_{x['name']}.html) {k(x['rows'])} × {k(x['cols'])}, {k(x['bins'] + x['ints'])} integer, {k(x['nnz'])} nonzeros, {x['status']}" for x in pick)
def shown_or_paper(f):
    s = shown(f)
    return PAPERS.get(f, s) if s == 'None found yet' else s
def draws(f):
    d = dims.get(CODE.get(f, ''))
    if not d: return '–'
    r = lambda n: f'{k(d[n][1])} ({k(d[n][0])}–{k(d[n][2])})'
    t = f"{d['seconds']:.1f} s" if d['seconds'] >= .05 else 'under 0.1 s'
    return f"{r('rows')} × {r('cols')}, {r('ints')} integer, {r('nnz')} nonzeros; {t}, {d['solved']} of {d['models']} in 30 s"
CP = {'o': ('OR-Library', 'https://people.brunel.ac.uk/~mastjjb/jeb/info.html'), 'g': ('GAMS library', 'https://www.gams.com/latest/gamslib_ml/libhtml/'), 'w': ("Williams' textbook", 'https://www.wiley.com/en-us/Model+Building+in+Mathematical+Programming%2C+5th+Edition-p-9781118443330'), 'q': ('QOBLIB', 'https://arxiv.org/abs/2504.03832')}
def source(name, data):
    o = [f'[{a}]({u})' + (' (reserved)' if q == 'held' else '') for a, u, q in data][:2]
    for part in CAT.get(name, '').split(';'):
        c, _, v = part.strip().partition(':')
        if len(o) >= 2 or not v.strip(): continue
        if c == 'c': n = v.split()[0]; o.append(f'[CSPLib {n}](https://www.csplib.org/Problems/prob{int(n):03d}/)')
        else: o.append(f'[{CP[c][0]}]({CP[c][1]})')
    return ', '.join(o) or 'None listed'
# The generators, as the testbench registers them.
MAIN = set()
for table in re.findall(r'APPLICATIONS: \[.*?\] = \[(.*?)\n\];', open(f'{H}/../../crates/mip-torture/src/application/mod.rs').read(), flags=re.S):
    MAIN |= set(re.findall(r'\(\s*"([^"]+)"', table))
def status(name, plan, gen):
    c = CODE.get(name)
    if c in MAIN: return 'Open generator'
    return {'draw': 'May be closed', 'hold': 'Waits for the draw', 'files': 'Missing, public files only', 'follow': 'May be closed'}.get(plan, 'Open generator' if gen == 'exists' else 'Being written')
rows, count = {}, {}
for g, vs in F:
    for v in vs:
        s = status(v[0], v[2], v[3]); count[s] = count.get(s, 0) + 1
        rows.setdefault(g, []).append((v[0], s, v[5], shown_or_paper(v[0]), draws(v[0]), source(v[0], v[6])))
for g, n, who, hard, kin, src in NEW:
    s = status(n, 'hold' if kin else '', ''); count[s] = count.get(s, 0) + 1
    rows[g].append((n, s, hard, shown_or_paper(n), draws(n), ', '.join(f'[{a}]({u})' for a, u in src[:2])))
lp, lc = [], {}
for v in LP:
    s = {'open': 'Open generator', 'draw': 'May be closed', 'follow': 'May be closed'}[v[3]]; lc[s] = lc.get(s, 0) + 1
    lp.append((v[1], s, v[6], 'To come', 'To come', source(v[1], v[7])))
for n, s, hard, src in NEWLP:
    s = 'Open generator' if s in MAIN else s; lc[s] = lc.get(s, 0) + 1; lp.append((n, s, hard, 'To come', '–', (f'[{src[0]}]({src[1]})' if isinstance(src, tuple) else f'[source]({src})') if src else 'None with a size yet'))
from families import LP_CODE
lpcode = {LP_CODE[v[1]] for v in LP if v[1] in LP_CODE} | {n[1] for n in NEWLP}
unlisted = MAIN - set(CODE.values()) - lpcode; assert not unlisted, unlisted  # every generator on main has a row
both = [(f, st.median(x['cols'] for x in real[f]), dims[CODE[f]]['cols'][1], st.median(x['nnz'] for x in real[f]), dims[CODE[f]]['nnz'][1]) for f in real if CODE.get(f) in dims]
ratio = sorted((c / d, f, c, d) for f, c, d, *_ in both)
summary = dict(mip=sum(count.values()), count=count, lp=sum(lc.values()), lc=lc, both=len(both), ten=sum(r[0] >= 10 for r in ratio), smaller=sum(r[0] > 1 for r in ratio), median=st.median(r[0] for r in ratio), top=[(f, int(c), d) for _, f, c, d in ratio[::-1][:6]], low=[(f, int(c), d) for _, f, c, d in ratio[:5]], examples=len(real), allreal=sum(len(v) for v in real.values()))
print(json.dumps(summary, indent=0, ensure_ascii=False), file=sys.stderr)
head = open(f'{H}/head.md').read()
o = [head.rstrip(), '']
for g, v in rows.items():
    o += [f'### {g}', '', '| Family | Status | What makes it hard | Real examples | What our generator draws | Source |', '| --- | --- | --- | --- | --- | --- |'] + ['| ' + ' | '.join(x) + ' |' for x in v] + ['']
o += ['### Linear programs', '', 'What each generator draws, and how large real models are, stands in [LP families](https://ampcode.com/artifacts/lp-families-864c14a6-3d52-46b8-bc31-7acab6eb73f3). That page needs access; `batteries/lp-families.toml` has the sizes we draw at.', '', '| Family | Status | What makes it hard | Source |', '| --- | --- | --- | --- |'] + ['| ' + ' | '.join(x[:3] + x[5:]) + ' |' for x in lp] + ['']
open(f'{H}/coverage.md', 'w').write('\n'.join(o)); print(len('\n'.join(o)), 'characters', file=sys.stderr)
