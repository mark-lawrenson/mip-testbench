"""look.py run|read: solve base and new of every model with rows taken, seeds 0 and 1, LP iterations; read as PLAN.md says"""
import json,math,os,re,statistics as st,subprocess,sys
W='/tmp/p90'; H='/home/user/pre29/highs'; F=os.path.join(os.path.dirname(os.path.abspath(__file__)),'rows.jsonl')
L=[json.loads(l) for l in open(F)] if os.path.exists(F) else []
if sys.argv[1]=='run':
    P=[r for r in map(json.loads,open(W+'/prep.jsonl')) if r.get('taken',0)>=3]; have={(r['m'],r['s'],r['a']) for r in L}; out=open(F,'a')
    for s in (0,1):
        for r in sorted(P,key=lambda r:(r['m'][-1],r['m'])):
            for a in (('base','new'),('new','base'))[s]:
                if (r['m'],s,a) in have: continue
                open(W+'/so','w').write('threads = 1\nmip_rel_gap = 0\nmip_abs_gap = 0\nrandom_seed = %d\ntime_limit = 60\n'%s)
                t=subprocess.run([H,'--options_file',W+'/so','%s/%s/%s.mps'%(W,a,r['m'])],capture_output=True,text=True).stdout
                g=lambda k:(re.findall(r'^  %s +(\S.*?)\s*(?:\(total\))?$'%k,t,re.M) or [None])[-1]
                out.write(json.dumps({'m':r['m'],'s':s,'a':a,'taken':r['taken'],'rows':r['rows'],'status':g('Status'),'primal':g('Primal bound'),'dual':g('Dual bound'),'nodes':g('Nodes'),'it':g('LP iterations'),'sec':g('Timing')})+'\n'); out.flush()
else:
    R={(r['m'],r['s'],r['a']):r for r in L}; fam={}; n=0
    for (m,s,a),b in R.items():
        c=R.get((m,s,'new'))
        if a!='base' or not c or not b['it'] or not c['it']: continue
        x,y=[float(z['it'].split()[0])+100 for z in (b,c)]; ob,oc=b['status']=='Optimal',c['status']=='Optimal'; n+=1
        if ob and oc and abs(float(b['primal'])-float(c['primal']))>1e-5*max(1,abs(float(b['primal']))): print('OTHER OPTIMUM',m,s,b['primal'],c['primal'])
        q=0 if not ob and not oc else math.log((max(x,y) if ob and not oc else y)/(max(x,y) if oc and not ob else x))
        fam.setdefault(m.rsplit('-',1)[0],{}).setdefault(m,[]).append((q,ob,oc,b['taken']))
    v=[]
    for f,M in sorted(fam.items()):
        q=st.mean(st.mean(z[0] for z in k) for k in M.values()); v.append(q); k=[z for k in M.values() for z in k]
        print('%-24s %.3f  models %d  ends %d/%d of %d  rows taken %s'%(f,math.exp(q),len(M),sum(z[1] for z in k),sum(z[2] for z in k),len(k),[k[0][3] for k in M.values()]))
    if len(v)>2: h=2.0*st.stdev(v)/len(v)**.5*(1+1.5/len(v)); print('%d families, %d pairs: %.3f (%.3f to %.3f)'%(len(v),n,math.exp(st.mean(v)),math.exp(st.mean(v)-h),math.exp(st.mean(v)+h)))
