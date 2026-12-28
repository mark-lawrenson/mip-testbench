"""gen.py COUNT SEED TAG...: drawn MIPs whose optimum is known exactly: a point and multipliers are drawn first, in decimals, and sides and costs follow from them.
Tiny entries (1e-8 to 1e-16), columns without bounds, values up to 1e10. Zero gaps, 1 thread, presolve off (PRES=on for on).
wrong-bound: the dual bound is above the optimum by the harness's rule max(1e-6, 1e-5 |z|). wrong-value: Optimal at a value above it. wrong-status: infeasible or unbounded. below: Optimal below the optimum by that (a gain within the tolerance, or a wrong point: not told apart).
lost: no answer. Wrong models are kept in feas/."""
import sys,os,re,random,subprocess,tempfile,collections
from fractions import Fraction as F
from concurrent.futures import ThreadPoolExecutor
H=os.path.expanduser; here=os.path.dirname(os.path.abspath(__file__)); os.makedirs(here+'/feas',exist_ok=True); N,S,T=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3:]; P=os.environ.get('PRES','off')
def dec(x):
    x=F(x); n=0; q=x
    while q.denominator!=1: q*=10; n+=1
    s=str(abs(q.numerator)).rjust(n+1,'0'); s=s[:-n]+'.'+s[-n:] if n else s
    return ('-' if x<0 else '')+s
def model(g):
    m=g.randint(2,8); n=m+g.randint(1,6); big=g.choice([0,2,4,6,8,10]); ex=g.choice([(8,12),(11,14),(13,16)])
    y=[g.choice([0,0,1,-1,2,-3,5,F(1,2)]) for _ in range(m)]
    A=[dict() for _ in range(n)]
    for i in range(m):                      # chains of ones, as in balances of stocks
        for j in g.sample(range(n),min(n,g.choice([2,2,3,4]))): A[j][i]=F(g.choice([1,-1,1,-1,2,-3,7]))
    for _ in range(g.randint(1,4)):
        j,i=g.randrange(n),g.randrange(m)
        if i not in A[j]: A[j][i]=F(g.choice([1,-1])*g.randint(1,99),10**(g.randint(*ex)+1))
    x=[];c=[];lo=[];up=[];integ=[]
    for j in range(n):
        d0=sum((A[j][i]*y[i] for i in A[j]),F(0)); k=g.random(); it=g.random()<.3
        if it: v=F(g.choice([0,1,1,2,5])); l,u=v,v+g.choice([1,2,9])
        else:
            v=F(g.randint(-10**4,10**4),100)*(10**g.randint(0,big) if g.random()<.5 else 1); l=u=None
        if it or k<.35:
            if g.random()<.5:
                if it: l,u=v,v+g.choice([1,2,9])
                else: l,u=v,(None if g.random()<.5 else v+g.choice([1,50,10**4]))
                r=F(g.randint(0,4))
            else: l,u=(v-g.choice([1,2,9]),v); r=-F(g.randint(0,4))
        else: r=F(0)
        x.append(v);c.append(d0+r);lo.append(l);up.append(u);integ.append(it)
    if not any(integ): integ[0]=False; x.append(F(0));c.append(F(1));lo.append(F(0));up.append(F(1));integ.append(True);A.append({}); n+=1
    act=[sum((A[j][i]*x[j] for j in range(n) if i in A[j]),F(0)) for i in range(m)]
    o=['NAME f','ROWS',' N o']; rhs=[]
    for i in range(m):
        if y[i]==0: t=g.choice('EELG'); s=act[i]+{'E':0,'L':1,'G':-1}[t]*F(g.choice([0,0,1,50]))
        else: t=g.choice(['E','G' if y[i]>0 else 'L']); s=act[i]
        o.append(f' {t} r{i}'); rhs.append(s)
    o.append('COLUMNS')
    for j in range(n):
        if integ[j]: o.append(f" M{j}a 'MARKER' 'INTORG'")
        o.append(f' c{j} o {dec(c[j])}'); o+=[f' c{j} r{i} {dec(a)}' for i,a in sorted(A[j].items())]
        if integ[j]: o.append(f" M{j}b 'MARKER' 'INTEND'")
    o+=['RHS']+[f' RHS r{i} {dec(s)}' for i,s in enumerate(rhs) if s]+['BOUNDS']
    for j in range(n):
        if lo[j] is None and up[j] is None: o.append(f' FR BND c{j}')
        else:
            o.append(f' LO BND c{j} {dec(lo[j])}' if lo[j] is not None else f' MI BND c{j}'); o.append(f' UP BND c{j} {dec(up[j])}' if up[j] is not None else f' PL BND c{j}')
    return '\n'.join(o+['ENDATA','']),float(sum((c[j]*x[j] for j in range(n)),F(0)))
def run(t,f,w):
    b=H('~/.cache/mip-torture/highs-cli/bin/highs') if t=='U' else H('~/w/fresh/highs-')+t
    r=subprocess.run([b,'--options_file',w+'/o',f],capture_output=True,text=True,cwd=w).stdout
    q=lambda k:(re.findall(r'^  '+k+r'\s+(\S.*?)\s*$',r,re.M) or ['?'])[-1]
    return q('Status'),q('Primal bound'),q('Dual bound')
def kind(a,z):
    tol=max(1e-6,1e-5*abs(z))
    try: p,d=float(a[1]),float(a[2])
    except ValueError: return 'unread'
    if d>z+tol: return 'wrong-bound' if 'nfeasible' not in a[0] else 'wrong-status'
    if 'nfeasible' in a[0] or 'nbounded' in a[0]: return 'wrong-status'
    if a[0]=='Optimal': return 'wrong-value' if p>z+tol else 'below' if p<z-tol else 'right'
    return 'lost'
def one(i):
    text,z=model(random.Random(S*1000003+i))
    with tempfile.TemporaryDirectory(dir='/dev/shm') as w:
        open(w+'/o','w').write(f'presolve = {P}\nthreads = 1\nmip_abs_gap = 0\nmip_rel_gap = 0\ntime_limit = 3\nlog_file = \n'); f=w+'/m.mps'; open(f,'w').write(text)
        a=[run(t,f,w) for t in T]
    k=[kind(q,z) for q in a]
    if any(q.startswith(('wrong','unread')) for q in k): open(f'{here}/feas/{S}-{i}-{P}.mps','w').write(text)
    return i,z,a,k
C=[collections.Counter() for _ in T]; pair=collections.Counter()
with ThreadPoolExecutor(2) as ex:
    for i,z,a,k in ex.map(one,range(N)):
        for q,c in zip(k,C): c[q]+=1
        pair[tuple(k)]+=1
        if any(q.startswith(('wrong','unread')) for q in k): print(S,i,'optimum',repr(z),*[f'{t} {q} {v}' for t,q,v in zip(T,k,a)],flush=True)
for t,c in zip(T,C): print(t,dict(c))
print('moved',{ ' > '.join(k):v for k,v in pair.items() if len(set(k))>1})
