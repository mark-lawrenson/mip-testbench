"""dec8run.py FIRST COUNT TAG...: models of dec8.py on builds ~/w/fresh/highs-TAG, presolve on, zero gaps. right: Optimal within 1e-5 (relative, at least 2e-6) of the exact optimum of the text or of its numbers as doubles, or between them; gain: below both; WRONG: above both, or infeasible. Prints counts and every model on which two builds differ"""
import sys,os,subprocess,collections,tempfile,concurrent.futures as cf
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
import dec8,exactopt
from exactlp import read
from decimal import Decimal as D
a,n=map(int,sys.argv[1:3]); T=sys.argv[3:]
def stored(t):
    def w(x):
        try: return format(D(float(x)),'f')
        except ValueError: return x
    out=[]
    for l in t.split('\n'):
        c=l.split()
        out.append(' '+' '.join(c[:-1]+[w(c[-1])]) if l.startswith(' ') and len(c)>2 and 'MARKER' not in l else l)
    return '\n'.join(out)
def one(s):
    t,_=dec8.draw(s); z=exactopt.mip(read(t.split('\n')))
    if z is None: return s,None,None
    z=float(z); R=[]
    # the numbers as doubles can have another exact optimum. an answer between the two is right
    y=exactopt.mip(read(stored(t).split('\n'))); lo,hi=(z,z) if y is None else sorted((z,float(y)))
    with tempfile.TemporaryDirectory(dir='/dev/shm') as w:
        open(w+'/m.mps','w').write(t); open(w+'/o','w').write('mip_rel_gap = 0\nmip_abs_gap = 0\nthreads = 1\ntime_limit = 5\npresolve = on\n')
        for b in T:
            o=subprocess.run([os.path.expanduser('~/w/fresh/highs-')+b,'--options_file',w+'/o',w+'/m.mps'],capture_output=True,text=True,cwd=w).stdout.split('\n')
            g=lambda k:([l.split()[-1] for l in o if l.startswith('  '+k)] or ['?'])[-1]
            st,db=g('Status'),g('Dual bound'); e=max(2e-6,1e-5*abs(z))
            if st=='Infeasible': R.append('WRONG'); continue
            try: v=float(db)
            except ValueError: R.append('none'); continue
            R.append('WRONG' if v>hi+e else 'none' if st!='Optimal' else 'gain' if v<lo-e else 'right')
    return s,z,R
C=collections.Counter(); M=[]
with cf.ProcessPoolExecutor(2) as ex:
    for s,z,R in ex.map(one,range(a,a+n),chunksize=8):
        if R is None: C['no optimum']+=1; continue
        for t,r in zip(T,R): C[t+' '+r]+=1
        if len(set(R))>1: M.append((s,z,R))
for k in sorted(C): print(k,C[k])
for m in M: print('moved',*m)
