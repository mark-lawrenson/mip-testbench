"""read_on.py ROWS FILES [try]: does CUT-79 earn on by default? Real files that hold the structure, rows of pair79.py, seeds 10301 to 10305 (`try`: 7901 to 7905, to test this script on part 3).
Figure of a file as in read79.py: LP iterations if all its ten solves end as Optimal, otherwise the final gap (1 without a point, 1e-4 when solved).
Line 2: for each seed the geometric mean over the files of on over off; the whole 95% interval by t over the five seeds is below 1.00, and the geometric mean over the files and seeds stays below 1.00 with any single file left out (the coordinator, 28 December 2026, before any figure was read). The file that matters most is the one with the lowest ratio.
Line 3: no file has its own interval wholly above 1.10 or ends as Optimal on three or more fewer seeds with the rows, and no answer is wrong. A file that is flagged by its interval or its ends runs again on ten fresh seeds.
Written on 28 December 2026 before any of these solves"""
import json, math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import read79
if sys.argv[3:] != ['try']: read79.SEEDS = ['10301', '10302', '10303', '10304', '10305']
R = [json.loads(l) for l in open(sys.argv[1])]; files = open(sys.argv[2]).read().split(); by = {(r['file'], r['arm'], r['seed']): r for r in R}
out, mean, _, wrong, _ = read79.read(R, files, set()); use = [r for r in out if r['state'] == 'read']; n = lambda q: ' '.join(f'{z:.4g}' for z in q); ends = lambda f, a: sum(by[f, a, s]['status'] == 'Optimal' for s in read79.SEEDS)
if any(r['state'] == 'unfinished' for r in out): sys.exit(f"NOT READ: {sum(r['state'] == 'unfinished' for r in out)} files unfinished, {len(R)} of {len(files) * 10} solves there, wrong {len(wrong)}")
flag = []
for r in out:
    if r['state'] != 'read': print(r['file'], r['state']); continue
    e = ends(r['file'], 'off'), ends(r['file'], 'on'); f = r['low'] > 1.10 or e[1] <= e[0] - 3; flag += [r['file']] * f
    print(f"{r['file']:24} {r['figure']:3} {r['ratio']:.3f} ({r['low']:.3f} to {r['high']:.3f}) ends off:on {e[0]}:{e[1]} places {r['places']} died {r['died']}{'  FLAGGED' if f else ''} | off {n(r['off'])} | on {n(r['on'])}")
x = [sum(math.log(r['on'][i] / r['off'][i]) for r in use) / len(use) for i in range(5)]; m = sum(x) / 5; h = read79.T4 * math.sqrt(sum((q - m) ** 2 for q in x) / 20); lo, hi = math.exp(m - h), math.exp(m + h)
assert abs(math.exp(m) - mean) < 1e-9
without = {r['file']: math.exp((m * len(use) - math.log(r['ratio'])) / (len(use) - 1)) for r in use}; key = max(without, key=without.get); rests = without[key] >= 1
print(f"line 2: {len(use)} files, {math.exp(m):.4f} ({lo:.4f} to {hi:.4f}), by seed {n(map(math.exp, x))}:", 'MET' if hi < 1 and not rests else 'NOT MET, it rests on one file' if hi < 1 else 'MISSED' if lo > 1 else 'UNRESOLVED', f'| without {key}: {without[key]:.4f}'); print('line 3:', 'MISSED, wrong: %s' % wrong if wrong else 'runs again on ten fresh seeds: ' + ', '.join(flag) if flag else 'MET')
