"""run.py JOBS: CUT-60's rows as a separator (S) against the build without it (P). Files in mps/, rows to out/rows.jsonl; goes on where it stopped."""
import glob, json, os, re, subprocess, sys, threading, time
H = os.path.dirname(os.path.abspath(__file__)); jobs = int(sys.argv[1]); os.makedirs(H + '/out', exist_ok=True); rows = H + '/out/rows.jsonl'
done = {(r['file'], r['build'], r['seed'], r['limit']) for r in map(json.loads, open(rows))} if os.path.exists(rows) else set(); F = open(H + '/files.txt').read().split()
todo = [(f, 'S', 6001, 60) for f in F] + [(f, b, s, 600) for s in range(6001, 6006) for f in F for b in 'PS']; todo = [t for t in todo if t not in done]; lock = threading.Lock()
def one(f, b, s, limit):
    t = '%s/out/%s.%s.%d.%d' % (H, f, b, s, limit); open(t + '.o', 'w').write('threads = 1\nmip_rel_gap = 0\nmip_abs_gap = 0\ntime_limit = %d\nrandom_seed = %d\n' % (limit, s)); t0 = time.time()
    try: r = subprocess.run([H + '/bin/' + b, '--options_file', t + '.o', H + '/mps/' + f + '.mps'], cwd=H + '/out', capture_output=True, text=True, timeout=limit * 3 + 120); out, rc = r.stdout + r.stderr, r.returncode
    except subprocess.TimeoutExpired as e: out, rc = (e.stdout or b'').decode(errors='replace') + '\nKILLED', 'killed'
    open(t + '.log', 'w').write(out); g = lambda k: (re.findall(r'^\s*' + k + r'\s+(.*?)\s*$', out, re.M) or [None])[-1]
    q = dict(file=f, build=b, seed=s, limit=limit, status=g('Status'), primal=g('Primal bound'), dual=g('Dual bound'), nodes=g('Nodes'), it=(g('LP iterations') or '').split(' ')[0], rows=int((re.findall(r'^Choice products: (\d+)', out, re.M) or [0])[0]), cuts=int((re.findall(r'^Choice product cuts: (\d+)', out, re.M) or [0])[-1]), rc=rc, wall=round(time.time() - t0, 1))
    with lock: open(rows, 'a').write(json.dumps(q) + '\n')
def work():
    while True:
        with lock:
            if not todo: return
            j = todo.pop(0)
        one(*j)
T = [threading.Thread(target=work) for _ in range(jobs)]; [t.start() for t in T]; [t.join() for t in T]; print('rows', sum(1 for _ in open(rows)))
