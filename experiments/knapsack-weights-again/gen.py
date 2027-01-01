"""Writes one model twice from the same draw: as it is, and with the knapsack weights raised by lift.py.
bpk and vbp are the generators of gen_knap.py (T-01a29cd7-a726) with the same laws; the draws are new."""
import random,sys,os,json
from lift import lift
class M:
    def __init__(s): s.c=[]; s.r=[]
    def v(s,obj=0): s.c.append(obj); return len(s.c)-1
    def con(s,terms,sense,rhs): s.r.append((terms,sense,rhs))
    def write(s,path):
        cols=[[] for _ in s.c]
        for i,(t,_,_) in enumerate(s.r):
            for a,j in t: cols[j].append((i,a))
        o=["NAME toy","ROWS"," N obj"]+[f" {x[1]} r{i}" for i,x in enumerate(s.r)]+["COLUMNS"," M1 'MARKER' 'INTORG'"]
        for j,ob in enumerate(s.c):
            o.append(f" x{j} obj {ob!r}"); o+=[f" x{j} r{i} {a!r}" for i,a in cols[j]]
        o+=[" M2 'MARKER' 'INTEND'","RHS"]+[f" RHS r{i} {x[2]!r}" for i,x in enumerate(s.r) if x[2]]+["BOUNDS"]
        for j in range(len(s.c)): o+=[f" LO BND x{j} 0",f" UP BND x{j} 1"]
        open(path,"w").write("\n".join(o+["ENDATA"])+"\n")
def bpk(R):
    C=1000; n=20; w=[R.randint(180,600) for _ in range(n)]; bins=[]
    for x in sorted(w,reverse=True):
        for i in range(len(bins)):
            if bins[i]+x<=C: bins[i]+=x; break
        else: bins.append(x)
    B=len(bins); return n,w,[C]*B,[1]*B,[[0]*B for _ in range(n)]
def vbp(R):
    n=22; w=[R.randint(15,60) for _ in range(n)]; caps=[R.randint(80,130) for _ in range(14)]
    cost=[c+R.randint(-12,12) for c in caps]; return n,w,caps,cost,[[R.randint(0,4) for _ in range(14)] for _ in range(n)]
def model(d,raised):
    n,w,caps,cost,a=d; m=M(); B=len(caps); y=[m.v(c) for c in cost]; x=[[m.v(a[i][b]) for b in range(B)] for i in range(n)]
    for i in range(n): m.con([(1,x[i][b]) for b in range(B)],'E',1)
    up=0
    for b in range(B):
        u=lift(w,caps[b])[0] if raised else w; up+=u!=w
        m.con([(u[i],x[i][b]) for i in range(n)]+[(-caps[b],y[b])],'L',0)
    return m,up
if __name__=="__main__":
    out,count,tag=sys.argv[1],int(sys.argv[2]),sys.argv[3]; os.makedirs(out,exist_ok=True)
    for f,g in (("bpk",bpk),("vbp",vbp)):
        for i in range(count):
            d=g(random.Random(f"{f}-{tag}-{i}"))
            for arm in "plain","raised":
                m,up=model(d,arm=="raised"); m.write(f"{out}/{f}-{i}.{arm}.mps")
            print(json.dumps({"model":f"{f}-{i}","rows_raised":up,"data":d[:4]}))
