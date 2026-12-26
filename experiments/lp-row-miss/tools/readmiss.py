# readmiss.py SET...: exact row and column misses of every "Optimal" point, and what HiGHS reported as its largest miss
import sys, collections
from fractions import Fraction as F
from check import load
for s in sys.argv[1:]:
    M=load(f'/tmp/{s}.txt')
    for p in ('choose','off'):
        for t in ('FB0','U','FB1'):
            try: L=open(f'/tmp/miss/{s}.{p}.{t}').read().split('\n')
            except FileNotFoundError: continue
            C=collections.Counter(); W=[]; no=0
            for l in L:
                w=l.split()
                if len(w)<5 or w[1]!='7': continue
                m,n,c,lo,up,rl,ru,A=M[w[0]]; no+=1
                if any('n' in z for z in w[4:4+n]): C['not a number']+=1; continue
                x=[F(float.fromhex(z)) for z in w[4:4+n]]; best=(0,0,0)
                for i in range(m):
                    T=[a*b for a,b in zip(A[i],x)]; v=sum(T); q=max(0,(rl[i]-v) if abs(rl[i])!=float('inf') else 0,(v-ru[i]) if abs(ru[i])!=float('inf') else 0)
                    if q>best[0]: best=(q,max(map(abs,T)),i)
                q=float(best[0]); size=float(best[1]); rep=float(w[2])
                for h in (2e-6,1e-3,1): C[f'miss>{h:g}']+=q>h
                C['miss>1e-3, reported<=1e-6']+=q>1e-3 and rep<=1e-6
                C['miss>1e-6 of terms']+=q>1e-6*max(1,size)
                C['miss>1e-13 of terms and >2e-6']+=q>2e-6 and q>1e-13*size
                W.append((q,w[0],f'terms {size:.2g} reported {rep:.2g}'))
            W.sort(reverse=True); print(s,p,t,'optimal',no,{k:v for k,v in C.items() if v},'worst',[(f'{a:.3g}',b,c) for a,b,c in W[:2]],flush=True)
