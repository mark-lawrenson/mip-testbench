"""both.py GEN FIRST COUNT BUILD...: judges against the exact optimum of the text and of the stored doubles (ranges: the derived side is the double difference). WRONG / gain only if outside both"""
import sys,os,re,subprocess,collections; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); os.chdir(os.path.dirname(os.path.abspath(__file__)))
from fractions import Fraction as F
g=sys.argv[1]; a,n=map(int,sys.argv[2:4]); B=sys.argv[4:]; exec(open(g+'.py').read().split("if __name__")[0].replace('os.path.abspath(__file__)','"'+os.getcwd()+'/x"'))
def ex(x): return f(D(float(x)))      # the exact decimal value of the stored double
D_=D
import decimal; decimal.getcontext().prec=1200
def stored(t):
    out=[];sec='';rhs={};typ={}
    for l in t.split('\n'):
        w=l.split()
        if l and l[0]!=' ': sec=w[0]; out.append(l); continue
        if sec=='ROWS': typ[w[1]]=w[0]
        if sec in('COLUMNS','RHS','BOUNDS') and 'MARKER' not in l and len(w)>=3:
            if sec=='RHS': rhs[w[1]]=float(w[2])
            w[-1]=ex(w[-1]); l=' '+' '.join(w)
        if sec=='RANGES':
            r=rhs[w[1]]; lo=r-float(w[2]); assert typ[w[1]]=='L'; w[2]=f(D(r)-D(lo)); l=' '+' '.join(w)
        out.append(l)
    return '\n'.join(out)
def cost(t): return max(abs(float(m)) for m in re.findall(r' y obj (\S+)',t))
W='/dev/shm/both-%d'%os.getpid(); os.makedirs(W); open(W+'/o','w').write('mip_rel_gap = 0\nmip_abs_gap = 0\nthreads = 1\ntime_limit = 5\n'); T=collections.Counter(); os.makedirs('both',exist_ok=True)
for s in range(a,a+n):
    t=draw(s)[0]; z=exactopt.mip(read(t.split('\n'))); y=exactopt.mip(read(stored(t).split('\n')))
    if z is None or y is None: T['no exact optimum']+=1; continue
    open(W+'/m.mps','w').write(t); hi,lo=max(z,y),min(z,y); tol=2e-6+1e-9*abs(z)+2e-15*cost(t); R=[];V=[]
    for b in B:
        o=subprocess.run([os.path.expanduser('~/w/fresh/highs-'+b),'--options_file',W+'/o',W+'/m.mps'],capture_output=True,text=True,timeout=20,cwd=W).stdout
        G=lambda k:(re.findall(r'\n  '+k+r' +(\S+)',o) or ['?'])[-1]; st,db=G('Status'),G('Dual bound'); V.append(db)
        R.append('WRONG' if st=='Infeasible' or (st=='Optimal' and float(db)>hi+tol) else 'no answer' if st!='Optimal' else 'gain' if float(db)<lo-tol else 'right')
    T[tuple(R)]+=1
    if len(set(R))>1: open(f'both/{g}-{s}.mps','w').write(t); print(s,'text',z,'stored',y,R,V,flush=True)
print(B)
for k,n in T.most_common(): print(n,k)
