# shared.py SET PRE LIMIT: models where the base's Optimal misses a row by more than LIMIT, by what 1.16.1 does there, and the other way round
import sys, collections
from fractions import Fraction as F
from check import load
s,p,h=sys.argv[1],sys.argv[2],float(sys.argv[3]); M=load(f'/tmp/{s}.txt'); inf=float('inf'); N={'7':'Opt','8':'Inf','9':'UnbInf','10':'Unb','4':'Err','15':'Unk','13':'Time'}
def rd(t):
    R={}
    for l in open(f'/tmp/miss/{s}.{p}.{t}'):
        w=l.split()
        if len(w)<2: continue
        if w[1]!='7': R[w[0]]=(N.get(w[1],w[1]),0,0,'',''); continue
        m,n,c,lo,up,rl,ru,A=M[w[0]]
        if any('n' in z for z in w[4:4+n]): R[w[0]]=('Opt',inf,0,w[2],w[3]); continue
        x=[F(float.fromhex(z)) for z in w[4:4+n]]; q,z=0,0
        for i in range(m):
            T=[a*b for a,b in zip(A[i],x)]; v=sum(T); e=max(0,rl[i]-v if abs(rl[i])!=inf else 0,v-ru[i] if abs(ru[i])!=inf else 0)
            if e>q: q,z=e,max(map(abs,T))
        R[w[0]]=('Opt',float(q),float(z),w[2],w[3])
    return R
A,B=rd('FB0'),rd('U')
for a,b,x,y in ((A,B,'base','1.16.1'),(B,A,'1.16.1','base')):
    C=collections.Counter(); W=[]
    for k,v in a.items():
        if v[0]=='Opt' and v[1]>h:
            u=b.get(k,('none',0,0,'','')); e='misses too' if u[0]=='Opt' and u[1]>h else 'Optimal, misses less' if u[0]=='Opt' else u[0]; C[e]+=1
            if e!='misses too': W.append((v[1],v[2],k,v[4],e,u[1],u[4]))
    W.sort(reverse=True); print(f'{s} {p}: {x} misses by > {h:g}: {sum(C.values())}; {y} there: {dict(C)}')
    for w in W[:6]: print('    miss %.3g terms %.2g %s obj %s | %s miss %.2g obj %s'%w)
