# ctl.py BIN...: a small model with two columns that cancel in every row, in variants whose status is known from the decimals; presolve on and off, 1 and 8 threads
import subprocess, sys, os, re, tempfile
def text(cx='49', cy='-28', ax='49', ay='-28', bx='4.9', by='-2.8', bounds=' PL BND x\n PL BND y\n', extra='', sense='', intx=True):
    m = lambda s: f" M{s} 'MARKER' '{s}'\n" if intx else ''
    return f"NAME\n{sense}ROWS\n N obj\n E C\n L R\n{extra[:0]}COLUMNS\n{m('INTORG')} x obj {cx} C {ax}\n x R {bx}\n y obj {cy} C {ay}\n y R {by}\n{m('INTEND')} M1 'MARKER' 'INTORG'\n w C 5\n v obj -3 R 2\n v2 obj -2 R 1.5\n M2 'MARKER' 'INTEND'\nRHS\n RHS R 2.7\nBOUNDS\n{bounds} UP BND w 1\n UP BND v 1\n UP BND v2 1\nENDATA\n"
neg = lambda **k: text(sense='OBJSENSE\n MAX\n', **k).replace('v obj -3', 'v obj 3').replace('v2 obj -2', 'v2 obj 2')
free = ' FR BND x\n FR BND y\n'
V = {
 'tie': (text(), 'Optimal'), 'gain 1e-14 (doubles)': (text(cy='-28.00000000000001'), 'Unbounded'), 'gain 1e-16 (remainder)': (text(cy='-28.0000000000000001'), 'Unbounded'),
 'gain 1e-25': (text(cy='-28.0000000000000000000000001'), 'Unbounded'), 'gain in x': (text(cx='48.9999999999999999'), 'Unbounded'),
 'loss 1e-16': (text(cy='-27.9999999999999999'), 'Optimal'), 'loss, free columns': (text(cy='-27.9999999999999999', bounds=free), 'Unbounded'), 'tie, free columns': (text(bounds=free), 'Optimal'),
 'x has an upper bound': (text(cy='-28.0000000000000001', bounds=' UP BND x 1000\n PL BND y\n'), 'Optimal'), 'free x, y bounded above': (text(cy='-28.0000000000000001', bounds=' FR BND x\n UP BND y 40\n MI BND y\n'), 'Optimal'),
 'row C is off by 1e-16': (text(cy='-28.0000000000000001', ay='-28.0000000000000001'), 'no Unbounded'), 'row R is off by 1e-17': (text(cy='-28.0000000000000001', by='-2.80000000000000001'), 'any'), 'row R off, other side': (text(cy='-28.0000000000000001', by='-2.79999999999999999'), 'no Unbounded'),
 'decimal costs, tie': (text(cx='4.9', cy='-2.8'), 'Optimal'), 'decimal costs, gain': (text(cx='4.9', cy='-2.80000000000000001'), 'Unbounded'), 'decimal costs, loss': (text(cx='4.9', cy='-2.79999999999999999'), 'Optimal'),
 'maximise, gain': (neg(cx='-49', cy='28.0000000000000001'), 'Unbounded'), 'maximise, loss': (neg(cx='-49', cy='27.9999999999999999'), 'Optimal'), 'continuous, gain': (text(cy='-28.0000000000000001', intx=False), 'Unbounded'), 'continuous, tie': (text(intx=False), 'Optimal'),
}
bad = 0
for name, (t, want) in V.items():
    row = []
    for b in sys.argv[1:]:
        for p in ('choose', 'off'):
            for th in (1, 8):
                with tempfile.TemporaryDirectory(dir='/dev/shm') as d:
                    open(d + '/m.mps', 'w').write(t); open(d + '/o', 'w').write(f'threads = {th}\npresolve = {p}\ntime_limit = 5\nlog_file = /dev/null\n')
                    o = subprocess.run([b if os.path.exists(b) else os.path.expanduser(f'~/build/beb4/highs-{b}'), '--options_file', d + '/o', d + '/m.mps'], capture_output=True, text=True, errors='replace').stdout
                st = (re.findall(r'^  Status +(.*?) *$', o, re.M) or ['?'])[-1]; db = (re.findall(r'^  Dual bound +(\S+)', o, re.M) or ['?'])[-1]; pb = (re.findall(r'^  Primal bound +(\S+)', o, re.M) or ['?'])[-1]
                row.append(f'{b} {p} {th}: {st} {pb}/{db}'); wrong = st != want if want in ('Optimal', 'Unbounded') else (want == 'no Unbounded' and st == 'Unbounded'); bad += wrong; row[-1] += ' <--' * wrong
    print(f'{name} (want {want})\n   ' + '\n   '.join(row) if '<--' in ''.join(row) else f'{name}: all {want}')
print('not as wanted', bad)
