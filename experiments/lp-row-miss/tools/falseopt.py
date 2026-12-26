# falseopt.py SET PRE: "Optimal" LPs whose objective is worse than an exactly feasible point by more than the kernel's tolerance, on base and 1.16.1; also false "Infeasible"
import sys, collections, multiprocessing as mp
from check import *
s,p=sys.argv[1:3]; M=load(f'/tmp/{s}.txt')
def rd(t): return {l.split()[0]:l.split() for l in open(f'/tmp/miss/{s}.{p}.{t}') if l.split()}
A,B=rd('FB0'),rd('U')
def suspect(k,w):
    if w[1]=='8': return True
    if w[1]!='7' or any('n' in z for z in w[4:]): return False
    n=M[k][1]; v=[F(float.fromhex(z)) for z in w[4:]]; o=sum(a*b for a,b in zip(M[k][2],v)); mi,d,g=cert(M[k],v[:n],v[n:])
    return abs(g)>max(F(1,10**6),F(1,10**6)*abs(o)) or d>F(1,10**6)
def verdict(k,w,e):
    if w[1]=='8': return 'FALSE INF' if e is not None else 'Inf'
    if w[1]!='7': return {'15':'Unknown','4':'Solve error','10':'Unbounded','9':'UnbInf'}.get(w[1],w[1])
    o=sum(a*F(float.fromhex(z)) for a,z in zip(M[k][2],w[4:4+M[k][1]]) if a)
    return 'ok' if e is None else 'FALSE OPT' if o>e+max(F(1,10**6),F(1,10**5)*max(abs(o),abs(e))) else 'ok'
def job(k):
    if not (suspect(k,A[k]) or suspect(k,B[k])): return None
    e=exact(M[k]); a,b=verdict(k,A[k],e),verdict(k,B[k],e)
    return (k,a,b,None if e is None else float(e),A[k][3],B[k][3] if len(B[k])>3 else '') if 'FALSE' in a+b else None
if __name__=='__main__':
    with mp.Pool(2) as P: R=[r for r in P.imap_unordered(job,list(A),200) if r]
    print(s,p,'models',len(A)); print(*(f'  {v} base {a} | 1.16.1 {b}' for (a,b),v in collections.Counter((r[1],r[2]) for r in R).most_common()),sep='\n')
    for r in sorted(R): 
        if r[1]=='FALSE OPT' or r[1]=='FALSE INF' and r[2]!='FALSE INF': print('   ',*r)
