# exactlp.py: exact rational test of an MPS model. bounded(): no ray of the LP relaxation gains. feasible(): the LP relaxation has a point
import sys
from fractions import Fraction as F
def read(L):
    s='';mx=False;rows={};cols={};ints=set();isint=False;c={};A={};b={};rg={};lo={};up={};obj=None
    for l in L:
        w=l.split()
        if not w: continue
        if l[0]!=' ': s=w[0]; continue
        if s=='OBJSENSE': mx=w[0].startswith('MAX')
        elif s=='ROWS':
            if w[0]=='N': obj=w[1]
            else: rows[w[1]]=w[0]
        elif s=='COLUMNS':
            if w[1]=="'MARKER'": isint=w[2]=="'INTORG'"; continue
            j=w[0]
            if j not in cols: cols[j]=1; lo[j]=F(0); up[j]=None
            if isint: ints.add(j)
            for r,v in zip(w[1::2],w[2::2]):
                if r==obj: c[j]=F(v)
                else: A.setdefault(r,{})[j]=F(v)
        elif s=='RHS':
            for r,v in zip(w[1::2],w[2::2]): b[r]=F(v)
        elif s=='RANGES':
            for r,v in zip(w[1::2],w[2::2]): rg[r]=F(v)
        elif s=='BOUNDS':
            t,j=w[0],w[2]; v=F(w[3]) if len(w)>3 else None
            if t=='FR': lo[j]=up[j]=None
            elif t=='MI': lo[j]=None
            elif t=='PL': up[j]=None
            elif t=='LO': lo[j]=v
            elif t=='UP': up[j]=v
            elif t=='FX': lo[j]=up[j]=v
    R=[]
    for r,t in rows.items():
        v=b.get(r,F(0)); l,u=(None,v) if t=='L' else (v,None) if t=='G' else (v,v)
        if r in rg:
            q=rg[r]
            if t=='L': l=v-abs(q)
            elif t=='G': u=v+abs(q)
            elif q>=0: u=v+q
            else: l=v+q
        R.append((A.get(r,{}),l,u))
    return mx,list(cols),{j:(-c.get(j,F(0)) if mx else c.get(j,F(0))) for j in cols},R,lo,up,ints
def simplex(T,basis,cost):   # rows T: coefficients + [rhs>=0]; minimise cost over x>=0. Bland. returns the optimum
    n=len(cost); z=list(cost)+[F(0)]
    for i,k in enumerate(basis):
        if z[k]: f=z[k]; z=[a-f*q for a,q in zip(z,T[i])]
    while True:
        e=next((j for j in range(n) if z[j]<0),None)
        if e is None: return -z[-1]
        c=[(T[i][-1]/T[i][e],basis[i],i) for i in range(len(T)) if T[i][e]>0]
        if not c: return None
        i=min(c)[2]; p=T[i][e]; T[i]=[a/p for a in T[i]]
        for k in range(len(T)):
            if k!=i and T[k][e]: f=T[k][e]; T[k]=[a-f*q for a,q in zip(T[k],T[i])]
        f=z[e]; z=[a-f*q for a,q in zip(z,T[i])]; basis[i]=e
def bounded(m):
    mx,cols,c,R,lo,up,_=m; V=[(j,s) for j in cols for s in (1,-1) if (up[j] if s>0 else lo[j]) is None]; I=[]
    for a,l,u in R:
        r=[a.get(j,F(0))*s for j,s in V]
        if u is not None: I.append((r,F(0)))
        if l is not None: I.append(([-v for v in r],F(0)))
    for k in range(len(V)): I.append(([F(int(i==k)) for i in range(len(V))],F(1)))
    N=len(I); T=[r+[F(int(i==k)) for i in range(N)]+[b] for k,(r,b) in enumerate(I)]
    return simplex(T,[len(V)+k for k in range(N)],[c[j]*s for j,s in V]+[F(0)]*N)==0
def feasible(m):
    mx,cols,c,R,lo,up,_=m; V=[];base={}
    for j in cols:
        if lo[j] is not None: base[j]=lo[j]; V.append((j,1))
        elif up[j] is not None: base[j]=up[j]; V.append((j,-1))
        else: base[j]=F(0); V+=[(j,1),(j,-1)]
    I=[]
    for a,l,u in R+[({j:F(1)},None,up[j]) for j in cols if lo[j] is not None and up[j] is not None]:
        r=[a.get(j,F(0))*s for j,s in V]; k=sum(v*base[j] for j,v in a.items())
        if u is not None: I.append((r,u-k))
        if l is not None: I.append(([-v for v in r],k-l))
    N=len(I); art=[i for i in range(N) if I[i][1]<0]; T=[];B=[];nv=len(V)
    for i,(r,b) in enumerate(I):
        s=[F(int(i==k)) for k in range(N)]; t=[F(int(i==k)) for k in art]
        if b<0: T.append([-v for v in r]+[-v for v in s]+t+[-b]); B.append(nv+N+art.index(i))
        else: T.append(r+s+t+[b]); B.append(nv+i)
    return simplex(T,B,[F(0)]*(nv+N)+[F(1)]*len(art))==0
if __name__=='__main__':
    for f in sys.argv[1:]:
        m=read(open(f).read().split('\n')); print(f.split('/')[-1],'LP feasible',feasible(m),'bounded',bounded(m),'integer columns',len(m[6]))
