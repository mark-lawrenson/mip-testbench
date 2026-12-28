"""test_read_on.py: made-up rows for line 2 of read_on.py. Expected values by hand: with n files at 1 and one at r, the mean is r^(1/11), and without that file it is 1"""
import json, os, subprocess, sys, tempfile
H = os.path.dirname(os.path.abspath(__file__)); F = [f'f{k}' for k in range(11)]
def verdict(ratio):   # ratio[file] = LP iterations of on over off; every solve ends
    with tempfile.TemporaryDirectory() as d:
        with open(d + '/r', 'w') as h:
            for f in F:
                for s in range(10301, 10306):
                    for a in ('off', 'on'): h.write(json.dumps(dict(file=f, arm=a, seed=str(s), status='Optimal', rc=0, primal=1., dual=1., checked=1., lp=str(round(1e6 * (1 + s % 3 / 100) * (ratio.get(f, 1) if a == 'on' else 1))), wrong=[], places=[])) + '\n')
        open(d + '/f', 'w').write('\n'.join(F)); return [l for l in subprocess.run([sys.executable, '-I', H + '/read_on.py', d + '/r', d + '/f'], capture_output=True, text=True, check=True).stdout.split('\n') if l.startswith('line 2')][0]
a = verdict({'f3': 1e-4}); assert 'NOT MET, it rests on one file' in a and '0.4329' in a and 'without f3: 1.0000' in a, a
a = verdict({'f3': 1e-4, 'f4': .9}); assert ': MET' in a and 'without f3: 0.9895' in a, a                  # .9^(1/10)
a = verdict({'f3': .2, 'f4': .9, 'f5': 1.3}); assert 'NOT MET, it rests on one file' in a and 'without f3: 1.0158' in a, a   # 1.17^(1/10)
a = verdict({f: 1.05 for f in F}); assert 'MISSED' in a, a
# leaving out the file that harms most must not help: f5 is the largest in size, f3 is still the one that counts
a = verdict({'f3': .5, 'f5': 4.}); assert 'MISSED' in a and 'without f3' in a, a
print('ok')
