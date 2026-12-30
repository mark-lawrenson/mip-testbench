import json,sys,math
# order.py FILE...: MEAS-31. Reads the output of `bench` or `speedup` and prints candidate/baseline time by which build was timed first, for pairs that both solved.
# The names of the solvers can have an ending, such as `baseline-t8`. Any other name is refused, because its pairs would be left out without a word
def g(x): return math.exp(sum(x)/len(x)) if x else float('nan')
for f in sys.argv[1:]:
    print("##",f.split('/')[-1]); T=[]
    cur=[]
    for l in open(f):
        if not l.startswith('{'): continue
        r=json.loads(l)
        if r["event"]=="timing":
            if not r["first"].startswith(("baseline","candidate")): sys.exit(f"{f}: neither baseline nor candidate: {r['first']}")
            cur.append(r)
        elif r["event"]=="bench": T+=[(r["battery"],r["round"],t) for t in cur]; cur=[]
    for b in dict.fromkeys(x[0] for x in T):
        for lo,hi in ((0,.01),(.01,.1),(.1,1),(1,10),(10,30),(30,1e9)):
            P=[t for q,_,t in T if q==b and t["states"]==["solved","solved"] and lo<=max(t["seconds"])<hi]
            d={k:[math.log(t["seconds"][1]/t["seconds"][0]) for t in P if t["first"].startswith(k)] for k in ("baseline","candidate")}
            x,y=d["baseline"],d["candidate"]
            if len(P)<4 or not x or not y: 
                if P: print(b,(lo,hi),len(x),len(y),"few")
                continue
            sec=sum(v<0 for v in x)+sum(v>0 for v in y)
            print(f"{b} {lo}-{hi}s: baseline first n={len(x)} {g(x):.4f}; candidate first n={len(y)} {g(y):.4f}; second/first {math.exp((sum(x)/len(x)-sum(y)/len(y))/2):.4f}; order-balanced ratio {math.exp((sum(x)/len(x)+sum(y)/len(y))/2):.4f}; second faster in {sec} of {len(P)}")
