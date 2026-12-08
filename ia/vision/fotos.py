# Fotos simuladas como las del teléfono: brazo en cualquier postura, luz, colores y lente variados. Sirve para entrenar y para probar en vivo.
import mujoco,numpy as np,json,os
A=os.path.dirname(os.path.abspath(__file__)); F=json.load(open(A+'/objetos.json')); N=160; L=.384; M=80          # foto NxN de un cuadro de L metros; máscara MxM
class Foto:
    def __init__(s,n,semilla=0):
        s.f=F[n]; s.m=mujoco.MjModel.from_xml_path(f'{A}/objetos/{n}.xml'); s.d=mujoco.MjData(s.m); s.r=np.random.default_rng(semilla); m=s.m
        s.ob=m.geom('cubo').id; s.m.vis.headlight.active=1; s.cam=mujoco.MjvCamera(); s.cam.type=0; s.R=None
        s.brazo=[g for g in range(m.ngeom) if m.geom_bodyid[g]>0 and g!=s.ob]; s.piso=[g for g in range(m.ngeom) if m.geom_bodyid[g]==0]; s.varia()
    def varia(s):                                                    # otra luz, otros colores; del lente solo lo que sobra tras calibrarlo una vez (aún no existe esa calibración sin códigos)
        r=s.r; m=s.m; g=r.uniform(.6,1); m.geom_rgba[s.piso]=[*(g*r.uniform(.93,1,3)),1]; b=r.uniform(.08,.9); m.geom_rgba[s.brazo]=[b,b,b,1]
        for i in s.brazo[::3]: m.geom_rgba[i]=[*(r.uniform(.05,.5)*np.ones(3)),1]
        while True:
            c=r.uniform(0,1,3)
            if np.abs(c-g).max()>.22: break                          # que se distinga del piso
        m.geom_rgba[s.ob]=[*c,1]; h=m.vis.headlight; a=r.uniform(.15,.5); h.ambient[:]=a; h.diffuse[:]=r.uniform(.3,.8); h.specular[:]=r.uniform(0,.4)
        s.alt=.607+r.uniform(-.003,.003); s.mov=r.uniform(-.001,.001,2); s.gir=r.uniform(-.4,.4); s.gan=r.uniform(.75,1.2); s.tono=r.uniform(.92,1.08,3); s.ru=r.uniform(2,9)
    def toma(s,q):
        if s.R is None: s.R=mujoco.Renderer(s.m,N,N)
        s.d.qpos[:]=q; mujoco.mj_kinematics(s.m,s.d); mujoco.mj_comPos(s.m,s.d); c=s.cam; c.lookat[:]=[*s.mov,.008]; c.distance=s.alt-.008; c.elevation=-90; c.azimuth=90+s.gir
        s.m.vis.global_.fovy=2*np.degrees(np.arctan(L/2/(.607-.008))); s.R.update_scene(s.d,c); im=s.R.render().astype(np.float32)
        im=im*s.gan*s.tono+s.r.normal(0,s.ru,im.shape); return np.clip(im,0,255).astype(np.uint8)
    def planta(s,q):                                                 # silueta en el piso, vista desde arriba sin perspectiva
        import cv2
        w,x,y,z=q[8:12]; g=np.arctan2(2*(w*z+x*y),1-2*(y*y+z*z)); p=np.array(s.f['planta']); p=p@np.array([[np.cos(g),np.sin(g)],[-np.sin(g),np.cos(g)]])+q[5:7]
        u=np.c_[(p[:,0]/L+.5)*M*8,(.5-p[:,1]/L)*M*8]; m=np.zeros((M*8,M*8),np.uint8); cv2.fillPoly(m,[u.round().astype(np.int32)],255); return cv2.resize(m,(M,M),interpolation=cv2.INTER_AREA)
