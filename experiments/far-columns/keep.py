"""keep.py N SHIMS M: multi.py's two rows with M far columns, and four more rows and columns e that keep the row left by Fourier-Motzkin in the LP: b's row also has e_1 - e_2, and the e are tied by two more rows"""
import sys,random,subprocess,collections,os
from fractions import Fraction as F
N,W,M=int(sys.argv[1]),sys.argv[2].split(','),int(sys.argv[3]); OUT=f'/tmp/far-columns/keep{M}'; os.makedirs(OUT,exist_ok=True); C={w:collections.Counter() for w in W}; ex=collections.defaultdict(list); made=0; s=0; D=lambda x:F(repr(x))
while made<N:
    s+=1; R=random.Random(s*7919+M+5); a0=round(R.uniform(.5,3),10); k=round(R.uniform(.5,2),6); c0=-round(a0*k,16); a=[];c=[];B=[]
    for j in range(M):
        x=round(R.uniform(1,9)*R.choice((1,-1)),12); y=-x*k; y+=R.choice((1,-1))*R.uniform(.6,2.5)*1e-14*abs(y); r=F(x)/F(a0)+F(y)/-F(c0); a.append(x);c.append(y);B.append(int(R.uniform(.35,.6)*1e-6/abs(float(r))))
    be=R.choice((1e-2,1e-3)); p=round(R.uniform(-3,3),6); T=lambda cv:sum(abs(cv(x)/cv(a0)+cv(y)/-cv(c0))*b for x,y,b in zip(a,c,B))
    # e1+e2+e3 >= 2, e1-e3>=-1.., all e in 0..3; the row has + e1 + 2 e2 + 3 e3 with exact least value 2 (e1=2)
    want=(3*F(be)+2)/F(a0)-T(F)*F(97,100); q=float((want-F(p)/F(a0))*-F(c0))
    if not all(((cv(p)/cv(a0)+cv(q)/-cv(c0)+T(cv))*cv(a0)-2)/cv(be)>=3 for cv in (F,D)): continue
    made+=1; f=f'{OUT}/{s}.mps'; cols=''.join(f" f{j+1} R1 {a[j]!r}\n f{j+1} R2 {c[j]!r}\n" for j in range(M)); bnd=''.join(f" LO BND f{j+1} {-B[j]}\n UP BND f{j+1} {B[j]}\n" for j in range(M))
    open(f,'w').write(f"NAME k{s}\nROWS\n N obj\n L R1\n L R2\n G S1\n G S2\n G S3\nCOLUMNS\n f0 R1 {a0!r}\n f0 R2 {c0!r}\n{cols} M1 'MARKER' 'INTORG'\n b obj -1\n b R1 {be!r}\n e1 R1 1\n e1 S1 1\n e1 S2 1\n e2 R1 1\n e2 S1 1\n e2 S3 1\n e3 R1 1\n e3 S2 1\n e3 S3 1\n M2 'MARKER' 'INTEND'\nRHS\n RHS R1 {p!r}\n RHS R2 {q!r}\n RHS S1 1\n RHS S2 1\n RHS S3 1\nBOUNDS\n FR BND f0\n{bnd} UP BND b 3\n UP BND e1 3\n UP BND e2 3\n UP BND e3 3\nENDATA\n")
    for w in W:
        o=subprocess.run([f'{os.path.join(os.environ.get('SHIMS', '/tmp/fz/w'), w)}/highs-shim'],input=f"solve 1 {f} time_limit=2 threads=1 seed=0 {os.environ.get('OPT','')}\n",capture_output=True,text=True,timeout=30).stdout
        z=dict(x.split('=',1) for x in o.split()[2:] if '=' in x); st=z.get('status','DEAD')
        try: wb=float(z.get('dual_bound',''))>-3+1e-4
        except ValueError: wb=False
        k2='WRONG '+st if st.startswith('inf') or st.startswith('unb') or wb else st; C[w][k2]+=1
        if 'WRONG' in k2: ex[w].append((s,st,z.get('objective'),z.get('dual_bound'),'beta=%g sum=%.1e'%(be,float(T(F)))))
for w in W: print('keep',M,w,dict(C[w])); [print('   ',x) for x in ex[w][:3]]
