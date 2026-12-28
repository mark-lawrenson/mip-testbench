# exactopt.py FILE...: exact optimum of the LP relaxation, and of the MIP by branch and bound over rationals (at most 400 nodes), with the largest |x| of the point
import sys,os; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from exactlp import read,F
import math
def lp(m,lo,up):
    mx,cols,c,R,_,_,_=m; V=[];base={}
    for j in cols:
        if lo[j] is not None and up[j] is not None and lo[j]>up[j]: return None
        if lo[j] is not None: base[j]=lo[j]; V.append((j,1))
        elif up[j] is not None: base[j]=up[j]; V.append((j,-1))
        else: base[j]=F(0); V+=[(j,1),(j,-1)]
    I=[]
    for a,l,u in R+[({j:F(1)},None,up[j]) for j in cols if lo[j] is not None and up[j] is not None]:
        r=[a.get(j,F(0))*s for j,s in V]; k=sum(v*base[j] for j,v in a.items())
        if u is not None: I.append((r,u-k))
        if l is not None: I.append(([-v for v in r],k-l))
    N=len(I); art=[i for i in range(N) if I[i][1]<0]; nv=len(V); T=[];B=[]
    for i,(r,b) in enumerate(I):
        s=[F(int(i==k)) for k in range(N)]; t=[F(int(i==k)) for k in art]
        if b<0: T.append([-v for v in r]+[-v for v in s]+t+[-b]); B.append(nv+N+art.index(i))
        else: T.append(r+s+t+[b]); B.append(nv+i)
    def run(cost,n):
        z=list(cost)+[F(0)]
        for i,k in enumerate(B):
            if z[k]: f=z[k]; z=[a-f*q for a,q in zip(z,T[i])]
        while True:
            e=next((j for j in range(n) if z[j]<0),None)
            if e is None: return -z[-1]
            C=[(T[i][-1]/T[i][e],B[i],i) for i in range(len(T)) if T[i][e]>0]
            if not C: return 'unbounded'
            i=min(C)[2]; p=T[i][e]; T[i]=[a/p for a in T[i]]
            for k in range(len(T)):
                if k!=i and T[k][e]: f=T[k][e]; T[k]=[a-f*q for a,q in zip(T[k],T[i])]
            f=z[e]; z=[a-f*q for a,q in zip(z,T[i])]; B[i]=e
    W=nv+N+len(art)
    if run([F(0)]*(nv+N)+[F(1)]*len(art),W)!=0: return None
    for i in range(N):
        if B[i]>=nv+N:
            e=next((j for j in range(nv+N) if T[i][j]),None)
            if e is None: continue
            p=T[i][e]; T[i]=[a/p for a in T[i]]
            for k in range(N):
                if k!=i and T[k][e]: f=T[k][e]; T[k]=[a-f*q for a,q in zip(T[k],T[i])]
            B[i]=e
    z=run([c[j]*s for j,s in V]+[F(0)]*(N+len(art)),nv+N)
    if z=='unbounded': return z
    x=dict(base)
    for i,k in enumerate(B):
        if k<nv: x[V[k][0]]+=V[k][1]*T[i][-1]
    return z+sum(c[j]*base[j] for j in cols),x
def optimum(m):
    root=lp(m,m[4],m[5]); return None if root in (None,'unbounded') else (float((-1 if m[0] else 1)*root[0]),float(max(abs(v) for v in root[1].values())))
def mip(m):
    s=-1 if m[0] else 1; best=None; n=0; Q=[(m[4],m[5])]
    while Q and n<400:
        lo,up=Q.pop(); n+=1; r=lp(m,lo,up)
        if r is None: continue
        if r=='unbounded': return None
        z,x=r
        if best is not None and z>=best: continue
        j=next((j for j in sorted(m[6]) if x[j].denominator!=1),None)
        if j is None: best=z; continue
        k=math.floor(x[j]); Q.append((lo,{**up,j:F(k)})); Q.append(({**lo,j:F(k+1)},up))
    return None if Q or best is None else float(s*best)
if __name__=='__main__':
  for f in sys.argv[1:]:
      m=read(open(f).read().split('\n')); s=-1 if m[0] else 1; root=lp(m,m[4],m[5]); best=None; n=0; Q=[(m[4],m[5])]; name='/'.join(f.split('/')[-2:])
      if root is None or root=='unbounded': print(name,root); continue
      while Q and n<400:
          lo,up=Q.pop(); n+=1; r=lp(m,lo,up)
          if r is None: continue
          z,x=r
          if best and z>=best[0]: continue
          j=next((j for j in sorted(m[6]) if x[j].denominator!=1),None)
          if j is None: best=r; continue
          k=math.floor(x[j]); Q.append((lo,{**up,j:F(k)})); Q.append(({**lo,j:F(k+1)},up))
      print(name,'LP',float(s*root[0]),'MIP',float(s*best[0]) if best else None,'proven' if not Q else 'open','nodes',n,'max|x| %.3g'%max(abs(v) for v in best[1].values()) if best else '',flush=True)
