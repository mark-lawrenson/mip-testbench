"""PRE-29's prototype as it stood on 22 December 2026 (thread T-01a29cd7-a726, message 283), copied word for word.
Knapsack weight lifting by subset sums. For sum a_j x_j <= b*y (or b), binaries:
a_i' = b - max{ subset sum of the others <= b-a_i }. Sequential, so each lift uses the already lifted row."""
def lift(a,b):
    a=list(a); n=len(a); tot=0; mask=(1<<(b+1))-1
    order=sorted(range(n),key=lambda i:-a[i])
    for i in order:
        if a[i]>b: continue
        s=1
        for k in range(n):
            if k!=i: s|=(s<<a[k])&mask
        r=s&((1<<(b-a[i]+1))-1); m=r.bit_length()-1
        tot+=b-m-a[i]; a[i]=b-m
    return a,tot
