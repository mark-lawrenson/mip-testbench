import glob,json,os,subprocess,sys; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); import slack
H='/home/user/pre29/highs'; W='/tmp/p90'; out=open(W+'/prep.jsonl','a'); have={json.loads(l)['m'] for l in open(W+'/prep.jsonl')}
for d in ('pre','base','new'): os.makedirs(W+'/'+d,exist_ok=True)
fs=sorted(glob.glob(W+'/raw/*.mps'),key=lambda p:(p.rsplit('-',1)[1],p))
for p in fs:
    m=os.path.basename(p)[:-4]
    if m in have: continue
    q=W+'/pre/'+m+'.mps'; r={'m':m}; open(W+'/o','w').write('threads = 1\nwrite_presolved_model_file = %s\n'%q)
    try:
        subprocess.run(['timeout','60',H,'--presolve','on','--options_file',W+'/o','--time_limit','20',p],capture_output=True,timeout=70) if not os.path.exists(q) else 0
        if not os.path.exists(q): r['why']='no presolved text'
        else:
            M=slack.read(q); r.update(rows=len(M['rowo']),cols=len(M['cols'])); M['rows']={k:1 for k in M['rowo']}; slack.write(M,W+'/base/'+m+'.mps')
            M=slack.read(q); d,a,b=slack.reduce(M,0,True,cont=True); r.update(taken=len(d),nz=a,nz2=b)
            if len(d)>=3: slack.write(M,W+'/new/'+m+'.mps')
            else: os.remove(W+'/base/'+m+'.mps')
            os.remove(q)
    except Exception as e: r['why']=repr(e)[:120]
    out.write(json.dumps(r)+'\n'); out.flush()
