import sys, collections
from fractions import Fraction as F
from check import load, exact
inf=float('inf')
def miss(M,w):
    m,n,c,lo,up,rl,ru,A=M; x=[F(float.fromhex(z)) if 'n' not in z else F(10**40) for z in w[4:4+n]]; q=0
    for i in range(m):
        v=sum(a*b for a,b in zip(A[i],x)); q=max(q,rl[i]-v if abs(rl[i])!=inf else 0,v-ru[i] if abs(ru[i])!=inf else 0)
    return float(q)
for s in sys.argv[1:]:
    M=load(f'/tmp/{s}.txt'); R={(t,p):{l.split()[0]:l.split() for l in open(f'/tmp/miss/{s}.{p}.{t}') if l.split()} for t in ('FB0','U') for p in ('choose','off')}
    C=collections.Counter(); K=[]
    for k,w in R['FB0','choose'].items():
        if w[1]!='7' or miss(M[k],w)<=1e-3: continue
        u=R['U','choose'].get(k,['','?'])
        if u[1]=='7' and miss(M[k],u)>1e-3: C['shared at default']+=1; continue
        o=R['U','off'].get(k,['','?']); sh=o[1]=='7' and miss(M[k],o)>1e-3
        note='1.16.1 default Optimal and close' if u[1]=='7' else '1.16.1 default status '+u[1]
        if u[1]=='8': note+=', FALSE (exact point exists)' if exact(M[k]) is not None else ', no exact vertex'
        C[note+(' | misses with presolve off' if sh else ' | no miss with presolve off')]+=1
        if not sh: K.append(k)
    print(s,*(f'  {v} {k}' for k,v in C.most_common()),'  neither: '+' '.join(K[:25]),sep='\n',flush=True)
