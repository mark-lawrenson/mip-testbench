"""dec8.py FIRST COUNT BUILD...: as dec6 (no miss at all), but y is pinned by r3: q y + g zy = q Y + g Z with g ub(zy) < q, and zy has a cost. The large term m V leaves r2 first, so its side is an integer multiple of d but for rounding"""
import sys,os,random,subprocess,collections,re
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)))
from decimal import Decimal as D
import exactopt
from exactlp import read
f=lambda d:format(D(d).normalize(),'f') if d else '0'
def draw(s):
    r=random.Random('dec8-%d'%s); d=D(r.choice(['0.1','0.3','0.7','0.2','1.1','0.01'])); V=r.randint(1,3000); m=D(r.randint(1,9999))/D(r.choice([1,10,100])); a,b=r.randint(1,9),r.randint(1,9); k=r.randint(-3,5); Y=max(0,a+b+k); k=Y-a-b
    q=r.choice([20,100,500,1000,3000,10000]); g=D(r.choice(['0.01','0.001','0.0001','0.00002'])); Z=D(r.randint(0,900))/10; cz=r.choice([1,-1,3,-5,10])
    o=['NAME a','ROWS',' N obj',' E r2',' E r3','COLUMNS'," M 'MARKER' 'INTORG'",f' u0 r2 {f(-d)}',f' u1 r2 {f(-d)}',f' u1 obj {r.choice([1,-1])}',f' v r2 {f(m)}'," M 'MARKER' 'INTEND'"]
    o+=[f' y r2 {f(d)}',f' y r3 {q}',f' zy obj {cz}',f' zy r3 {f(g)}','RHS',f' RHS r2 {f(d*k+m*V)}',f' RHS r3 {f(q*Y+g*Z)}','BOUNDS',f' FX BND v {V}',f' UP BND u0 {a+3}',f' UP BND u1 {b+3}',f' UP BND y {Y+2}',' UP BND zy 98','ENDATA','']
    return '\n'.join(o),d*k+m*V
