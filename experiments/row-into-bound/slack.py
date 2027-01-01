# usage: slack.py IN.mps[.gz] OUT.mps [MAXFILL=0] [two] [cont]     or import count(path)
# An inequality row  x >= sum(..)  whose column x has no other need of its own bounds becomes a bound: x is replaced by the row's right part plus the row's slack w >= 0.
# One row less, the same number of columns, and the same feasible set and LP bound. A row is taken if the nonzeros grow by at most MAXFILL. "two" takes rows of two entries only, "cont" replaces continuous columns only.
import gzip,json,math,sys
from fractions import Fraction as Q
INF=float('inf')
def F(v): return Q(v) if 'e' not in v.lower() else Q(float(v)).limit_denominator(10**12)
def read(p):
    s=None; mark=False; sense={}; rowo=[]; cols={}; ints=set(); rhs={}; rng={}; lo={}; up={}; obj=None; T=[]
    with (gzip.open(p,'rt',errors='replace') if p.endswith('.gz') else open(p,errors='replace')) as f:
        for l in f:
            if not l.strip() or l[0]=='*': continue
            t=l.split()
            if l[0] not in ' \t':
                s=t[0]
                if s=='OBJSENSE' and len(t)>1: T.append(t[1])
                continue
            if s=='OBJSENSE': T.append(t[0])
            elif s=='ROWS':
                if t[0]=='N':
                    if obj is None: obj=t[1]
                    else: sense[t[1]]='N'
                else: sense[t[1]]=t[0]; rowo.append(t[1])
            elif s=='COLUMNS':
                if len(t)>=3 and t[1]=="'MARKER'": mark=t[2]=="'INTORG'"; continue
                c=cols.setdefault(t[0],{})
                if mark: ints.add(t[0])
                for r,v in zip(t[1::2],t[2::2]):
                    if F(v)!=0: c[r]=F(v)
            elif s=='RHS':
                a=t if len(t)%2==0 else t[1:]
                for r,v in zip(a[0::2],a[1::2]): rhs[r]=F(v)
            elif s=='RANGES':
                a=t if len(t)%2==0 else t[1:]
                for r,v in zip(a[0::2],a[1::2]): rng[r]=F(v)
            elif s=='BOUNDS':
                k=t[0]
                if k in('FR','MI','PL','BV'): c=t[-1]; v=None
                else: c,v=t[-2],F(t[-1])
                if k=='UP' or k=='UI': up[c]=v; (lo.setdefault(c,-INF) if v<0 and c not in lo else None)
                elif k in('LO','LI'): lo[c]=v
                elif k=='FX': lo[c]=up[c]=v
                elif k=='FR': lo[c]=-INF; up[c]=INF
                elif k=='MI': lo[c]=-INF
                elif k=='PL': up[c]=INF
                elif k=='BV': lo[c]=Q(0); up[c]=Q(1)
                if k in('BV','LI','UI'): ints.add(c)
    if any('MAX' in x.upper() for x in T): raise ValueError('maximisation')
    for c in cols:
        lo.setdefault(c,Q(0))
        if c not in up: up[c]=Q(1) if c in ints and False else INF
    return dict(sense=sense,rowo=[r for r in rowo],cols=cols,ints=ints,rhs=rhs,rng=rng,lo=lo,up=up,obj=obj)
def reduce(m,maxfill=0,two=False,limit=None,maxlen=6,maxcol=12,cont=False):
    sense,cols,ints,rhs,rng,lo,up,obj=(m[k] for k in('sense','cols','ints','rhs','rng','lo','up','obj'))
    R={r:{} for r in m['rowo']}
    for c,e in cols.items():
        for r,v in e.items():
            if r in R: R[r][c]=v
    def side(r,x):  # the bound that row r alone gives x: (lower, upper)
        a=R[r]; ax=a[x]; mn=Q(0); mx=Q(0)
        for c,v in a.items():
            if c==x: continue
            l,u=(lo[c],up[c]) if v>0 else (up[c],lo[c])
            mn=mn+v*l if mn!=-INF and abs(l)!=INF else -INF
            mx=mx+v*u if mx!=INF and abs(u)!=INF else INF
        b=rhs.get(r,Q(0)); s=sense[r]; L,U=(b,INF) if s=='G' else (-INF,b) if s=='L' else (b,b)
        if r in rng:
            q=rng[r]
            if s=='G': U=b+abs(q)
            elif s=='L': L=b-abs(q)
            else: L,U=(b,b+q) if q>0 else (b+q,b)
        low=(L-mx) if L!=-INF and mx!=INF else -INF; high=(U-mn) if U!=INF and mn!=-INF else INF
        if ax>0: return (low/ax if low!=-INF else -INF, high/ax if high!=INF else INF)
        return (high/ax if high!=INF else -INF, low/ax if low!=-INF else INF)
    done=[]; todo=sorted((r for r in R if sense[r] in 'GL' and r not in rng and 2<=len(R[r])<=(2 if two else maxlen)),key=lambda r:len(R[r])); again=True; n0=sum(map(len,R.values()))
    while again:
        again=False
        for r in todo:
            if r not in R or not 2<=len(R[r])<=(2 if two else maxlen) or (limit and len(done)>=limit): continue
            a=R[r]; best=None
            for x in a:
                if cont and x in ints: continue
                ax=a[x]; e=cols[x]; other=[q for q in e if q!=r and q in R]
                if len(other)>maxcol or not other: continue
                if x in ints and not all((v/ax).denominator==1 and c in ints for c,v in a.items() if c!=x) : continue
                if x in ints and (rhs.get(r,Q(0))/ax).denominator!=1: continue
                l,u=side(r,x); isl=(sense[r]=='G')==(ax>0)  # row gives a lower bound on x
                if isl:
                    if l<lo[x]: continue
                    if up[x]!=INF and not any(side(q,x)[1]<=up[x] for q in other): continue
                else:
                    if u>up[x]: continue
                    if lo[x]!=-INF and not any(side(q,x)[0]>=lo[x] for q in other): continue
                fill=-len(a)
                for q in other:
                    f=e[q]/ax
                    for c,v in a.items():
                        if c==x: continue
                        w=R[q].get(c); n=(w or 0)-f*v
                        fill+=(w is None and n!=0)-(w is not None and n==0)
                if fill<=maxfill and (best is None or (fill,len(other))<best[0]): best=((fill,len(other)),x)
            if not best: continue
            x=best[1]; ax=a[x]; e=dict(cols[x]); b=rhs.get(r,Q(0)); w=f'w_{x}'; s=1 if (sense[r]=='G')==(ax>0) else -1  # x = (b - sum)/ax + s*w
            for q in list(e):
                if q==r: continue
                f=e[q]/ax; row=R.get(q)
                for c,v in a.items():
                    if c==x: continue
                    n=cols[c].get(q,Q(0))-f*v
                    if n==0: cols[c].pop(q,None); row is not None and row.pop(c,None)
                    else:
                        cols[c][q]=n
                        if row is not None: row[c]=n
                if b: rhs[q]=rhs.get(q,Q(0))-f*b
                if row is not None: row.pop(x); row[w]=e[q]*s
            for c in a: cols[c].pop(r,None)
            cols[w]={q:v*s for q,v in e.items() if q!=r}; lo[w]=Q(0); up[w]=INF
            if x in ints: ints.add(w); ints.discard(x)
            # keep the place of x
            del R[r]; del cols[x]; done.append((r,x)); again=True
    m['rows']=R; return done,n0,sum(map(len,R.values()))
def num(q):
    q=Q(q)
    if q.denominator==1: return str(q.numerator)
    return repr(float(q))
def write(m,p):
    R=m['rows']; cols=m['cols']; obj=m['obj']
    with open(p,'w') as f:
        f.write('NAME T\nROWS\n N '+obj+'\n'+''.join(f" {m['sense'][r]} {r}\n" for r in m['rowo'] if r in R)+'COLUMNS\n')
        for part,mark in(([c for c in cols if c in m['ints']],1),([c for c in cols if c not in m['ints']],0)):
            if mark and part: f.write("    M1 'MARKER' 'INTORG'\n")
            for c in part:
                z=[(r,v) for r,v in cols[c].items() if r==obj or r in R]
                f.write(''.join(f'    {c} {r} {num(v)}\n' for r,v in z) or f'    {c} {obj} 0\n')
            if mark and part: f.write("    M2 'MARKER' 'INTEND'\n")
        f.write('RHS\n'+''.join(f'    R {r} {num(v)}\n' for r,v in m['rhs'].items() if v and (r in R or r==obj)))
        if any(r in R for r in m['rng']): f.write('RANGES\n'+''.join(f'    G {r} {num(v)}\n' for r,v in m['rng'].items() if r in R))
        f.write('BOUNDS\n')
        for c in cols:
            l,u=m['lo'][c],m['up'][c]
            if l==-INF and u==INF: f.write(f' FR B {c}\n'); continue
            if l==-INF: f.write(f' MI B {c}\n')
            elif l!=0: f.write(f' LO B {c} {num(l)}\n')
            if u!=INF: f.write(f' UP B {c} {num(u)}\n')
            elif c in m['ints']: f.write(f' PL B {c}\n')
        f.write('ENDATA\n')
if __name__=='__main__':
    m=read(sys.argv[1]); n=(len(m['rowo']),len(m['cols'])); d,a,b=reduce(m,int(sys.argv[3]) if len(sys.argv)>3 else 0,'two' in sys.argv,cont='cont' in sys.argv); write(m,sys.argv[2]); print(json.dumps(dict(file=sys.argv[1].split('/')[-1].split('.mps')[0],rows=n[0],cols=n[1],taken=len(d),nz=a,nz_after=b)))
