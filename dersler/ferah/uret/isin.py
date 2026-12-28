# Küre ışın izleyici: atom modelleri ve moleküller için. Küreler, çubuklar (kapsül), zemin gölgesi.
import numpy as np
from PIL import Image
N=np.array
def nrm(v): return v/np.maximum(np.linalg.norm(v,axis=-1,keepdims=True),1e-9)
ISIK=nrm(N([-.55,.85,.75])); 
def kure(o,d,c,r):
    oc=o-c; b=(oc*d).sum(-1); q=(oc*oc).sum(-1)-r*r; D=b*b-q; s=np.sqrt(np.maximum(D,0)); t=-b-s
    return np.where((D>0)&(t>1e-3),t,np.inf)
def cubuk(o,d,a,b,r):
    ba=b-a; oa=o-a; L=ba@ba; bd=d@ba; bo=oa@ba; rd=(oa*d).sum(-1); oo=(oa*oa).sum(-1)
    A=L-bd*bd; B=L*rd-bo*bd; C=L*oo-bo*bo-r*r*L; h=B*B-A*C; t=(-B-np.sqrt(np.maximum(h,0)))/np.where(abs(A)<1e-9,1e-9,A); y=bo+t*bd
    return np.where((h>0)&(y>0)&(y<L)&(t>1e-3),t,np.inf)
def ciz(ad,K,C=(),w=900,h=640,olcek=100,egim=12,donus=0,zemin=None,ss=2,arka=(255,255,255),saydam=False):
    """K=[(x,y,z,r,renk)], C=[(a,b,r,renk)], olcek: birim başına piksel. zemin: y düzeyi (gölge)"""
    W,H=w*ss,h*ss; e,q=np.radians(egim),np.radians(donus)
    Rx=N([[1,0,0],[0,np.cos(e),-np.sin(e)],[0,np.sin(e),np.cos(e)]]); Ry=N([[np.cos(q),0,np.sin(q)],[0,1,0],[-np.sin(q),0,np.cos(q)]]); M=Rx@Ry
    K=[(M@N(k[:3],float),k[3],N(k[4])/255) for k in K]; C=[(M@N(a,float),M@N(b,float),r,N(c)/255) for a,b,r,c in C]
    X,Y=np.meshgrid((np.arange(W)+.5-W/2)/(olcek*ss),-(np.arange(H)+.5-H/2)/(olcek*ss)); P=np.stack([X,Y,np.full_like(X,50)],-1).reshape(-1,3); d=np.broadcast_to(N([0,0,-1.]),P.shape)
    T=np.full(len(P),np.inf); idx=np.full(len(P),-1)
    def kutu(c,r): return np.where((abs(P[:,0]-c[0])<=r)&(abs(P[:,1]-c[1])<=r))[0]
    for i,(c,r,_) in enumerate(K):
        s=kutu(c,r); t=kure(P[s],d[s],c,r); m=t<T[s]; T[s[m]]=t[m]; idx[s[m]]=i
    for j,(a,b,r,_) in enumerate(C):
        s=np.where((P[:,0]>min(a[0],b[0])-r)&(P[:,0]<max(a[0],b[0])+r)&(P[:,1]>min(a[1],b[1])-r)&(P[:,1]<max(a[1],b[1])+r))[0]
        t=cubuk(P[s],d[0],a,b,r); m=t<T[s]; T[s[m]]=t[m]; idx[s[m]]=len(K)+j
    col=np.ones((len(P),3))*N(arka)/255; al=np.zeros(len(P))
    s=np.where(idx>=0)[0]; p=P[s]+T[s,None]*d[s]; n=np.zeros_like(p); c0=np.zeros_like(p)
    for i,(c,r,f) in enumerate(K):
        m=idx[s]==i; n[m]=(p[m]-c)/r; c0[m]=f
    for j,(a,b,r,f) in enumerate(C):
        m=idx[s]==len(K)+j; ba=b-a; y=((p[m]-a)@ba)/(ba@ba); n[m]=(p[m]-a-y[:,None]*ba)/r; c0[m]=f
    n=nrm(n)
    # yumuşak gölge + ortam kapanması
    rng=np.random.default_rng(3); g=np.zeros(len(p)); ns=5
    for _ in range(ns):
        L=nrm(ISIK+rng.normal(0,.09,3)); kap=np.zeros(len(p),bool)
        for c,r,_ in K: kap|=np.isfinite(kure(p+n*4e-3,L[None],c,r))
        g+=~kap
    g/=ns; ao=np.ones(len(p))
    for i,(c,r,_) in enumerate(K):
        v=c-p; D=np.linalg.norm(v,axis=-1); m=D>r*1.0005; ao-=np.where(m,np.clip((n*v).sum(-1)/np.maximum(D,1e-6),0,1)*np.minimum((r/np.maximum(D,r))**2,1)*.55,0)
    ao=np.clip(ao,.25,1); dif=np.clip(n@ISIK,0,1); V=N([0,0,1.]); h_=nrm(ISIK+V); sp=np.clip(n@h_,0,1)**70; sp2=np.clip(n@h_,0,1)**9; fr=(1-np.clip(n[:,2],0,1))**3
    amb=.40+.18*n[:,1]
    r_=c0*((amb*ao)[:,None]+(.78*dif*(.15+.85*g))[:,None])+(.62*sp*g+.08*sp2*g)[:,None]+(.16*fr*ao)[:,None]
    col[s]=np.clip(r_,0,1); al[s]=1
    im=(np.clip(col,0,1)**(1/1.05)*255).astype(np.uint8).reshape(H,W,3); a=(al*255).astype(np.uint8).reshape(H,W)
    if saydam: I=Image.fromarray(np.dstack([im,a])).resize((w,h),Image.LANCZOS)
    else: I=Image.fromarray(im).resize((w,h),Image.LANCZOS)
    if ad: I.save(ad)
    return I
def kume(n,r,tohum=1):
    """n küreyi sıkı küme yap"""
    rng=np.random.default_rng(tohum); p=rng.normal(0,r*1.5,(n,3))
    for _ in range(600):
        p*=.985; D=p[:,None]-p[None]; L=np.linalg.norm(D,axis=-1)+np.eye(n)*9; f=np.clip(2*r*.93-L,0,None); p+=(D/L[...,None]*f[...,None]).sum(1)*.32
    return p
