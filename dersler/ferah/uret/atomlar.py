import sys,numpy as np; from isin import *; from PIL import ImageDraw,ImageFilter
O=sys.argv[1]; MAVI=(38,110,235); KIR=(222,52,52); GRI=(176,182,196)
def bul(p,n,m,r,tohum=1): c=kume(n+m,r,tohum); q=np.random.default_rng(tohum).permutation(n+m); return [(*c[i],r,KIR if j<n else GRI) for j,i in enumerate(q)]
def dalton(): ciz(O+'/dalton.png',[(0,0,0,2.6,(126,140,170))],w=640,h=640,olcek=100,saydam=True)
def thomson():
    rng=np.random.default_rng(5); g=[]
    I=ciz(None,[(0,0,0,2.6,(244,140,120))],w=640,h=640,olcek=100,saydam=True)
    while len(g)<12:
        v=rng.normal(0,1,3); v/=np.linalg.norm(v); v*=rng.uniform(.9,2.0)
        if v[2]>-.2 and all(np.linalg.norm(v-u)>1.0 and np.linalg.norm((v-u)[:2])>.8 for u in g): g.append(v)
    E=ciz(None,[(*v,.27,MAVI) for v in g],w=640,h=640,olcek=100,egim=0,saydam=True)
    a=np.array(E).astype(float); I=I.convert('RGBA'); 
    s=Image.fromarray(np.dstack([np.zeros((640,640,3),np.uint8)+np.array([120,30,20],np.uint8),(a[...,3]*.35).astype(np.uint8)])).filter(ImageFilter.GaussianBlur(9)); t=Image.new('RGBA',I.size); t.paste(s,(8,12)); mk=np.array(I)[...,3]; tt=np.array(t); tt[...,3]=(tt[...,3]*(mk/255)).astype(np.uint8)
    I=Image.alpha_composite(I,Image.fromarray(tt)); I=Image.alpha_composite(I,E); I.save(O+'/thomson.png')
def yorunge(I,cx,cy,a,b,rot,c=(120,132,160,255),w=3,on=None):
    t=np.linspace(0,2*np.pi,400); q=np.radians(rot); x=a*np.cos(t);y=b*np.sin(t); X=cx+x*np.cos(q)-y*np.sin(q); Y=cy+x*np.sin(q)+y*np.cos(q); return X,Y,t
def halkali(ad,elips,nuk,el,cap=3.0,w=720,h=640):
    s=3; B=Image.new('RGBA',(w*s,h*s)); d=ImageDraw.Draw(B)
    for a,b,r in elips:
        X,Y,t=yorunge(None,w*s/2,h*s/2,a*s,b*s,r); d.line(list(zip(X,Y)),fill=(118,130,160,255),width=int(cap*s),joint='curve')
    B=B.resize((w,h),Image.LANCZOS); K=ciz(None,nuk,w=w,h=h,olcek=100,saydam=True,egim=0); B=Image.alpha_composite(B,K)
    E=[]
    for (a,b,r),aci in el:
        q=np.radians(r);t=np.radians(aci); x=a*np.cos(t);y=b*np.sin(t); E.append(((x*np.cos(q)-y*np.sin(q))/100,-(x*np.sin(q)+y*np.cos(q))/100,1,.17,MAVI))
    B=Image.alpha_composite(B,ciz(None,E,w=w,h=h,olcek=100,saydam=True,egim=0)); B.save(ad)
def rutherford(): e=[(300,105,30),(300,105,90),(300,105,150)]; halkali(O+"/rutherford.png",e,bul(0,8,0,.17),[(e[0],20),(e[0],200),(e[1],55),(e[1],235),(e[2],-25),(e[2],155)])
def bohr(): e=[(120,120,0),(205,205,0),(290,290,0)]; halkali(O+'/bohr.png',e,bul(0,14,0,.13),[(e[0],90),(e[0],270)]+[(e[1],22.5+45*i) for i in range(8)]+[(e[2],0)],w=640)
def katman(ad,k): 
    e=[(95+62*i,)*2+(0,) for i in range(len(k))]; R=e[-1][0]+22; el=[(e[i],-90+360/n*j) for i,n in enumerate(k) for j in range(n)]; Z=sum(k); halkali(f'{O}/k_{ad}.png',e,bul(0,min(Z,12),min(Z,12),.12) if Z>1 else [(0,0,0,.16,KIR)],el,w=2*R,h=2*R)
def nai():
    e=[(95,95,0),(157,157,0)]; el=[(e[0],-90),(e[0],90)]+[(e[1],-90+45*j) for j in range(8)]; halkali(O+"/k_Nai.png",e,bul(0,12,12,.12),el,w=2*219,h=2*219)
def bulut():
    # Hidrojen benzeri |psi|^2 örneklemesi: 1s+2s+2p karışımı değil, gerçek 1s dağılımı (r^2 e^-2r)
    rng=np.random.default_rng(2); w=640; n=60000; r=rng.gamma(3,.5,n)*72; u=rng.normal(0,1,(n,3)); u/=np.linalg.norm(u,axis=1)[:,None]; p=u*r[:,None]; H,_,_=np.histogram2d(p[:,1],p[:,0],bins=w*2,range=[[-320,320]]*2)
    A=np.array(Image.fromarray((np.clip(H,0,3)/3*255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(1.1)).resize((w,w),Image.LANCZOS)).astype(float); G=np.array(Image.fromarray((np.clip(H,0,3)*80).astype(np.uint8)).filter(ImageFilter.GaussianBlur(16)).resize((w,w))).astype(float)
    a=np.clip(A*2.6+G*1.1,0,255); B=Image.fromarray(np.dstack([np.full((w,w),44),np.full((w,w),98),np.full((w,w),228),a]).astype(np.uint8)); B=Image.alpha_composite(B,ciz(None,[(0,0,0,.075,KIR)],w=w,h=w,olcek=100,saydam=True)); B.save(O+'/bulut.png')
def cekirdek(): ciz(O+'/cekirdek.png',bul(0,11,12,.62,4),w=640,h=560,olcek=110,saydam=True)
if __name__=='__main__':
    dalton();thomson();rutherford();bohr();bulut();cekirdek()
    for a,k in dict(H=[1],He=[2],Li=[2,1],Na=[2,8,1],Mg=[2,8,2],F=[2,7],Ne=[2,8],Cl=[2,8,7],S=[2,8,6],Ca=[2,8,8,2]).items(): katman(a,k)
