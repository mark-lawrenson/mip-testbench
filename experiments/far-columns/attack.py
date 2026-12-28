"""attack.py KIND N SHIMS(comma): small texts whose exact optimum follows from fractions, on the decimals and on the doubles.
min -b over f0 free, f1 in [-B,B], b in 0..3 integer; R1: a0 f0 + a1 f1 + beta b (<= or =) p; R2: c0 f0 + c1 f1 <= q; c is -k*a up to last digits
KINDS small: the lost term is below 1e-6, beta is small. rough: the remainder is above its error bound, term large, slack small"""
import sys,random,subprocess,os,collections
from fractions import Fraction as F
kind,N,W=sys.argv[1],int(sys.argv[2]),sys.argv[3].split(','); eq='eq' in kind; T=sys.argv[4] if len(sys.argv)>4 else 'x'
OUT=f'/tmp/far-columns/{kind}'; os.makedirs(OUT,exist_ok=True)
def best(v,B,cv):
    a0,a1,c0,c1,be,p,q=map(cv,v)
    # a0>0, c0<0: R1/a0 + R2/-c0; with R1 an equation the same, as f0 is free
    r=a1/a0+c1/-c0; P=p/a0+q/-c0; m=(P+abs(r)*B)*a0/be
    return ((min(3,m.numerator//m.denominator) if 'inf' not in kind else 3 if 3<=m<4 else None) if m>=0 else None), r, m
C={w:collections.Counter() for w in W}; made=0; s=int(os.environ.get('FIRST','0')); ex=collections.defaultdict(list)
while made<N:
    s+=1; R=random.Random(s*7919+83); a0=round(R.uniform(.3,3),10); a1=round(R.uniform(1,9)*R.choice((1,-1)),12); k=round(R.uniform(.3,3),6)
    c0=-float(repr(round(a0*k,16))); c1=float(repr(-a1*k)); c1=c1+R.randint(-90,90)*2.2e-16*abs(c1) if True else c1
    r=F(a1)/F(a0)+F(c1)/-F(c0)
    if r==0: continue
    size=abs(a1/a0); rel=abs(float(r))/size
    err=5e-14 # about the error bound relative to size, five roundings of 1e-14
    if kind.startswith('small'):
        if 'mid' in kind:
            c1=c1+R.choice((1,-1))*R.uniform(.6,3)*1e-14*abs(c1); r=F(a1)/F(a0)+F(c1)/-F(c0); rel=abs(float(r))/size
        elif rel>.5e-14 : continue
        B=float(int(R.uniform(.3,.8)*1e-6/abs(float(r)))); be=R.choice((1e-3,1e-4,1e-5))
    elif kind.startswith('rough'):
        c1=c1+R.choice((1,-1))*R.uniform(1.5,30)*1e-13*abs(c1); r=F(a1)/F(a0)+F(c1)/-F(c0); B=float(int(10**R.uniform(10,14))); be=1.0
    t=abs(r)*int(B); p=round(R.uniform(-3,3),6); sl=F(R.choice(('0.02','0.1','0.3')))*(t if kind.startswith('small') else F(1,1000000)*(1 if B<1e11 else 100))*(1)
    want=3*F(be)/F(a0)-t+sl; q=float((want-F(p)/F(a0))*-F(c0)); v=(a0,a1,c0,c1,be,p,q)
    d,_,m1=best(v,int(B),F); e,_,m2=best(v,int(B),lambda x:F(repr(x)))
    if d!=3 or e!=3: continue
    made+=1; f=f'{OUT}/{s}.mps'; g=lambda x:format(F(repr(x)).numerator/F(repr(x)).denominator,'.17g') if 0 else repr(x)
    open(f,'w').write(f"NAME r{s}\nROWS\n N obj\n {'E' if eq else 'L'} R1\n L R2\nCOLUMNS\n f0 R1 {g(a0)}\n f0 R2 {g(c0)}\n M1 'MARKER' 'INTORG'\n f1 R1 {g(a1)}\n f1 R2 {g(c1)}\n b obj -1\n b R1 {g(be)}\n M2 'MARKER' 'INTEND'\nRHS\n RHS R1 {g(p)}\n RHS R2 {g(q)}\nBOUNDS\n FR BND f0\n LO BND f1 {-int(B)}\n UP BND f1 {int(B)}\n {' LO BND b 3'+chr(10)+' UP BND b 6' if 'inf' in kind else ' UP BND b 3'}\nENDATA\n")
    for w in W:
        o=subprocess.run([f'{os.path.join(os.environ.get('SHIMS', '/tmp/fz/w'), w)}/highs-shim'],input=f'solve 1 {f} time_limit={os.environ.get("LIM","2")} threads=1 seed=0 {os.environ.get("OPT","")}\n',capture_output=True,text=True,timeout=300).stdout
        z=dict(x.split('=',1) for x in o.split()[2:] if '=' in x); st=z.get('status','DEAD'); db=z.get('dual_bound','')
        try: wb=float(db)>-3+1e-4
        except ValueError: wb=False
        k2='WRONG '+st if st in('infeasible','unbounded','infeasible_or_unbounded') or wb else st; C[w][k2]+=1
        if 'WRONG' in k2: ex[w].append((s,st,z.get('objective'),db,'B=%g rel=%.1e term=%.1e beta=%g'%(B,rel,float(t),be)))
for w in W: print(kind,w,dict(C[w])); [print('   ',x) for x in ex[w][:4]]
