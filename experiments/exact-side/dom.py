"""dom.py COUNT SEED BUILD...: models of PRE-76. m a - (m-1) b - y = e with binaries a, b makes y an integer but for a small miss e that presolve records, and further rows share the miss among two or three continuous columns with parallel coefficients and different costs, so that one dominates another. The verdicts are those of var.py: WRONG is above the exact optimum of the text and of its numbers as doubles; gain is below both"""
import sys,os,random,collections,tempfile,concurrent.futures as cf
H=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,H)
from var import f,stored,solve,verdict
from exactlp import read
import exactopt
from decimal import Decimal as D
def draw(seed,k):
    r=random.Random(f'dom-{seed}-{k}'); m=r.choice([2,3,4]); e=D(r.randint(1,10))/D(10)**13
    B={'a':(0,1),'b':(0,1),'y':(0,1)}; I=['a','b']; cost={}; rows={'d':{'a':D(m),'b':D(1-m),'y':D(-1)}}; S={'d':e}; ty={'d':'E'}; load=D(0)
    for i in range(r.choice([1,1,1,2])):
        # K y + c (z +- v ...) = K: with a = b = 1, y = 1 - e, so c (z +- v ...) = K e
        K=r.randint(10**4,10**6); c=D(r.randint(1,9))/D(10)**r.choice([6,7]); n=f'r{i}'; rows[n]={'y':D(K)}; S[n]=D(K); ty[n]=r.choice('EEEL')
        for j in range(r.choice([2,2,2,3])):
            z=f'z{i}{j}'; g=1 if j==0 or r.random()<.75 else -1; rows[n][z]=g*c; B[z]=(0,r.randint(20,100)) if g>0 else (-r.randint(20,100),0)
            cost[z]=-g*r.randint(1,9); load+=abs(cost[z])*K/c
    for u in I:
        if r.random()<.5: cost[u]=r.randint(-3,3)
    cols=list(B); r.shuffle(cols); names=list(rows); r.shuffle(names)
    o='NAME a\nROWS\n N obj\n'+''.join(f" {ty[n]} {n}\n" for n in names)+'COLUMNS\n'
    for c in cols:
        t=(f' {c} obj {cost[c]}\n' if cost.get(c) else '')+''.join(f' {c} {n} {f(rows[n][c])}\n' for n in names if c in rows[n])
        o+=(" M 'MARKER' 'INTORG'\n"+t+" M 'MARKER' 'INTEND'\n") if c in I else t
    o+='RHS\n'+''.join(f' RHS {n} {f(S[n])}\n' for n in names)+'BOUNDS\n'+''.join(f' LO BND {c} {B[c][0]}\n UP BND {c} {B[c][1]}\n' for c in cols)+'ENDATA\n'
    return o,float(load)*2.3e-16
def one(a):
    seed,k,T=a; t,room=draw(seed,k); z=[exactopt.mip(read(x.split('\n'))) for x in (t,stored(t))]
    if None in z: return k,t,None,None,None
    z=[float(v) for v in z]
    with tempfile.TemporaryDirectory(dir='/dev/shm') as w: Q=[solve(b,t,w) for b in T]
    return k,t,z,[verdict(*q,z,room) for q in Q],[q[1] for q in Q]
if __name__=='__main__':
    n,seed=int(sys.argv[1]),int(sys.argv[2]); T=sys.argv[3:]; C=collections.Counter(); keep=f'{H}/keep-{seed}'; os.makedirs(keep,exist_ok=True)
    with cf.ProcessPoolExecutor(1) as ex:
        for k,t,z,R,V in ex.map(one,[(seed,k,T) for k in range(n)],chunksize=4):
            if z is None: C['no exact optimum']+=1; continue
            C[' > '.join(R)]+=1
            if len(set(R))>1 or 'WRONG' in R: open(f'{keep}/{k}.mps','w').write(f'* exact {z} {R} {V}\n'+t)
    print(T)
    for q,v in C.most_common(): print('  ',v,q)
