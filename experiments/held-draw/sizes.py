"""sizes.py BATTERIES TAG_COLLECTION.html PLATO_DIR [MIPLIB2010.html] > known-sizes.tsv: rows, columns, nonzeros of every model in MIPLIB's table of the 2017 collection, in the MIPLIB 2010 table
and in Mittelmann's LP tables, without a name. On stderr: how many names of banned.txt and long-wide.txt have a size there."""
import re,html,sys,os
b=sys.argv[1]; first=lambda f:{l.split()[0].lower() for l in open(os.path.join(b,f)) if l.strip() and l[0]!='#'}
sealed={'banned.txt':first('banned.txt'),'long-wide.txt':first('long-wide.txt')}; stems=first('holdout-stems.txt'); D={}
clean=lambda c:re.sub(r'\s+',' ',html.unescape(re.sub('<[^>]*>',' ',c))).strip(); num=lambda x:int(re.sub(r'\D','',x) or 0)
def table(path,name,r,c,n):
    t=open(path,encoding='utf-8',errors='replace').read(); k=0
    rows=[[clean(x) for x in re.findall(r'<t[dh].*?</t[dh]>',q,re.S)] for q in re.findall(r'<tr.*?</tr>',t,re.S)]
    for q in rows:
        if len(q)>max(r,c,n) and num(q[r]) and num(q[c]): D.setdefault(q[name].lower(),set()).add((num(q[r]),num(q[c]),num(q[n]))); k+=1
    print(os.path.basename(path),k,'rows',rows[0] if rows else '',file=sys.stderr)
table(sys.argv[2], 0, 6, 2, 7)
table(sys.argv[4], 1, 4, 5, 6)
for f in sorted(os.listdir(sys.argv[3])):
    k=0
    for l in re.sub('<[^>]*>','',open(os.path.join(sys.argv[3],f),errors='replace').read()).splitlines():
        m=re.match(r'^\s*(?:\d\s+)?([A-Za-z0-9][\w.+-]*)\s+(\d{2,})\s+(\d{2,})\s+(\d{2,})(?:\s|$)',l)
        if m: D.setdefault(m[1].lower(),set()).add(tuple(map(int,m.groups()[1:]))); k+=1
    print(f,k,'sizes',file=sys.stderr)
for f,N in sealed.items(): print(f,len(N),'names,',len(N&set(D)),'with a size',file=sys.stderr)
import collections; left=[]; sec=''
for l in open(os.path.join(b,'banned.txt')):
    if l[0]=='#': sec=l[1:60].strip()
    elif l.strip() and l.split()[0].lower() not in D: left.append(sec)
print('banned without a size, by section:',dict(collections.Counter(left)),file=sys.stderr)
print('holdout stems with a size:',sum(any(k.startswith(s) for k in D) for s in stems),'of',len(stems),file=sys.stderr)
for s in sorted(set().union(*D.values())): print(*s,sep='\t')
