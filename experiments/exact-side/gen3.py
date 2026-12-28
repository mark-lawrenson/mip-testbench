"""gen3.py COUNT SEED TAG...: MIPs in which a continuous column y is an integer but for a small miss e (1e-14 to 3e-12), written out in the side of the equation that defines it: d y - d sum m_i u_i = d (n + e). Each main row a x + K y + c z = S has integers a, K, S, a term a x far above the others, and a small c, so z must be -K e / c, which is checked in fractions. z has a cost and so shows whether the miss was lost. Kinds: one, two (two main rows), chain (y2 = y + integers, with a miss of its own), scaled (d has decimals), wideu (large u).
The point is the only one for the z, so in a minimisation a dual bound or an "Optimal" above its value is WRONG whatever the tolerances (up to the storage error of the text, magnified). A value below it is a gain within the tolerance: counted as GAIN, not wrong. With SMALLX=1 in the environment the x are at most 300, so that no row has a large side whose room could hide the miss. With SMALLX=0 there is no x at all, and the main rows often have a side of zero. Prints counts and saves WRONG and moved models in keep3-SEED, keep3s-SEED or keep3n-SEED"""
import sys,os,re,random,tempfile,collections,concurrent.futures as cf
from fractions import Fraction as F
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from gen2 import dec,solve,HERE
EPS=F(1,2**52)
SMALL=os.environ.get('SMALLX')=='1'
NOX=os.environ.get('SMALLX')=='0'
def model(seed,k):
    r=random.Random(seed*1000003+k); kind=r.choice(['one','one','two','chain','scaled','wideu'])
    P={};C=collections.defaultdict(dict);S={};B={};I=set();cost={};Y=[];storage=F(0)
    prev=None
    for j in range(2 if kind=='chain' else 1):
        d=F(1) if kind!='scaled' else r.choice([F(1,10),F(3,10),F(1,4),F(7,100),F(2),F(3),F(-1,10),F(-3)])
        if r.random()<.2: d=-d
        e=r.choice([-1,1])*F(r.randint(1,99),10**r.choice([13,13,13,14])) if r.random()<.93 else F(0)
        if r.random()<.1: e*=3
        U=10**5 if kind=='wideu' else 2; s=F(0); lo=hi=F(0)
        for i in range(r.randint(2,3)):
            u=f'u{j}{i}'; m=r.choice([1,1,1,2,3])*r.choice([-1,1,1]); v=r.randint(0,U); P[u]=F(v); B[u]=(0,U); I.add(u); C[f'd{j}'][u]=-d*m; s+=m*v; lo+=min(0,m*U); hi+=max(0,m*U)
        if prev: C[f'd{j}'][prev]=-d; s+=P[prev]
        n=-s if NOX and r.random()<.7 and s.denominator==1 else r.randint(-3,3); y=f'y{j}'; P[y]=s+n+e; C[f'd{j}'][y]=d; S[f'd{j}']=d*(n+e)
        w=r.choice([1,1,2,5]); B[y]=(int(P[y]//1)-w,int(P[y]//1)+1+w); Y.append((y,e if not prev else e+Y[0][1],B[y][1]-B[y][0],d*(n+e)/d)); prev=y
    for i in range(2 if kind=='two' or (kind=='chain' and r.random()<.5) else 1):
        y,e,width,side=Y[-1] if i==0 else Y[0]
        K=r.choice([-1,1])*r.randint(10**r.randint(2,4),10**r.randint(5,6))
        c=F(r.randint(1,9),10**8)*10**r.choice([0,0,1,2]); target=abs(K*e/c)
        if K*e>0: c=-c
        if K*e==0 or target>10**4: c=F(r.randint(1,9),100); c=-c if K*e>0 else c
        z=-K*e/c; zu=int(z)+r.choice([1,2,20,100]); a=abs(K)*(width+1)+r.randint(1,10**5)+1
        assert 0<=z<=zu and a>abs(K)*width+abs(c)*zu and abs(K)>abs(c)*zu
        x=r.randint(0,300) if SMALL else r.randint(10**4,min(10**8,(2**53-10**9)//a)); fixed=r.random()<.5
        if NOX: x=0
        else: P[f'x{i}']=F(x); I.add(f'x{i}'); B[f'x{i}']=(x,x) if fixed else (0,x+r.randint(0,9))
        P[f'z{i}']=z; B[f'z{i}']=(0,zu); cost[f'z{i}']=F(r.choice([-1,1])*r.randint(1,9)); C[f'r{i}']={**({} if NOX else {f'x{i}':F(a)}),y:F(K),f'z{i}':c}
        S[f'r{i}']=F(a*x)+K*P[y]+c*z; assert S[f'r{i}'].denominator==1 and abs(S[f'r{i}'])<2**53
        storage+=abs(cost[f'z{i}']*K/c)*EPS*(4+4*abs(side)+(sum(abs(v)*P[q] for q,v in C['d0'].items() if q[0]=='u')/abs(C['d0']['y0']) if kind in('scaled','wideu','chain') else 0))
    val=sum(v*P[q] for q,v in cost.items())
    assert all(sum(v*P[q] for q,v in row.items())==S[n] for n,row in C.items())
    order=list(P); r.shuffle(order); names=list(C); r.shuffle(names)
    o='NAME w\nROWS\n N obj\n'+''.join(f' E {n}\n' for n in names)+'COLUMNS\n'
    for q in order:
        if q in I: o+=" M 'MARKER' 'INTORG'\n"
        o+=f' {q} obj {dec(cost.get(q,F(0)))}\n'+''.join(f' {q} {n} {dec(C[n][q])}\n' for n in names if q in C[n])
        if q in I: o+=" M 'MARKER' 'INTEND'\n"
    o+='RHS\n'+''.join(f' RHS {n} {dec(F(S[n]))}\n' for n in names)+'BOUNDS\n'+''.join(f' LO BND {q} {B[q][0]}\n UP BND {q} {B[q][1]}\n' for q in order)+'ENDATA\n'
    return kind,o,float(val),float(F(1,10**6)+abs(val)/10**8+2*storage)
def main():
    N,SEED,TAGS=int(sys.argv[1]),int(sys.argv[2]),sys.argv[3:]
    def one(k):
        kind,text,val,room=model(SEED,k)
        with tempfile.TemporaryDirectory(dir='/dev/shm') as w:
            open(w+'/m.mps','w').write(text); open(w+'/o','w').write('mip_abs_gap = 0\nmip_rel_gap = 0\nthreads = 1\ntime_limit = 1\n'); R=[solve(t,w+'/m.mps',w) for t in TAGS]
        out=[]
        for st,p,d in R:
            f=lambda x: float(x) if re.match(r'^-?[\d.]+(e[-+]?\d+)?$',x) else None
            bad='nfeasible' in st or 'nbounded' in st or (f(d) is not None and f(d)>val+room) or (st=='Optimal' and (f(p) is None or f(p)>val+room))
            out.append('WRONG '+st if bad else 'GAIN '+st if st=='Optimal' and f(p)<val-room else st)
        return k,kind,text,val,room,out,R
    cnt=collections.Counter(); moved=collections.Counter(); keep=f'{HERE}/keep3{"s" if SMALL else "n" if NOX else ""}-{SEED}'; os.makedirs(keep,exist_ok=True); rooms=[]
    with cf.ThreadPoolExecutor(2) as ex:
        for k,kind,text,val,room,s,R in ex.map(one,range(N)):
            rooms.append(room)
            for t,q in zip(TAGS,s): cnt[t,q]+=1
            if len(set(s))>1: moved[kind,' > '.join(s)]+=1
            if len(set(s))>1 or any('WRONG' in q for q in s): open(f'{keep}/{kind}-{k}.mps','w').write(f'* planted {val!r} room {room:.3g} '+' | '.join(map(str,R))+'\n'+text)
    print('median room',sorted(rooms)[N//2],'above 0.01:',sum(x>.01 for x in rooms))
    for q,c in sorted(cnt.items()): print(*q,c)
    for q,c in sorted(moved.items()): print('moved',*q,c)
if __name__=='__main__': main()
