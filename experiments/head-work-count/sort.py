"""sort.py run LIST LOGS --up BINARY --scip BINARY --models DIR[:DIR]: the two solves that sort a file, finished ones skipped. 1.16.1 with the counter of this folder, 1 thread, seed 0, 120 s; SCIP 10.1.0 with its default settings, 300 s and 1,200 MB.
sort.py table LIST LOGS: the kind of each file by the rule in SPLIT.md. Neither command reads the count."""
import os, re, subprocess, sys, time
from pathlib import Path
def number(q, t): m = re.findall(q, t, re.M); return int(m[-1]) if m else 0
def sort(d, f):
    u, s = (open(f'{d}/{f}.{a}.log', errors='replace').read() for a in ('up', 'scip'))
    if not re.search(r'^  Status +\S', u, re.M) or not re.search(r'^SCIP Status +: +(?!initialization|problem creation|problem is transformed)', s, re.M): raise SystemExit(f'{f}: a sorting solve has no result')
    r = dict(nodes=number(r'^  Nodes +(\d+)', u), lp=number(r'^  LP iterations +(\d+)', u), sb=number(r'^ +(\d+) \(strong br', u), infeasible=number(r'^  infeas\. leaves +: +(\d+)', s), objective=number(r'^  objective leaves +: +(\d+)', s))
    n = r['infeasible'] + r['objective']; r['share'] = r['infeasible'] / n if n >= 20 else None
    r['absolute'] = r['nodes'] >= 100 and r['sb'] < 5000; few = r['absolute'] and r['sb'] < .01 * r['lp']
    r['kind'] = 'few trials' if few else 'unsorted' if r['share'] is None else 'infeasible' if r['share'] >= .25 else 'rest'
    return r
def run(names, d, o):
    d = Path(d); d.mkdir(parents=True, exist_ok=True)
    for arm, wait in (('up', 400), ('scip', 900)):
        for f in names:
            log = d / f'{f}.{arm}.log'
            if log.exists(): continue
            m = next(p for x in o['models'].split(':') if (p := Path(x) / f'{f}.mps').exists()); opt = d / 'opt'
            opt.write_text('threads = 1\nrandom_seed = 0\ntime_limit = 120\nmip_rel_gap = 0\nmip_abs_gap = 0\nlog_file = \n')
            lines = [f'read {m}', 'set limits time 300', 'set limits memory 1200', 'optimize', 'display statistics', 'quit']
            c = [o['up'], '--options_file', str(opt), str(m)] if arm == 'up' else [o['scip']] + [x for l in lines for x in ('-c', l)]
            t = time.time(); r = subprocess.run(c, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=wait); log.write_bytes(r.stdout)
            print(time.strftime('%H:%M:%SZ', time.gmtime()), log.name, r.returncode, f'{time.time() - t:.0f}s', flush=True)
    print('sorting solves done', flush=True)
if __name__ == '__main__':
    names = open(sys.argv[2]).read().split()
    if sys.argv[1] == 'run': run(names, sys.argv[3], {k[2:]: v for k, v in zip(sys.argv[4::2], sys.argv[5::2])})
    else:
        print('file\tkind\tnodes\tLP iterations\tstrong branching\tinfeasible leaves\tobjective leaves\tshare')
        for f in names: r = sort(sys.argv[3], f); print(f, r['kind'], r['nodes'], r['lp'], r['sb'], r['infeasible'], r['objective'], '-' if r['share'] is None else f"{r['share']:.3f}", sep='\t')
