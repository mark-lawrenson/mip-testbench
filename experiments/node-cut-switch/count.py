"""count.py BIN MODELS PLAN OUT CPUS LIMIT: the timed runs of RULE-size.md. PLAN has `file seed arm option=value ...` a line, in the order drawn by draw.py. CPUS is a list of sets of 8 processors such as `0-7,8-15`: each set takes pairs from one queue, and the runs of a pair
follow each other on the same set. A run is held there with taskset, and what else ran on those processors is measured from /proc/stat. Seconds are HiGHS's own, without process start and reading. OUT/rows.jsonl has one row a run; a pair with both rows is skipped, and one with a single row runs again whole."""
import itertools, json, os, re, subprocess, sys, threading, time
B, M, P, O, C, T = sys.argv[1:7]; os.makedirs(O, exist_ok=True); R = O + '/rows.jsonl'; have = {}
for r in map(json.loads, open(R)) if os.path.exists(R) else (): have.setdefault((r['file'], r['seed']), set()).add(r['arm'])
W = [l.split() for l in open(P) if l.strip()]; G = [(k, list(v)) for k, v in itertools.groupby(W, key=lambda w: (w[0], int(w[1])))]; assert len({k for k, _ in G}) == len(G), 'the runs of a pair must follow each other'
Q = [(k, v) for k, v in G if not {w[2] for w in v} <= have.get(k, set())]; lk = threading.Lock(); g = lambda k, L, t=str: (lambda m: t(m[-1]) if m else None)(re.findall(k, L, re.M)); HZ = os.sysconf('SC_CLK_TCK')
def cpus(c): return [i for p in c.split('+') for a, b in [(p.split('-') + p.split('-'))[:2]] for i in range(int(a), int(b) + 1)]
def busy(cs):
    s = {l.split()[0]: list(map(int, l.split()[1:9])) for l in open('/proc/stat') if l.startswith('cpu')}; return sum(sum(s[f'cpu{i}']) - s[f'cpu{i}'][3] - s[f'cpu{i}'][4] for i in cs) / HZ
def work(c):
    cs = cpus(c); assert len(cs) == 8, c
    while True:
        with lk:
            if not Q: return
            (f, s), runs = Q.pop(0)
        for f, s, a, *x in runs:
            n = f'{O}/{f}.{s}.{a}'; open(n + '.opt', 'w').write(f'threads = 8\nparallel = on\nrandom_seed = {s}\ntime_limit = {T}\nmip_rel_gap = 0\nmip_abs_gap = 0\nlog_dev_level = 1\nlog_file = {n}.log\nlog_to_console = false\n' + ''.join(o.replace('=', ' = ') + '\n' for o in x)); os.path.exists(n + '.log') and os.remove(n + '.log')
            b, t = busy(cs), time.time(); p = subprocess.Popen(['taskset', '-c', ','.join(map(str, cs)), B, '--options_file', n + '.opt', f'{M}/{f}.mps'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            k = threading.Timer(float(T) + 300, p.kill); k.start(); _, rc, u = os.wait4(p.pid, 0); k.cancel(); p.returncode = rc; w = time.time() - t; own = u.ru_utime + u.ru_stime; oth = max(0.0, busy(cs) - b - own)
            L = open(n + '.log', errors='replace').read() if os.path.exists(n + '.log') else ''
            r = dict(file=f, seed=int(s), arm=a, options=x, rc=os.waitstatus_to_exitcode(rc), wall=round(w, 2), cpu=round(own, 2), others=round(oth, 2), cpus=c, hash=g(r'git hash: (\w+)', L), status=g(r'^  Status +(.+)$', L), primal=g(r'^  Primal bound +(\S+)', L), dual=g(r'^  Dual bound +(\S+)', L), seconds=g(r'^  Timing +([\d.]+)', L, float), nodes=g(r'^  Nodes +(\d+)', L, int), lp=g(r'^  LP iterations +(\d+)', L, int), path=g(r'^  Path ([\d.]+)', L, float), workers=g(r'using up to (\d+) workers', L, int), ended=time.strftime('%dT%H:%M:%SZ', time.gmtime()))
            with lk: open(R, 'a').write(json.dumps(r) + '\n')
            subprocess.run(['gzip', '-f', n + '.log'])
S = [threading.Thread(target=work, args=(c,)) for c in C.split(',')]; [t.start() for t in S]; [t.join() for t in S]; print('COUNT DONE', P)
