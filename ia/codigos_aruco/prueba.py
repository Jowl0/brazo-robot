"""Prueba la detección con imágenes simuladas de un celular 1080p a 60 cm (sin hardware)."""
import cv2, numpy as np, os
from detectar import *
A=os.path.dirname(os.path.abspath(__file__)); R=np.random.default_rng(3); T={i:cv2.imread(f"{A}/../../web/public/marcas/{i}.png",0) for i in [*range(6),*range(10,18),20]}
def foto(cubo,giro,cara,brazo,h=600,incl=6,hfov=65):
    K=camara(1920,1080,hfov); a,b,g=np.radians([180+R.uniform(-incl,incl),R.uniform(-incl,incl),R.uniform(0,360)])
    rot=cv2.Rodrigues(np.array([a,0,0]))[0]@cv2.Rodrigues(np.array([0,b,0]))[0]@cv2.Rodrigues(np.array([0,0,g]))[0]
    mira=np.array([R.uniform(-8,8),R.uniform(-8,8),0]); eje=rot.T@np.array([0,0,1.]); cam=mira-eje*h/abs(eje[2])
    P=lambda p:(lambda q:q[:,:2]/q[:,2:])((K@rot@(np.atleast_2d(p)-cam).T).T)
    S=3; im=np.full((1080,1920),120,np.uint8)
    t=np.linspace(0,2*np.pi,120); an=lambda r,z:np.c_[r*np.cos(t),r*np.sin(t),0*t+z]
    poly=lambda p,c:cv2.fillPoly(im,[np.round(P(p)*16).astype(np.int32)],int(c),cv2.LINE_AA,4)
    poly(an(187,44),90); poly(an(185,8),185)
    def marca(i,c,z,an_,lado=28):
        u=np.array([[-1,1],[1,1],[1,-1],[-1,-1]])*lado/2; o=np.array([[np.cos(an_),-np.sin(an_)],[np.sin(an_),np.cos(an_)]]); q=P(np.c_[u@o.T+c,[z]*4]).astype(np.float32)
        H=cv2.getPerspectiveTransform(np.float32([[0,0],[140,0],[140,140],[0,140]]),q*1)
        w=cv2.warpPerspective(T[i],H,(1920,1080),flags=cv2.INTER_AREA); k=cv2.warpPerspective(np.full((140,140),255,np.uint8),H,(1920,1080)); im[k>127]=w[k>127]
    for i,(x,y,_) in PER.items(): marca(i,(x,y),PISO,i*np.pi/4)
    marca(20,(RMETA*np.cos(-np.pi/4),RMETA*np.sin(-np.pi/4)),PISO,0)
    poly(an(62,66),150)
    o=np.array([[np.cos(giro),-np.sin(giro)],[np.sin(giro),np.cos(giro)]]); q=np.array([[-15,-15],[15,-15],[15,15],[-15,15]])@o.T+cubo
    for k in range(4): poly(np.c_[q[[k,(k+1)%4,(k+1)%4,k]],[8,8,38,38]],150)
    poly(np.c_[q,[38]*4],225); marca(cara,cubo,38.1,giro)
    b=np.array([[0,-25],[150,-25],[150,25],[0,25]]); o=np.array([[np.cos(brazo),-np.sin(brazo)],[np.sin(brazo),np.cos(brazo)]]); poly(np.c_[b@o.T,[90]*4],70)
    im=cv2.GaussianBlur(im,(0,0),R.uniform(.6,1.3)).astype(float)*R.uniform(.5,1.05)+R.normal(0,5,im.shape)
    return cv2.imdecode(cv2.imencode(".jpg",np.clip(im,0,255).astype(np.uint8),[1,75])[1],0)
E_=[];G=[];n=300;meta=0
for k in range(n):
    r,a=R.uniform(103,169),R.uniform(0,2*np.pi); c=np.array([r*np.cos(a),r*np.sin(a)]); gi=R.uniform(-np.pi/4,np.pi/4)
    im=foto(c,gi,int(R.integers(6)),a+R.uniform(.7,5.5)); d=detectar(im,camara(1920,1080,65*R.uniform(.95,1.05)))
    if k==0: cv2.imwrite(A+"/ejemplo.jpg",im)
    if d and d["cubo"] is not None and np.linalg.norm(d["cubo"]-c)>8 and len(G)<400:
        cc,ii,_=DET.detectMarkers(im); print("MAL",k,c.round(),d["cubo"].round(),"ids",sorted(ii.ravel().tolist())) if sum(e>8 for e in E_)<5 else 0
    if d and d["cubo"] is not None: E_.append(np.linalg.norm(d["cubo"]-c)); G.append(abs((d["giro"]-np.degrees(gi)+45)%90-45)); meta+=d["meta"] is not None
print(f"cubo detectado {len(E_)}/{n}; error mediano {np.median(E_):.1f} mm, 95 % < {np.percentile(E_,95):.1f} mm, máx {max(E_):.1f}; giro 95 % < {np.percentile(G,95):.1f}°; meta visible {meta}")
