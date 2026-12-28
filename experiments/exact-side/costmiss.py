"""costmiss.py KIND COUNT SEED TAG...: MIPs in which a row gives the continuous column y a value that is off a bound by a small miss e, and y gets a large cost once z is substituted (K y + c z = 0). KIND force: the row's largest activity is e above its side (e < 1e-14). KIND bin: s y + a - b = e with a, b of width 1, so a decides b and y but for e (1e-13 to 3e-12).
Judged against the exact optimum of the text and of its numbers as doubles (exactopt.py). WRONG: worse than both by more than 2e-6 + 1e-9 relative + one rounding of the side times y's final cost; gain: better than both. Prints counts and moves, keeps WRONG and moved models in keep-KIND-SEED"""
import sys,os,random,re,subprocess,tempfile,collections,concurrent.futures as cf
H=os.path.dirname(os.path.abspath(__file__)); sys.path[:0]=[H]
from exactlp import read
import exactopt
from decimal import Decimal as D
f=lambda d:format(D(d).normalize(),'f') if d else '0'
def draw(kind,seed,k):
    r=random.Random(f'costmiss-{kind}-{seed}-{k}'); s=r.choice([1,-1]); rows={'d':{}}; B={}; cost={}; I=[]
    e=D(r.randint(20,99))/D(10)**16 if kind=='force' else D(r.randint(1,30))/D(10)**13
    if kind=='force':
        # sum m_i u_i + s y = max - e: y must be -s e with every u at the end that the row asks for
        side=D(0)
        for i in range(r.randint(1,3)):
            u=f'u{i}'; m=r.choice([1,1,-1,-1,2]); U=r.randint(1,2); I.append(u); B[u]=(0,U); rows['d'][u]=D(m); side+=max(0,m*U)
        yv=-s*e; side-=e
    else:
        p,q=r.randint(0,3),r.randint(0,3); I+=['a','b']; B['a']=(p,p+1); B['b']=(q,q+1); rows['d']={'a':D(1),'b':D(-1)}; side=D(p-q)+e; yv=s*e
        if r.random()<.5: rows['g']={'a':D(1),'b':D(1)}
    rows['d']['y']=D(s); B['y']=(-r.randint(1,3),r.randint(1,3)); S={'d':side}; load=D(0)
    for i in range(r.choice([1,1,2])):
        K=r.randint(10**4,10**6); c=D(r.randint(1,9))/D(10)**r.choice([6,7]); z=f'z{i}'; cz=-r.randint(1,9) if i==0 or r.random()<.7 else r.randint(1,9)
        sg=-1 if yv>0 else 1; rows[f'r{i}']={'y':D(K),z:sg*c}; S[f'r{i}']=D(0); B[z]=(0,r.randint(1,100)); cost[z]=cz; load+=abs(cz)*K/c
    for u in I:
        if r.random()<.5: cost[u]=r.randint(-3,3)
    if 'g' in rows: S['g']=D(r.randint(p+q,p+q+1))
    cols=list(B); r.shuffle(cols); names=list(rows); r.shuffle(names)
    o='NAME a\nROWS\n N obj\n'+''.join(f" {'G' if n=='g' else 'E'} {n}\n" for n in names)+'COLUMNS\n'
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
def one(a):
    kind,seed,k,T=a; t,room=draw(kind,seed,k); z=[exactopt.mip(read(x.split('\n'))) for x in (t,stored(t))]
    if None in z: return k,t,None,None,None
    z=[float(v) for v in z]; tol=2e-6+1e-9*max(map(abs,z))+room; R=[];V=[]
    with tempfile.TemporaryDirectory(dir='/dev/shm') as w:
        open(w+'/m.mps','w').write(t); open(w+'/o','w').write('mip_rel_gap = 0\nmip_abs_gap = 0\nthreads = 1\ntime_limit = 5\n')
        for b in T:
            o=subprocess.run([os.path.expanduser('~/w/fresh/highs-'+b) if b!='U' else os.path.expanduser('~/.cache/mip-torture/highs-cli/bin/highs'),'--options_file',w+'/o',w+'/m.mps'],capture_output=True,text=True,cwd=w).stdout
            G=lambda q:(re.findall(r'\n  '+q+r' +(.*\S)',o) or ['?'])[-1]; st,db=G('Status'),G('Dual bound'); V.append(db)
            try: v=float(db)
            except ValueError: v=None
            R.append('WRONG' if 'nfeasible' in st or 'nbounded' in st or (v is not None and v==v and v>max(z)+tol) else st if st!='Optimal' else 'gain' if v<min(z)-tol else 'right')
    return k,t,z,R,V
if __name__=='__main__':
    kind,n,seed=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); T=sys.argv[4:]; C=collections.Counter(); M=collections.Counter(); keep=f'{H}/keep-{kind}-{seed}'; os.makedirs(keep,exist_ok=True)
    with cf.ProcessPoolExecutor(2) as ex:
        for k,t,z,R,V in ex.map(one,[(kind,seed,k,T) for k in range(n)],chunksize=8):
            if z is None: C['no exact optimum']+=1; continue
            for b,q in zip(T,R): C[b+' '+q]+=1
            if len(set(R))>1: M[' > '.join(R)]+=1
            if len(set(R))>1 or 'WRONG' in R: open(f'{keep}/{k}.mps','w').write(f'* exact {z} {R} {V}\n'+t)
    for q in sorted(C): print(q,C[q])
    for q in sorted(M): print('moved',q,M[q])
