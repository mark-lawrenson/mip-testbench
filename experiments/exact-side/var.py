"""var.py KIND COUNT SEED BUILD...: costmiss.py with other structures. BUILD is a name in ~/build/r19-bin, NAME:off for presolve off, NAME:mask for presolve_rule_off
KIND = place-link. place: force (row forcing but for e<1e-14, 1-3 integers), one (one integer, so a doubleton), ineq (force as an inequality), bin (simple probing), sing (integers fixed by a second row, y=e left alone), par (y is the difference of two parallel rows)
link, how the cost reaches y: dbl (K y + c z = 0), two (two z in the row), ineq (K y + c z <= 0), chain (z through w)"""
import sys,os,random,re,subprocess,tempfile,collections,concurrent.futures as cf
H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H)
from exactlp import read
import exactopt
from decimal import Decimal as D
f=lambda d:format(D(d).normalize(),'f') if d else '0'
def draw(kind,seed,k):
    place,link=kind.split('-'); r=random.Random(f'var-{kind}-{seed}-{k}'); s=r.choice([1,-1]); rows={'d':{}}; ty={'d':'E'}; B={}; cost={}; I=[]
    e=D(r.randint(20,99))/D(10)**16 if place in('force','one','ineq','half','halfineq') else D(r.randint(1,30))/D(10)**13
    B['y']=(-r.randint(1,3),r.randint(1,3)); S={}
    if place in('force','one','ineq','half','halfineq'):
        side=D(0)
        for i in range(1 if place=='one' else r.randint(2,3)):
            u=f'u{i}'; m=r.choice([1,1,-1,-1,2]) if 'half' not in place else r.choice([1,-1,2])*D('1.5' if i else '1'); U=r.randint(1,2); I.append(u); B[u]=(0,U); rows['d'][u]=D(m); side+=max(D(0),m*U)
        yv=-s*e; side-=e
        # y ends at a bound of 0 so that the row is forcing with the u at their ends
        B['y']=(0,B['y'][1]) if s<0 else (B['y'][0],0)
        if place in('ineq','halfineq'): ty['d']='G'
    elif place=='bin':
        p,q=r.randint(0,3),r.randint(0,3); I+=['a','b']; B['a']=(p,p+1); B['b']=(q,q+1); rows['d']={'a':D(1),'b':D(-1)}; side=D(p-q)+e; yv=s*e
        if r.random()<.5: rows['g']={'a':D(1),'b':D(1)}; ty['g']='G'; S['g']=D(r.randint(p+q,p+q+1))
    elif place=='hide':
        # y + u0 + 1.5 u1 + p x - q v <= e, p x = q and v = 1 by rows of their own: exactly y <= e, but q/p is rounded
        s=1; p=r.choice([3,7,11,13]); q=r.choice([100,1000,10000]); e=D(r.randint(2,60))/D(10)**14; I+=['u0','u1','v']; B['u0']=(0,2); B['u1']=(0,2); B['v']=(0,3); B['x']=(0,10000); B['y']=(0,2)
        rows['d']={'u0':D(1),'u1':D('1.5'),'x':D(p),'v':D(-q)}; ty['d']='L'; rows['g']={'x':D(p)}; S['g']=D(q); ty['g']='E'; rows['h']={'v':D(1)}; S['h']=D(1); ty['h']='E'; side=e; yv=e
    elif place=='bin2':
        # m a - (m-1) b - y = e with y in [0,1]: a = 1 gives b = 1 and y = 1 - e, and presolve takes y = a
        s=-1; m=r.choice([2,3,4]); I+=['a','b']; B['a']=(0,1); B['b']=(0,1); B['y']=(0,1); rows['d']={'a':D(m),'b':D(1-m)}; side=e; yv=-e
    elif place=='sing':
        I+=['a','b']; B['a']=(0,2); B['b']=(0,2); rows['d']={'a':D(1),'b':D(1)}; rows['g']={'a':D(1),'b':D(1)}; t=r.choice([0,1,2,4]); S['g']=D(t); ty['g']='E'; side=D(t)+e; yv=s*e
        if r.random()<.5: B['y']=(0,B['y'][1]) if s>0 else (B['y'][0],0)
    else:
        I+=['a','b']; B['a']=(0,2); B['b']=(0,2); B['x']=(0,3); ms=[D(r.choice([1,-1,2])) for _ in range(2)]; q=r.choice([1,2])
        rows['d']={'a':ms[0],'b':ms[1],'x':D(1)}; rows['g']={'a':q*ms[0],'b':q*ms[1],'x':D(q)}; t=r.randint(1,3); S['g']=D(q*t); ty['g']='E'; side=D(t)+e; yv=s*e
    rows['d']['y']=D(s); S['d']=side; load=D(0)
    for i in range(r.choice([1,1,2])):
        K=r.randint(10**4,10**6); c=D(r.randint(1,9))/D(10)**r.choice([6,7]); z=f'z{i}'; n=f'r{i}'; cz=-r.randint(1,9) if i==0 or r.random()<.7 or link=='ineq' else r.randint(1,9)
        sg=-1 if yv>0 else 1; rows[n]={'y':D(K),z:sg*c}; S[n]=D(K) if place=='bin2' else D(0); ty[n]='E'; B[z]=(0,r.randint(1,100)); cost[z]=cz; load+=abs(cz)*K/c
        if link=='two': z2=f'v{i}'; rows[n][z2]=sg*c*r.choice([1,2,3]); B[z2]=(0,r.randint(1,100)); cost[z2]=-r.randint(1,9)
        if link=='ineq': ty[n]='L' if sg>0 else 'G'
        if link=='chain': w=f'w{i}'; rows[n]={'y':D(K),w:D(sg)}; B[w]=(0,10); rows['q'+n]={w:D(-1),z:c}; S['q'+n]=D(0); ty['q'+n]='E'
    for u in I:
        if r.random()<.5: cost[u]=r.randint(-3,3)
    cols=list(B); r.shuffle(cols); names=list(rows); r.shuffle(names)
    o='NAME a\nROWS\n N obj\n'+''.join(f" {ty[n]} {n}\n" for n in names)+'COLUMNS\n'
    for c in cols:
        t=''.join(f' {c} {n} {f(rows[n][c])}\n' for n in names if c in rows[n]); t=(f' {c} obj {cost[c]}\n' if cost.get(c) else '')+t
        o+=(" M 'MARKER' 'INTORG'\n"+t+" M 'MARKER' 'INTEND'\n") if c in I else t
    o+='RHS\n'+''.join(f' RHS {n} {f(S[n])}\n' for n in names if S[n])+'BOUNDS\n'+''.join(f' LO BND {c} {B[c][0]}\n UP BND {c} {B[c][1]}\n' for c in cols)+'ENDATA\n'
    return o,float(load)*2.3e-16*max(1,abs(float(side)))
def stored(t):
    o=[]
    for l in t.split('\n'):
        c=l.split()
        if l.startswith(' ') and len(c)>2 and 'MARKER' not in l: c[-1]=format(D(float(c[-1])),'f'); l=' '+' '.join(c)
        o.append(l)
    return '\n'.join(o)
def solve(b,t,w,extra=''):
    env=dict(os.environ)
    if '@' in b: v,_,b=b.partition('@'); env.update({x:'1' for x in v.split(',')})
    b,_,m=b.partition(':'); open(w+'/m.mps','w').write(t); open(w+'/o','w').write('mip_rel_gap = 0\nmip_abs_gap = 0\nthreads = 1\ntime_limit = 5\n'+('presolve = off\n' if m=='off' else f'presolve_rule_off = {m}\n' if m else ''))
    o=subprocess.run([os.path.expanduser('~/w/fresh/highs-'+b),'--options_file',w+'/o',w+'/m.mps'],capture_output=True,text=True,cwd=w,env=env).stdout
    G=lambda q:(re.findall(r'\n  '+q+r' +(.*\S)',o) or ['?'])[-1]; return G('Status'),G('Dual bound')
def verdict(st,db,z,room):
    tol=2e-6+1e-9*max(map(abs,z))+room
    try: v=float(db)
    except ValueError: v=None
    return 'WRONG' if 'nfeasible' in st or 'nbounded' in st or (v is not None and v==v and v>max(z)+tol) else st if st!='Optimal' else 'gain' if v<min(z)-tol else 'right'
def one(a):
    kind,seed,k,T=a; t,room=draw(kind,seed,k); z=[exactopt.mip(read(x.split('\n'))) for x in (t,stored(t))]
    if None in z: return k,t,None,None,None
    z=[float(v) for v in z]
    with tempfile.TemporaryDirectory(dir='/dev/shm') as w: Q=[solve(b,t,w) for b in T]
    return k,t,z,[verdict(*q,z,room) for q in Q],[q[1] for q in Q]
if __name__=='__main__':
    kind,n,seed=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); T=sys.argv[4:]; C=collections.Counter(); keep=f'{H}/keep-{kind}-{seed}'; os.makedirs(keep,exist_ok=True)
    with cf.ProcessPoolExecutor(2) as ex:
        for k,t,z,R,V in ex.map(one,[(kind,seed,k,T) for k in range(n)],chunksize=4):
            if z is None: C['no exact optimum']+=1; continue
            C[' > '.join(R)]+=1
            if len(set(R))>1 or 'WRONG' in R: open(f'{keep}/{k}.mps','w').write(f'* exact {z} {R} {V}\n'+t)
    print(kind,T)
    for q,v in C.most_common(): print('  ',v,q)
