"""Comprueba piezas, torque, alcance y choques del brazo (sin hardware)."""
import numpy as np, trimesh, manifold3d as m3, sys
from trimesh.transformations import rotation_matrix as R, translation_matrix as T
Zt,Hs,L1,L2,TCP,PX,PZ=62,84,90,90,64,30,22
cm=1.24e-3  # g/mm3 PLA, pieza maciza (peor caso)
print("PIEZAS")
masa={}
for p in "base eje engrane torreta brazo antebrazo pinza dedo sector sector_meta union union_base union_caja pie tramo mensula charola broche cubo probeta prueba caja tapa".split():
    m=trimesh.load(f"stl/{p}.stl"); masa[p]=m.volume*cm
    print(f" {p:10s} {m.extents.round(1)} z0={m.bounds[0][2]:.2f} cuerpos={m.body_count} cerrado={m.is_watertight} {masa[p]:.0f} g")
G=[trimesh.load(f"ensambles/g{i}.stl") for i in range(9)]
def man(m): return m3.Manifold(m3.Mesh(np.array(m.vertices,np.float32),np.array(m.faces,np.uint32)))
M=[man(g) for g in G]
Y=[0,1,0]; rot=lambda a:R(np.radians(-a),Y)
def fk(q):
    t1=R(np.radians(q[0]),[0,0,1])@T([0,0,Zt]); t2=t1@T([0,0,Hs-Zt])@rot(q[1])
    t3=t2@T([L1,0,0])@rot(q[2]); t4=t3@T([L2,0,0])@rot(q[3]); t5=t4@T([PX,PZ,0])@R(np.radians(q[4]),[0,0,1])
    return [np.eye(4),t1,t2,t3,t4,t5,t4,np.eye(4),np.eye(4)]
def choques(q,cubo=True):
    t=fk(q); W=[m.transform(x[:3,:4]) for m,x in zip(M,t)]; r=[]
    ids=[0,1,2,3,4,5,6,7,8] if cubo else [0,1,2,3,4,5,7,8]
    for i,a in enumerate(ids):
        for b in ids[i+1:]:
            if a in (0,7) and b>6: continue
            v=(W[a]^W[b]).volume()
            if v>1: r.append((a,b,round(v)))
    return r
def ik(r,z,pitch=-90):
    x=r-TCP*np.cos(np.radians(pitch)); y=z-TCP*np.sin(np.radians(pitch))-Hs
    c=(x*x+y*y-L1**2-L2**2)/(2*L1*L2)
    if abs(c)>1: return None
    e=-np.arccos(c); s=np.arctan2(y,x)-np.arctan2(L2*np.sin(e),L1+L2*np.cos(e))
    s,e=np.degrees([s,e]); return s,e,pitch-s-e
if __name__=="__main__":
    print("\nCHOQUES, pinza hacia abajo (cubo en el piso de la arena: z=23)"); Q=[]
    for z in (23.2,45,70):
        for r in range(95,180,5):
            a=ik(r,z)
            if a is None: print(f" r={r} z={z}: fuera de alcance"); continue
            c=choques([0,*a,0]); d=choques([0,*a,55],False)
            if c or d: print(f" r={r} z={z} q={np.round(a)} cerrada={c} abierta={d}")
            else: Q.append([r,z,*a])
    Q=np.array(Q)
    for z in sorted(set(Q[:,1])): print(f" z={z}: libre en r =",Q[Q[:,1]==z][:,0].astype(int).tolist())
    print("rangos hombro/codo/muñeca:",Q[:,2:].min(0).round(),Q[:,2:].max(0).round())
    print("\nTORQUE estático, brazo extendido en horizontal (kg·cm)")
    pts=[(L1/2,masa['brazo']),(L1-5,13.4),(L1+L2/2,masa['antebrazo']),(L1+L2-5,13.4),(L1+L2+38,masa['pinza']),
         (L1+L2+PX,13.4),(L1+L2+55,masa['dedo']+6),(L1+L2+TCP,20),(L1+L2/2,20)]
    for n,x,st in(("hombro",0,9.4),("codo",L1,1.8),("muñeca",L1+L2,1.8)):
        t=sum(m*(d-x) for d,m in pts if d>x)/1e4
        print(f" {n}: {t:.2f} de {st} = {100*t/st:.0f}%")
