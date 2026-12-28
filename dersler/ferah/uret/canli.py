import sys,numpy as np; from isin import *; from multiprocessing import Pool
O=sys.argv[1]
def dna():
    K=[];C=[];n=22; ren=[((226,70,70),(60,120,230)),((70,170,90),(240,180,50))]; rng=np.random.default_rng(3); sek=rng.integers(0,2,n); ters=rng.integers(0,2,n); s1=[];s2=[]
    for i in range(n):
        t=i*np.pi*2/10.5; x=(i-n/2)*.36; a=np.array([x,np.cos(t),np.sin(t)]); b=np.array([x,np.cos(t+2.5),np.sin(t+2.5)]); m=(a+b)/2; r=ren[sek[i]]; r=r if ters[i] else r[::-1]
        C+=[(a,m,.085,r[0]),(m,b,.085,r[1])]; s1.append(a);s2.append(b)
    for s,c in((s1,(120,90,200)),(s2,(235,140,60))):
        for i in range(n-1):
            for k in range(5): p=s[i]+(s[i+1]-s[i])*k/5; q=p.copy(); q[1:]*=1/max(np.hypot(p[1],p[2]),1e-6); K.append((*q,.2,c))
    ciz(O+'/dna.png',K,C,1000,360,112,8,0,saydam=True)
def boncuk(ad,ren):
    K=[];C=[];P=[(i*.95-2.85,.32*np.sin(i*1.1),0) for i in range(7)]
    for i,p in enumerate(P): K.append((*p,.42,ren[i%len(ren)])); 
    for i in range(6): C.append((P[i],P[i+1],.1,(150,156,170)))
    ciz(f'{O}/{ad}.png',K,C,760,220,110,0,0,saydam=True)
def pol(): boncuk('p_seker',[(240,170,60)]); boncuk('p_protein',[(226,80,80),(70,130,230),(80,180,100),(240,190,60),(150,100,210),(60,180,190)])
def yag():
    K=[(0,y,0,.4,(200,120,70)) for y in(1.05,0,-1.05)]; C=[((0,1.05,0),(0,-1.05,0),.16,(200,120,70))]
    for y in(1.05,0,-1.05):
        P=[(.55+i*.42,y+(.16 if i%2 else -.16),0) for i in range(10)]; C.append(((0,y,0),P[0],.1,(170,176,190)))
        for i,p in enumerate(P):
            K.append((*p,.2,(246,205,80)));
            if i: C.append((P[i-1],p,.13,(246,205,80)))
    K=[(k[0]-2.1,*k[1:]) for k in K]; C=[((a[0]-2.1,a[1],0),(b[0]-2.1,b[1],0),r,c) for a,b,r,c in C]
    ciz(O+'/p_yag.png',K,C,640,380,120,0,0,saydam=True)
def zar():
    K=[];C=[]; rng=np.random.default_rng(1)
    for z in range(4):
        for x in range(17):
            X=(x-8)*.5; Z=(z-1.5)*.52
            if any(abs(X-p)<.75 for p in(-1.6,2.1)): continue
            for s in(1,-1):
                K.append((X,s*1.15,Z,.25,(236,110,84)))
                for d in(-.09,.09): C.append(((X+d,s*1.0,Z),(X+d+rng.normal(0,.03),s*.1,Z),.05,(246,206,110)))
    for p,c in((-1.6,(90,150,230)),(2.1,(90,180,130))):
        for dx in(-.3,.3): C.append(((p+dx,1.35,.2),(p+dx,-1.35,.2),.32,c)); K+= [(p+dx,1.35,.2,.32,c),(p+dx,-1.35,.2,.32,c)]
    p=(-1.9,1.6,.2)
    for i in range(5): K.append((p[0]+.12*np.sin(i*1.7),1.8+i*.24,.3,.15,(80,190,150)))
    ciz(O+'/zar.png',K,C,1000,620,108,16,0,saydam=True)
def kromozom():
    def kr(ox,c,C,K,b=1):
        for s in(1,-1):
            P=[np.array([ox+s*(.16+.42*(abs(t)**1.4)),t*1.45*b,0]) for t in np.linspace(-1,1,26)]
            for i,p in enumerate(P):
                K.append((*p,.24,c)); 
                if i: C.append((P[i-1],p,.24,c))
        K.append((ox,0,.12,.2,(250,214,80)))
    K=[];C=[]; kr(0,(110,80,205),C,K); ciz(O+'/kromozom.png',K,C,320,440,115,0,0,saydam=True)
    K=[];C=[]; kr(-.85,(214,60,60),C,K); kr(.85,(50,110,225),C,K); ciz(O+'/homolog.png',K,C,460,440,115,0,0,saydam=True)
def cis(f): f()
if __name__=='__main__':
    with Pool(5) as p: p.map(cis,[dna,pol,yag,zar,kromozom])
