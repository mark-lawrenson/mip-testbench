"""gen2.py COUNT SEED TAG...: MIPs with a unique solution, planted and checked in fractions. Row j is (earlier columns) + a_j x_j + c_j z_j = side, x_j integer and large, 0 <= z_j <= zu_j with |c_j| zu_j < |a_j|, so x_j and then z_j have one value. Kinds: int (all integers), side (sides with decimals, some that a double rounds to an integer), coef (coefficients with decimals), both.
LOOSE: Optimal or a dual bound off the planted value by more than what rows missed by 2e-6 can give. WRONG: infeasible, unbounded, or off by more than integers missed by 2e-6 can give as well. A move to LOOSE or WRONG has to be traced. Prints counts by kind and saves WRONG and moved models in keep2-SEED"""
import sys,os,re,random,subprocess,tempfile,collections,concurrent.futures as cf
from fractions import Fraction as F
H=os.path.expanduser; HERE=os.path.dirname(os.path.abspath(__file__))
def dec(q):
    """the decimal of a fraction whose denominator divides a power of ten"""
    n=0
    while q.denominator!=1: q*=10; n+=1; assert n<40
    s=str(abs(q.numerator)).rjust(n+1,'0'); return ('-' if q<0 else '')+(s[:-n]+'.'+s[-n:] if n else s)
def model(seed,k):
    r=random.Random(seed*1000003+k); kind=r.choice(['int','int','side','side','coef','both']); I=lambda m:r.choice([-1,1])*r.randint(1,m)
    p=r.randint(1,3); X=[];Z=[];rows=[];err=[];wide=[];ub=[]
    for j in range(p):
        x=r.randint(10**3,3*10**8); a=F(I(400000)); c=F(I(12)) if r.random()<.6 else F(I(999),10**r.choice([1,2,3]))
        if kind in('int','side'): c=F(I(12))
        if kind in('coef','both') and r.random()<.5: a+=F(I(999),10**r.choice([3,5,7,9]))
        row={}
        for i in range(j):
            if r.random()<.6: row['x%d'%i]=F(I(400000))
            if r.random()<.4: row['z%d'%i]=F(I(9))
        zu=min(F(r.randint(1,200)),F(int(abs(a)*F(9,10)/abs(c)))); z=F(r.randint(0,int(zu)))
        if zu<1: return model(seed+7919,k)
        if kind in('side','both') and r.random()<.7: z=min(zu,z+F(r.randint(1,999),10**r.choice([1,3,4,6])))
        row['x%d'%j]=a; row['z%d'%j]=c; X.append(x); Z.append(z); ub.append((x+r.choice([0,0,1,7]),zu))
        P={**{'x%d'%i:F(v) for i,v in enumerate(X)},**{'z%d'%i:v for i,v in enumerate(Z)}}
        rows.append((row,sum(v*P[q] for q,v in row.items())))
        err.append((F(2,10**6)+sum(abs(v)*err[int(q[1:])] for q,v in row.items() if q[0]=='z' and int(q[1:])<j))/abs(c))
    for j,(row,_) in enumerate(rows): wide.append(sum(abs(v)*(F(2,10**6) if q[0]=='x' else wide[int(q[1:])]) for q,v in row.items() if q!='z%d'%j)/abs(row['z%d'%j])+err[j])
    cost={'z%d'%j:F(I(9)) for j in range(p)}
    if r.random()<.3: cost['x0']=F(I(3))
    val=sum(v*P[q] for q,v in cost.items()); room=sum(abs(v)*err[int(q[1:])] for q,v in cost.items() if q[0]=='z')
    loose=sum(abs(v)*wide[int(q[1:])] for q,v in cost.items() if q[0]=='z')+F(3,10**6)
    o='NAME w\nROWS\n N obj\n'+''.join(f' E r{i}\n' for i in range(p))+'COLUMNS\n'
    for q in P:
        e=[('obj',cost.get(q,F(0)))]+[(f'r{i}',w[0][q]) for i,w in enumerate(rows) if q in w[0]]
        if q[0]=='x': o+=" M 'MARKER' 'INTORG'\n"
        o+=''.join(f' {q} {n} {dec(v)}\n' for n,v in e)
        if q[0]=='x': o+=" M 'MARKER' 'INTEND'\n"
    o+='RHS\n'+''.join(f' RHS r{i} {dec(w[1])}\n' for i,w in enumerate(rows))+'BOUNDS\n'+''.join(f' UP BND x{j} {a}\n UP BND z{j} {dec(b)}\n' for j,(a,b) in enumerate(ub))+'ENDATA\n'
    # read the text back
    sec='';A=collections.Counter();R={}
    for l in o.splitlines():
        w=l.split()
        if l[0]!=' ': sec=w[0]
        elif sec=='COLUMNS' and 'MARKER' not in l: A[w[1]]+=F(w[2])*P[w[0]]
        elif sec=='RHS': R[w[1]]=F(w[2])
        elif sec=='BOUNDS': assert 0<=P[w[2]]<=F(w[3])
    assert A['obj']==val and all(A[f'r{i}']==R[f'r{i}'] for i in range(p)),o
    return kind,o,float(val),float(room+F(1,10**6)+abs(val)/10**9),float(loose+room+abs(val)/10**5)
def solve(t,f,w):
    b=H('~/.cache/mip-torture/highs-cli/bin/highs') if t=='U' else H('~/w/fresh/highs-')+t
    p=subprocess.run([b,'--options_file',w+'/o',f],capture_output=True,text=True,cwd=w,timeout=30,env={**os.environ,**({'EXMUT':'1'} if t=='EXM' else {})})
    g=lambda k:(re.findall(r'^  '+k+r'\s+(\S.*?)\s*$',p.stdout,re.M) or re.findall(r'^Model status\s*: (.*)$',p.stdout,re.M) or ['?'])[-1]
    # the value of the returned point: "Primal bound" can miss it (a known fault)
    v=re.findall(r'^\s+(\S+) \(objective\)',p.stdout,re.M)
    return g('Status'),v[-1] if v else g('Primal bound'),g('Dual bound')
def main():
    N,SEED,TAGS=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3:]
    def one(k):
        kind,text,val,room,loose=model(SEED,k)
        with tempfile.TemporaryDirectory(dir='/dev/shm') as w:
            open(w+'/m.mps','w').write(text); open(w+'/o','w').write('mip_abs_gap = 0\nmip_rel_gap = 0\nthreads = 1\ntime_limit = 1\n'); R=[solve(t,w+'/m.mps',w) for t in TAGS]
        out=[]
        for st,p,d in R:
            f=lambda x: float(x) if re.match(r'^-?[\d.]+(e[-+]?\d+)?$',x) else None
            off=lambda e: 'nfeasible' in st or 'nbounded' in st or (f(d) is not None and f(d)>val+e) or (st=='Optimal' and (f(p) is None or abs(f(p)-val)>e))
            out.append(('WRONG ' if off(loose) else 'LOOSE ' if off(room) else '')+st)
        return k,kind,text,val,room,out,R
    cnt=collections.Counter(); moved=collections.Counter(); keep=f'{HERE}/keep2-{SEED}'; os.makedirs(keep,exist_ok=True)
    with cf.ThreadPoolExecutor(2) as ex:
        for k,kind,text,val,room,s,R in ex.map(one,range(N)):
            for t,q in zip(TAGS,s): cnt[t,kind,q]+=1
            if len(set(s))>1: moved[kind,' > '.join(s)]+=1
            if len(set(s))>1 or any('WRONG' in q for q in s): open(f'{keep}/{kind}-{k}.mps','w').write(f'* planted {val!r} room {room:.3g} '+' | '.join(map(str,R))+'\n'+text)
    for q,c in sorted(cnt.items()): print(*q,c)
    for q,c in sorted(moved.items()): print('moved',*q,c)
if __name__=='__main__': main()
