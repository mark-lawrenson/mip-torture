# low.py: per set, the misses above 1e-3 by the size of the row's terms, and for MIPs the largest miss as a share of the terms
import collections, math
from fractions import Fraction as F
from check import load
inf=float('inf')
for s in ('lpall','leaf','big','mall'):
    M=load(f'/tmp/{s}.txt')
    for p in ('choose','off'):
        for t in ('FB0','U'):
            H=collections.Counter(); lo=(inf,); ratio=(0,); over=0
            for l in open(f'/tmp/miss/{s}.{p}.{t}'):
                w=l.split()
                if len(w)<5 or w[1]!='7': continue
                m,n,c,a,b,rl,ru,A=M[w[0]]
                if any('n' in z for z in w[4:4+n]): continue
                x=[F(float.fromhex(z)) for z in w[4:4+n]]
                for i in range(m):
                    T=[q*r for q,r in zip(A[i],x)]; v=sum(T); q=max(0,rl[i]-v if abs(rl[i])!=inf else 0,v-ru[i] if abs(ru[i])!=inf else 0)
                    S=float(sum(map(abs,T)))
                    if q>F(2,10**6):
                        ratio=max(ratio,(float(q)/S if S else inf,w[0]))
                        over+=float(q)>2e-6+4.5e-16*S
                    if q>F(1,1000): H[min(20,int(math.log10(S or 1))//3*3)]+=1; lo=min(lo,(S,float(q),w[0]))
            print(s,p,t,'rows missed >1e-3 by terms 1e(k..k+2):',dict(sorted(H.items())),'lowest',lo,'largest share',ratio,'beyond rounding',over,flush=True)
