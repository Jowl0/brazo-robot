"""Encuentra el cubo con la cámara de arriba. Devuelve su posición en mm desde el eje del brazo.
Marcas ArUco 4x4: 0-5 caras del cubo, 10-17 perímetro (una por sector), 20 meta.
Uso: python detectar.py foto.jpg"""
import cv2, numpy as np, sys
DIC=cv2.aruco.getPredefinedDictionary(cv2.aruco.DICT_4X4_50)
_p=cv2.aruco.DetectorParameters(); _p.cornerRefinementMethod=cv2.aruco.CORNER_REFINE_SUBPIX
DET=cv2.aruco.ArucoDetector(DIC,_p)
PISO=8.; ALTO=38.; RM=167.; RMETA=125.          # alturas del piso y de la cara superior del cubo
PER={10+i:(RM*np.cos(i*np.pi/4),RM*np.sin(i*np.pi/4),PISO) for i in range(8)}
def camara(w,h,hfov=65.):
    f=w/2/np.tan(np.radians(hfov/2)); return np.array([[f,0,w/2],[0,f,h/2],[0,0,1.]])
def detectar(img,K=None):
    g=img if img.ndim==2 else cv2.cvtColor(img,cv2.COLOR_BGR2GRAY)
    K=camara(g.shape[1],g.shape[0]) if K is None else K
    c,ids,_=DET.detectMarkers(g)
    if ids is None: return None
    m={int(i):x[0] for i,x in zip(ids.ravel(),c)}; vis=[i for i in m if i in PER]
    if len(vis)<4: return None                    # la arena no se ve lo suficiente
    ob=np.array([PER[i] for i in vis])-[0,0,PISO]; px=np.array([m[i].mean(0) for i in vis],float)
    ok,rv,tv=cv2.solvePnP(ob,px,K,None,flags=cv2.SOLVEPNP_ITERATIVE)
    err=np.linalg.norm(cv2.projectPoints(ob,rv,tv,K,None)[0][:,0]-px,axis=1).max()
    if not ok or err>12: return None              # marcas movidas o mal leídas
    R=cv2.Rodrigues(rv)[0]; cam=(-R.T@tv).ravel()+[0,0,PISO]
    def plano(px,z):
        d=R.T@np.linalg.inv(K)@np.array([*px,1.]); return (cam+d*(z-cam[2])/d[2])[:2]
    r={"perimetro":len(vis),"cubo":None,"meta":None}
    caras=[i for i in m if i<6]
    if caras:
        q=m[max(caras,key=lambda i:cv2.contourArea(m[i]))]; e=np.array([plano(p,ALTO) for p in q])
        v=e[1]-e[0]; r["cubo"]=e.mean(0); r["giro"]=(np.degrees(np.arctan2(v[1],v[0]))+45)%90-45
    if 20 in m: r["meta"]=plano(m[20].mean(0),PISO)
    return r
if __name__=="__main__":
    r=detectar(cv2.imread(sys.argv[1])); print(r)
    if r and r["cubo"] is not None:
        x,y=r["cubo"]; print(f"girar la base a {np.degrees(np.arctan2(y,x)):.0f}°, cubo a {np.hypot(x,y):.0f} mm")
