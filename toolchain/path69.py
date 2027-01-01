"""path69.py OLD=BIN NEW=BIN [read]: is the path the same? The 69 allowed files, zero gaps, seed 0, limit 900 s, at 1 thread (JOBS runs at a time, default 4, each held on its own processor, with user instructions; a row without `cpu` was counted unpinned and its instructions are left out) and at 8 threads (one at a time). Compares status, bounds, nodes, LP iterations and, where a run stops at the limit, the last common line of the log. Rows out/$SETNAME/path69.jsonl, each with a hash of its binary; safe to start again, and a row of another binary is solved again. THREADS: 1, 8 or both. Exit 1 when a path differs, a thread count that should have run (THREADS, default 1 and 8) lacks any of the 69 files, or a run in either arm has no status or a nonzero exit other than 1 at a limit. A file in NODES gets that node limit at that thread count, so that a run the clock would stop instead stops where both arms can be compared; exit 1 with a limit status counts only when the other arm stopped with the same status, bounds, nodes and LP iterations. Kits copy this file from mip-torture's toolchain/; preflight.sh --sums refuses any other path69.py."""
import concurrent.futures as cf, json, pathlib, re, subprocess, sys, threading
P = pathlib.Path(__file__).resolve().parent; C = pathlib.Path.home() / '.local/share/mip-torture/corpus'; O = P / 'out' / __import__('os').environ.get('SETNAME', ''); (O / 'logs').mkdir(parents=True, exist_ok=True); R = O / 'path69.jsonl'; lock = threading.Lock()
bins = dict(x.split('=') for x in sys.argv[1:3]); read = sys.argv[3:] == ['read']; F = {f.stem: f for d in (C, C / 'long') for f in sorted(d.glob('*.mps'))}; assert read or len(F) == 69, len(F); long = {f.stem for f in (C / 'long').glob('*.mps')}
NODES = {('neos-885086', 1): 1000}  # stops at 900 s at 1 thread after 2,529 to 3,694 nodes
LIMIT = ('Solution limit reached', 'Time limit reached')
H = {b: __import__('hashlib').sha256(pathlib.Path(x).read_bytes()).hexdigest()[:16] for b, x in bins.items()}  # a row counts only for the binary that wrote it: a reused SETNAME once repeated a day-old build's rows
D = {(r['arm'], r['model'], r['threads']): r for r in map(json.loads, R.read_text().splitlines()) if r.get('bin') == H.get(r['arm'])} if R.exists() else {}
def one(b, m, t):
    if (b, m, t) in D and D[b, m, t].get('maxnodes') == NODES.get((m, t)): return
    o = f'{O}/logs/{m}.{b}.t{t}'; pathlib.Path(o + '.opt').write_text(f'threads = {t}\nrandom_seed = 0\ntime_limit = 900\nmip_rel_gap = 0\nmip_abs_gap = 0\nlog_file = \n' + (f'mip_max_nodes = {NODES[m, t]}\n' if (m, t) in NODES else ''))
    cpu = FREE.get() if t == 1 else None  # a 1-thread solve stays on one processor: on a hybrid CPU each core type has its own counter, and a solve that moves is counted by neither in full
    try: p = subprocess.run((['perf', 'stat', '-x,', '-e', 'instructions:u', '-o', o + '.perf', '--', 'taskset', '-c', str(cpu)] if t == 1 else ['taskset', '-c', ','.join(map(str, CPUS[:4]))]) + [bins[b], '--options_file', o + '.opt', str(F[m])], capture_output=True, text=True, cwd=O); pathlib.Path(o + '.log').write_text(p.stdout + p.stderr)
    finally:
        if t == 1: FREE.put(cpu)
    g = lambda x: (re.findall(r'^  ' + x + r'\s+(\S.*?)\s*$', p.stdout, re.M) or [''])[-1]; c = []  # the last report: a solve done again prints one report each
    if t == 1: c = [(int(w[0]), int(w[3])) for w in (l.split(',') for l in pathlib.Path(o + '.perf').read_text().splitlines()) if len(w) > 3 and 'instructions' in w[2] and w[0].isdigit()]
    r = dict(arm=b, bin=H[b], model=m, threads=t, rc=p.returncode, maxnodes=NODES.get((m, t)), cpu=cpu, **{k: g(n) for k, n in (('status', 'Status'), ('primal', 'Primal bound'), ('dual', 'Dual bound'), ('nodes', 'Nodes'), ('lp', 'LP iterations'), ('time', 'Timing'))}, reports=re.findall(r'^  (?:Status|Primal bound|Dual bound|Nodes|LP iterations)\s+(\S.*?)\s*$', p.stdout, re.M), ins=round(sum(n * d for n, d in c) / sum(d for _, d in c)) if c and sum(d for _, d in c) else 0)
    with lock:
        with R.open('a') as f: f.write(json.dumps(r) + '\n')
        D[b, m, t] = r
CPUS = sorted(__import__('os').sched_getaffinity(0)); FREE = __import__('queue').Queue(); JOBS = int(__import__('os').environ.get('JOBS', 4)); assert read or JOBS <= len(CPUS), (JOBS, CPUS)
for c in CPUS[:JOBS]: FREE.put(c)
if not read:
    T = __import__('os').environ.get('THREADS', '1 8').split()
    if '1' in T:
        with cf.ThreadPoolExecutor(JOBS) as x: list(x.map(lambda q: one(*q), [(b, m, 1) for m in F for b in bins]))
    for m in F if '8' in T else ():
        for b in bins: one(b, m, 8)
a, b = bins; K = ('rc', 'status', 'primal', 'dual', 'nodes', 'lp', 'reports')  # reports: every solve's figures, so a second solve that differs counts
def lines(x, m, t): return [re.sub(r'\s+[\d.]+s\s*$', '', l) for l in (O / f'logs/{m}.{x}.t{t}.log').read_text().split('\n') if re.search(r'\d+\.\d+s\s*$', l)]
WANT = {int(x) for x in __import__('os').environ.get('THREADS', '1 8').split()}
BAD = []  # a differing path, a missing file at a thread count that should have run, or a failed run exits 1
for t in (1, 8):
    M = sorted(m for m in F or {k[1] for k in D} if (a, m, t) in D and (b, m, t) in D and all(D[x, m, t].get('maxnodes') == NODES.get((m, t)) for x in (a, b))); off = [m for m in M if any(D[a, m, t].get(k) != D[b, m, t].get(k) for k in K)]
    print(f'{t} threads: {len(M)} files, same {len(M) - len(off)}; not Optimal: {[(m, D[a, m, t]["status"]) for m in M if D[a, m, t]["status"] != "Optimal"]}')
    BAD += [(t, m) for m in off] + ([(t, 'missing %d of %d' % (len(F) - len(M), len(F)))] if (M or t in WANT) and len(M) != len(F) else [])
    BAD += [(t, m, x, 'rc %s' % D[x, m, t]['rc'], 'status %r' % D[x, m, t]['status']) for m in M for x in (a, b) if D[x, m, t]['rc'] not in ((0, 1) if D[x, m, t]['status'] in LIMIT else (0,)) or not str(D[x, m, t]['status']).strip()]
    for m in off:
        u, v = lines(a, m, t), lines(b, m, t); n = min(len(u), len(v)); print('  differs', m, [D[a, m, t].get(k) for k in K], [D[b, m, t].get(k) for k in K], 'log lines in common order:', next((i for i in range(n) if u[i] != v[i]), n), 'of', n)
    if t == 1:
        for name, G in (('all', M), ('long', [m for m in M if m in long])):
            q = sorted(((D[b, m, 1]['ins'] / D[a, m, 1]['ins'], m) for m in G if D[a, m, 1]['ins'] and m not in off and all(D[x, m, 1].get('cpu') is not None for x in (a, b))), reverse=True); print('  instructions: %d files left out, counted without one processor per solve' % sum(1 for m in G if any(D[x, m, 1].get('cpu') is None for x in (a, b)))); print('  instructions,', name, '%.5f pooled, highest %s' % (sum(D[b, m, 1]['ins'] for _, m in q) / max(1, sum(D[a, m, 1]['ins'] for _, m in q)), [(m, round(x, 4)) for x, m in q[:4]]))
if BAD: print('PATHS DIFFER:', BAD)
sys.exit(1 if BAD else 0)
