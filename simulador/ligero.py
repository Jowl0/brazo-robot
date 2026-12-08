"""Piezas con pocos triángulos para dibujar muchos brazos -> web/public/ligero"""
import trimesh,numpy as np,os
from manifold3d import Manifold,Mesh
A=os.path.dirname(os.path.abspath(__file__))+'/../web/public/'
S=lambda f:(lambda m:Manifold(Mesh(vert_properties=np.array(m.vertices,np.float32),tri_verts=np.array(m.faces,np.uint32))))(trimesh.load(A+f+'.stl'))
def sale(n,m,tol):
    m=m.simplify(tol) if tol else m; g=m.to_mesh(); t=trimesh.Trimesh(np.array(g.vert_properties)[:,:3],np.array(g.tri_verts)); t.export(f'{A}ligero/{n}.stl'); print(n,len(t.faces)); return len(t.faces)
N=sale('p0',S('m/p0').hull(),.4)+sale('t1',S('m/p1')+S('m/s1'),.5)
for k in (2,3,4): N+=sale(f't{k}',S(f'm/p{k}')+S(f'm/s{k}'),.35)
N+=sale('t5',S('m/p5'),.35)
a=[S('stl/sector').translate((0,0,6)).rotate((0,0,45*i)) for i in range(8)]; h=a[0]
for x in a[1:]: h=h+x
N+=sale('arena',h,.6); print('total',N)
