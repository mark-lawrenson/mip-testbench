"""run.py JOBS: CUT-73 kind 3 by LINES-arcs.md. First S texts (sep.py, 10 rounds, once a file), then the root of P and S: 1 thread, mip_max_nodes = 1, 900 s, seeds 7301 to 7305. Rows to out/rows.jsonl; goes on where it stopped."""
import json, os, re, subprocess, sys, threading, time
H = os.path.dirname(os.path.abspath(__file__)); jobs = int(sys.argv[1]); os.makedirs(H + '/out', exist_ok=True); rows = H + '/out/rows.jsonl'; F = open(H + '/files.txt').read().split(); lock = threading.Lock(); B = H + '/bin/highs'
SEEDS = [int(s) for s in os.environ.get('SEEDS', '7301 7302 7303 7304 7305').split()]
def par(todo, one):
    def work():
        while True:
            with lock:
                if not todo: return
                j = todo.pop(0)
            one(*j)
    T = [threading.Thread(target=work) for _ in range(jobs)]; [t.start() for t in T]; [t.join() for t in T]
def text(f):
    log = H + '/out/%s.sep' % f
    if os.path.exists(log): return
    s = H + '/mps/%s.S.mps' % f
    if os.path.exists(s): os.remove(s)
    r = subprocess.run([sys.executable, '-s', H + '/sep.py', B, H + '/mps/%s.mps' % f, s, '10'], capture_output=True, text=True); open(log + '.tmp', 'w').write('rc %d\n%s\n%s' % (r.returncode, r.stdout, r.stderr)); os.rename(log + '.tmp', log)
def one(f, b, s):
    t = '%s/out/%s.%s.%d' % (H, f, b, s); open(t + '.o', 'w').write('threads = 1\nmip_rel_gap = 0\nmip_abs_gap = 0\nmip_max_nodes = 1\ntime_limit = 900\nrandom_seed = %d\n' % s); t0 = time.time()
    try: r = subprocess.run([B, '--options_file', t + '.o', H + '/mps/' + f + ('.S' if b == 'S' else '') + '.mps'], cwd=H + '/out', capture_output=True, text=True, timeout=3000); out, rc = r.stdout + r.stderr, r.returncode
    except subprocess.TimeoutExpired as e: out, rc = (e.stdout or b'').decode(errors='replace') + '\nKILLED', 'killed'
    open(t + '.log', 'w').write(out); g = lambda k: (re.findall(r'^\s*' + k + r'\s+(.*?)\s*$', out, re.M) or [None])[-1]
    with lock: open(rows, 'a').write(json.dumps(dict(file=f, build=b, seed=s, status=g('Status'), primal=g('Primal bound'), dual=g('Dual bound'), nodes=g('Nodes'), it=(g('LP iterations') or '').split(' ')[0], rc=rc, wall=round(time.time() - t0, 1))) + '\n')
par([(f,) for f in F], text)
if len(sys.argv) > 2: sys.exit(0)
done = {(r['file'], r['build'], r['seed']) for r in map(json.loads, open(rows))} if os.path.exists(rows) else set()
par([(f, b, s) for s in SEEDS for f in F for b in 'PS' if (f, b, s) not in done and (b == 'P' or os.path.exists(H + '/mps/%s.S.mps' % f))], one); print('rows', sum(1 for _ in open(rows)))
