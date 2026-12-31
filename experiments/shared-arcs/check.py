"""check.py P S: is S exactly P with rows named arcs* added, each of them >= a positive number over binaries?"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from prodrow import read
a, b = read(sys.argv[1]), read(sys.argv[2]); new = [r for r in b[0] if r.startswith('arcs')]; bins = {c for c in b[2] if b[4].get(c, 0.0) == 0 and b[5].get(c, 1e30) == 1}
ok = bool(new) and not any(r.startswith('arcs') for r in a[0]) and all(b[0][r] == 'G' and b[3].get(r, 0) > 0 and b[1][r] and all(c in bins and v > 0 for c, v in b[1][r]) for r in new)
drop = lambda d: {k: v for k, v in d.items() if not k.startswith('arcs')}
same = drop(b[0]) == a[0] and drop(b[1]) == a[1] and b[2] == a[2] and drop(b[3]) == a[3] and b[4] == a[4] and b[5] == a[5] and b[6] == a[6]
print(os.path.basename(sys.argv[1]), 'rows added', len(new), 'ok' if ok and same else 'WRONG TEXT'); sys.exit(0 if ok and same else 1)
