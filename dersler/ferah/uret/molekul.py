import sys,numpy as np; from isin import *; from atomlar import bul,KIR,MAVI,GRI; from multiprocessing import Pool
O=sys.argv[1]
R=dict(H=((245,246,250),.38),O=((226,44,40),.60),N=((52,90,230),.62),C=((72,76,86),.66),Cl=((52,186,80),.80),F=((150,214,70),.55),S=((240,200,40),.80),Na=((160,100,220),.80),Mg=((90,170,110),.8))
def mol(ad,at,bag,w=520,h=400,olcek=120,egim=10,donus=0):
    K=[(x,y,z,R[e][1]*.82,R[e][0]) for e,x,y,z in at]; C=[]
    for i,j,n in bag:
        a=np.array(at[i][1:],float);b=np.array(at[j][1:],float)
        for k in range(n):
            o=(k-(n-1)/2)*.24; v=np.array([0,o,0]); C.append((a+v,b+v,.085,(170,176,190)))
    ciz(f'{O}/{ad}.png',K,C,w,h,olcek,egim,donus,saydam=True)
def polar(r,a): a=np.radians(a); return r*np.cos(a),r*np.sin(a)
def su(): a=52.2; mol('m_h2o',[('O',0,.35,0),('H',1.0*np.sin(np.radians(a)),.35-1.0*np.cos(np.radians(a)),0),('H',-1.0*np.sin(np.radians(a)),.35-1.0*np.cos(np.radians(a)),0)],[(0,1,1),(0,2,1)])
def co2(): mol('m_co2',[('C',0,0,0),('O',1.25,0,0),('O',-1.25,0,0)],[(0,1,2),(0,2,2)])
def nh3(): mol('m_nh3',[('N',0,.3,0)]+[('H',.95*np.cos(t),-.15,.95*np.sin(t)) for t in np.radians([90,210,330])],[(0,i,1) for i in(1,2,3)],donus=20)
def ch4(): mol('m_ch4',[('C',0,0,0),('H',0,1.08,0)]+[('H',1.02*np.cos(t),-.36,1.02*np.sin(t)) for t in np.radians([80,200,320])],[(0,i,1) for i in(1,2,3,4)])
def iki(ad,a,b,n,d=1.2): mol(ad,[(a,-d/2,0,0),(b,d/2,0,0)],[(0,1,n)],h=300,olcek=130)
def hcl(): iki('m_hcl','H','Cl',1,1.25)
def hf(): iki('m_hf','H','F',1,1.05)
def o2(): iki('m_o2','O','O',2)
def n2(): iki('m_n2','N','N',3)
def cl2(): iki('m_cl2','Cl','Cl',1,1.7)
def h2(): iki('m_h2','H','H',1,.9)
def b2(): 
    pass
def orgu():
    K=[];C=[];n=3
    for x in range(n):
        for y in range(n):
            for z in range(n):
                q=(x+y+z)%2; K.append((x-1,y-1,z-1,.27 if q else .44,R['Na'][0] if q else R['Cl'][0]))
                for d in((1,0,0),(0,1,0),(0,0,1)):
                    if x+d[0]<n and y+d[1]<n and z+d[2]<n: C.append(((x-1,y-1,z-1),(x-1+d[0],y-1+d[1],z-1+d[2]),.035,(190,194,205)))
    ciz(O+'/nacl.png',K,C,760,720,165,22,-28,saydam=True)
def metal():
    rng=np.random.default_rng(4); K=[(x*1.15-2.3,y*1.15-1.15,0,.42,(214,150,92)) for x in range(5) for y in range(3)]
    g=[]
    while len(g)<26:
        v=np.array([rng.uniform(-2.9,2.9),rng.uniform(-1.75,1.75)])
        if min(np.hypot(v[0]-k[0],v[1]-k[1]) for k in K)>.55 and all(np.hypot(*(v-u))>.3 for u in g): g.append(v)
    ciz(O+'/metal.png',K+[(a,b,.3,.10,MAVI) for a,b in g],(),900,560,140,0,0,saydam=True)
def boy():
    # gerçek kovalent yarıçaplar (pm, Cordero 2008)
    P=[[('Li',128),('Be',96),('B',84),('C',76),('N',71),('O',66),('F',57)],[('Na',166),('Mg',141),('Al',121),('Si',111),('P',107),('S',105),('Cl',102)]]
    ren=[(236,120,90),(240,160,90),(236,196,96),(170,200,110),(110,196,170),(90,160,226),(120,120,226)]
    for i,s in enumerate(P):
        for j,(e,r) in enumerate(s): ciz(f'{O}/r_{e}.png',[(0,0,0,r/100,ren[j])],(),360,360,100,0,0,saydam=True)
    ciz(O+'/r_K.png',[(0,0,0,2.03,ren[0])],(),420,420,100,0,0,saydam=True)
def izotop():
    ciz(O+'/c12.png',bul(6,6,6,.5,3) if 0 else bul(0,6,6,.5,3),(),420,400,120,saydam=True); ciz(O+'/c14.png',bul(0,6,8,.5,3),(),420,400,120,saydam=True)
def kutu(ad,f):
    rng=np.random.default_rng(8); g=[]; K=[];C=[]
    while len(g)<(9 if f!='karisim' else 14):
        v=np.array([rng.uniform(-2,2),rng.uniform(-1.55,1.55),rng.uniform(-.4,.4)])
        if all(np.hypot(*(v-u)[:2])>(1.15 if f!='karisim' else .85) for u in g): g.append(v)
        elif rng.random()<.0008: g=[]
    for i,v in enumerate(g):
        if f=='karisim': K.append((*v,.32,[(60,120,235),(240,140,50)][i%2])); continue
        t=rng.uniform(0,np.pi); u=np.array([np.cos(t),np.sin(t),0])*.29; a,b=v-u,v+u
        K+= [(*a,.32,(60,120,235)),(*b,.32,(60,120,235) if f=='element' else (240,140,50))]
    ciz(f'{O}/{ad}.png',K,C,560,460,100,0,0,saydam=True)
def elm(): kutu('k_element','element')
def bil(): kutu('k_bilesik','bilesik')
def kar(): kutu('k_karisim','karisim')
def hal():
    rng=np.random.default_rng(1); c=(70,150,220); r=.24
    ciz(O+'/h_kati.png',[(x*.5-1.25,y*.5-1.5,0,r,c) for x in range(6) for y in range(4)],(),400,400,110,0,0,saydam=True)
    g=[]
    for _ in range(40000):
        v=np.array([rng.uniform(-1.4,1.4),rng.uniform(-1.6,.1)])
        if all(np.hypot(*(v-u))>.5 for u in g): g.append(v)
    ciz(O+'/h_sivi.png',[(*v,0,r,c) for v in g],(),400,400,110,0,0,saydam=True); g=[]
    for _ in range(4000):
        v=np.array([rng.uniform(-1.5,1.5),rng.uniform(-1.6,1.55)])
        if all(np.hypot(*(v-u))>1.05 for u in g): g.append(v)
    ciz(O+'/h_gaz.png',[(*v,0,r,c) for v in g],(),400,400,110,0,0,saydam=True)
def cis(f): f()
if __name__=='__main__':
    with Pool(6) as p: p.map(cis,[su,co2,nh3,ch4,hcl,hf,o2,n2,cl2,h2,orgu,metal,boy,izotop,elm,bil,kar,hal])
