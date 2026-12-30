# shuf.py LIMIT NUM "model presolve;..." BIN...: a model in NUM drawn orders of its rows and columns; how many end, and the nodes
import sys,re,random,subprocess,tempfile,os
from concurrent.futures import ThreadPoolExecutor
lim,num,L,*bins=sys.argv[1:]
def shuf(t,s):
    if s==0: return t
    r=random.Random(s); sec=None; S={}; order=[]
    for l in t.split('\n'):
        if l[:1].strip(): sec=l.split()[0]; order.append((sec,l)); S[sec]=[]; continue
        if l.strip(): S[sec].append(l)
    rows=[l for l in S['ROWS'] if l.split()[0]!='N']; r.shuffle(rows); S['ROWS']=[l for l in S['ROWS'] if l.split()[0]=='N']+rows
    cols={}; integer=set(); on=False
    for l in S['COLUMNS']:
        w=l.split()
        if "'MARKER'" in l: on="'INTORG'" in l; continue
        cols.setdefault(w[0],[]).append(l)
        if on: integer.add(w[0])
    names=list(cols); r.shuffle(names); out=[]
    for i,c in enumerate(names):
        if c in integer: out.append(f" MA{i} 'MARKER' 'INTORG'")
        out+=cols[c]
        if c in integer: out.append(f" MB{i} 'MARKER' 'INTEND'")
    S['COLUMNS']=out
    return '\n'.join('\n'.join([h]+S[k]) for k,h in order)+'\n'
def go(a):
    m,p,s,b=a; t=shuf(open(m).read(),s)
    with tempfile.TemporaryDirectory(dir='/dev/shm') as d:
        open(d+'/m.mps','w').write(t); open(d+'/o','w').write(f'threads = 1\npresolve = {p}\ntime_limit = {lim}\nlog_file = /dev/null\n')
        o=subprocess.run([b,'--options_file',d+'/o',d+'/m.mps'],capture_output=True,text=True,errors='replace').stdout
    g=lambda q:(re.findall(q,o,re.M) or ['-'])[-1]
    return a,g(r'^  Status +(.*?) *$'),g(r'^  Primal bound +(\S+)'),g(r'^  Nodes +(\S+)')
J=[(x.split()[0],x.split()[1],s,b) for x in L.split(';') for b in bins for s in range(int(num))]; R={}
with ThreadPoolExecutor(4) as ex:
    for a,st,pb,n in ex.map(go,J): R.setdefault((a[0],a[1],a[3]),[]).append((st,pb,n))
for (m,p,b),v in R.items(): print(os.path.basename(m),p,b.split('highs-')[-1],'ended',sum(x[0] in('Optimal','Unbounded','Infeasible') for x in v),'of',len(v),'|',' '.join(x[2] if x[0]=='Optimal' else x[0][:4]+x[2] for x in v),'| values',sorted({x[1][:9] for x in v}))
