"""rng.py FIRST COUNT BUILD...: like small3.py, but r2 is a ranged row: LO <= y - u0 - u1 <= k + e with LO large and negative, and y wants to be large, so the upper side gives its value.
The miss reaches zy through r3 (kind room) or y's own large cost (kind cost). Truth from exactopt"""
import sys,os,random,subprocess,collections,re
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from decimal import Decimal as D
import exactopt
from exactlp import read
f=lambda d:format(D(d).normalize(),'f') if d else '0'
def draw(s):
    r=random.Random('hidc-%d'%s); e=D(r.choice([-9,-5,-3,3,5,9]))/D(10)**13; k=r.randint(1,9); a,b=r.randint(1,9),r.randint(1,9); V=k+a+b; LO=r.choice([1,3,10,30,100,300,1000,3000,10000]); v=r.randint(1,9); eq=r.random()<.5; kind='cost'; k=-(a+b); V=0
    o=['NAME a','ROWS',' N obj',' E r2' if eq else ' L r2']+([' E r3'] if kind=='room' else [' G r4'])+['COLUMNS'," M 'MARKER' 'INTORG'",' u0 r2 -1']+([' u0 obj 1',' u0 r4 1'] if kind=='cost' else [])+[' u1 r2 -1',f' u1 obj {r.choice([1,2])}']+([' u1 r4 1'] if kind=='cost' else [])
    o+=[f' v r2 {LO}'," M 'MARKER' 'INTEND'",' y r2 1']
    if kind=='cost': C=10**r.choice([7,8,9,10]); o+=[f' y obj -{C}']; tail=[' LO BND y -5',' UP BND y 9']
    else:
        q=r.choice([1,2,5,6])*10**r.randint(3,5); g=D('%.2e'%abs(D(q)*e/(D(r.choice([3,10,30,100]))/D(100)))); sg=1 if e>0 else -1
        o+=[f' y obj -{r.choice([1,5,1000])}',f' y r3 {q}',f' zy obj {r.choice([-1,1])}',f' zy r3 {f(-sg*g)}']; tail=[f' LO BND y {V-1}',f' UP BND y {V+1}',' UP BND zy 98']
    o+=['RHS',f' RHS r2 {f(D(k)+e+LO*v)}']+([f' RHS r3 {q*V}'] if kind=='room' else [f' RHS r4 {r.randint(0,a+b)}'])+['BOUNDS',f' FX BND v {v}',f' UP BND u0 {a}',f' UP BND u1 {b}']+tail+['ENDATA','']
    c=[l.split()[0] for l in o[o.index('COLUMNS')+1:o.index('RHS')] if 'MARKER' not in l]; assert len([1 for i,x in enumerate(c) if i==0 or c[i-1]!=x])==len(set(c)),'split column'
    return '\n'.join(o),(kind,LO)
if __name__=='__main__':
    a,n=map(int,sys.argv[1:3]); B=sys.argv[3:]; W='/dev/shm/hidc-%d'%os.getpid(); os.makedirs(W); os.makedirs('hidc',exist_ok=True); open(W+'/o','w').write('mip_rel_gap = 0\nmip_abs_gap = 0\nthreads = 1\ntime_limit = 5\n'); T=collections.Counter()
    for s in range(a,a+n):
        t,N=draw(s); open(W+'/m.mps','w').write(t); z=exactopt.mip(read(t.split('\n')))
        if z is None: T['no exact optimum']+=1; continue
        R=[];V=[]
        for b in B:
            o=subprocess.run([os.path.expanduser('~/build/r19-bin/'+b),'--options_file',W+'/o',W+'/m.mps'],capture_output=True,text=True,timeout=20,cwd=W).stdout
            G=lambda k:(re.findall(r'\n  '+k+r' +(\S+)',o) or ['?'])[-1]; st,db=G('Status'),G('Dual bound'); tol=2e-6+1e-9*abs(z); V.append(db)
            R.append('WRONG' if st=='Infeasible' or (st=='Optimal' and float(db)>z+tol) else 'no answer' if st!='Optimal' else 'gain' if float(db)<z-tol else 'right')
        T[(N[0],)+tuple(R)]+=1
        if 'WRONG' in R or len(set(R))>1: open(f'hidc/{s}.mps','w').write(t); print(s,N,'exact',z,R,V,flush=True)
    for k,n in T.most_common(): print(n,k)
