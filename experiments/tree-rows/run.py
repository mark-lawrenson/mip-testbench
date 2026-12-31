"""run.py JOBS: LINES-cut61.md. P = parent, S = with the rows. mps/, bin/P, bin/S; one JSON line a solve in out/rows.jsonl; goes on where it stopped. Each job takes 8 threads."""
import glob, json, os, re, subprocess, sys, threading, time
H = os.path.dirname(os.path.abspath(__file__)); rows = H + '/out/rows.jsonl'; os.makedirs(H + '/out/log', exist_ok=True); lock = threading.Lock()
names = [os.path.basename(p)[:-4] for p in sorted(glob.glob(H + '/mps/*.mps'))]; off = [n for n in names if n.startswith('off')]; on = [n for n in names if not n.startswith('off')]
assert len(off) == 48 and len(on) == 98 and {'fixnet6', 'neos-1225589'} < set(on)
todo = [(n, 6201, t, 200) for n in off for t in (1, 8)] + [(n, s, 8, 0) for s in range(6201, 6206) for n in on]  # a pair runs back to back; who goes first alternates
done = {(r['m'], r['b'], r['seed'], r['threads']) for r in map(json.loads, open(rows))} if os.path.exists(rows) else set()
def solve(n, b, s, t, nodes):
    p = '%s/out/log/%s.%s.%d.%d' % (H, n, b, s, t); o = 'threads = %d\nparallel = %s\nrandom_seed = %d\ntime_limit = 300\nmip_rel_gap = 0\nmip_abs_gap = 0\n' % (t, 'on' if t > 1 else 'choose', s) + ('mip_max_nodes = %d\n' % nodes if nodes else '')
    open(p + '.o', 'w').write(o); t0 = time.time()
    try: r = subprocess.run([H + '/bin/' + b, '--options_file', p + '.o', H + '/mps/' + n + '.mps'], cwd=H + '/out', capture_output=True, text=True, timeout=900); out, rc = r.stdout + r.stderr, r.returncode
    except subprocess.TimeoutExpired as e: out, rc = (e.stdout or b'').decode(errors='replace'), 'killed'
    open(p + '.log', 'w').write(out); g = lambda k: (re.findall(r'^\s*' + k + r'\s+(.*?)\s*$', out, re.M) or [None])[-1]
    q = dict(m=n, b=b, seed=s, threads=t, status=g('Status'), primal=g('Primal bound'), dual=g('Dual bound'), nodes=g('Nodes'), it=(g('LP iterations') or '').split(' ')[0], rc=rc, wall=round(time.time() - t0, 1))
    with lock: open(rows, 'a').write(json.dumps(q) + '\n')
def work():
    while True:
        with lock:
            if not todo: return
            i = len(todo); n, s, t, k = todo.pop(0)
        for b in ('PS', 'SP')[i % 2]:
            if (n, b, s, t) not in done: solve(n, b, s, t, k)
T = [threading.Thread(target=work) for _ in range(int(sys.argv[1]))]; [t.start() for t in T]; [t.join() for t in T]; print('rows', sum(1 for _ in open(rows)))
