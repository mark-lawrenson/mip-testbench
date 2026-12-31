"""run.py HIGHS ROOTS OUT: five roots, arms D and F, three pairs each. Finished solves are skipped."""
import json, os, re, subprocess, sys, time
highs, roots, out = sys.argv[1:4]
FILES = ['pypsa-de-elec-trex_vopt-uc-50-168h', 'pypsa-eur-elec-trex_copt-uc-50-168h', 'pypsa-eur-elec-trex_copt-uc-dfp-50-168h', 'pypsa-eur-elec-trex_vopt-uc-50-168h', 'pypsa-eur-elec-trex_vopt-uc-dfp-50-168h']
if os.environ.get('TRY_FILES'): FILES = os.environ['TRY_FILES'].split(',')
rows = out + '/rows.jsonl'; done = {(r['f'], r['arm'], r['k']) for r in map(json.loads, open(rows))} if os.path.exists(rows) else set()
last = lambda t, p, c=int: (lambda m: c(m[-1]) if m else None)(re.findall(p, t))
for k in range(3):
    for i, f in enumerate(FILES):
        for arm in ('DF' if (k + i) % 2 == 0 else 'FD'):
            if (f, arm, k) in done: continue
            o = f'{out}/{f}.{arm}.{k}'; open(o + '.opt', 'w').write('solver = hipo\nrun_crossover = on\nsolve_relaxation = true\nthreads = 8\ntime_limit = 600\n' + ('hipo_system = augmented\n' if arm == 'F' else ''))
            t0 = time.time(); p = subprocess.run([highs, '--options_file', o + '.opt', f'{roots}/{f}.root.mps'], capture_output=True, text=True); w = time.time() - t0
            t = p.stdout + p.stderr; open(o + '.log', 'w').write(t)
            r = dict(f=f, arm=arm, k=k, exit=p.returncode, status=last(t, r'Model status\s*:\s+(.+)', str), hipo=last(t, r'HiPO iterations:\s*(\d+)'), ipx=last(t, r'IPX iterations:\s*(\d+)'), ran=last(t, r'(?m)^Status Crossover:\s*(.+?)\s*$', str), system=last(t, r'Newton system:\s*(.+)', str), crossover=last(t, r'Crossover iterations:\s*(\d+)'),
                     simplex=last(t, r'Simplex\s+iterations\s*:?\s*(\d+)'), objective=last(t, r'Objective value\s*:\s*(\S+)', float), seconds=last(t, r'HiGHS run time\s*:\s*([\d.]+)', float), wall=round(w, 2))
            with open(rows, 'a') as h: h.write(json.dumps(r) + '\n')
            print(json.dumps(r), flush=True)
