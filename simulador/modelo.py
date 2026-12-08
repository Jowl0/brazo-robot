"""Del CAD a la física: masas reales y piezas partidas en trozos convexos -> brazo.xml (MuJoCo)"""
import trimesh,numpy as np,os
from manifold3d import Manifold,Mesh
A=os.path.dirname(os.path.abspath(__file__)); V=A+'/../web/public/'; PLA=1.24e-6*0.85   # kg/mm³, casi macizas
lee=lambda f:trimesh.load(V+f+'.stl')
def cuerpo(partes):                                   # masa, centro e inercia (m, kg)
    M=0;C=np.zeros(3);L=[]
    for f,masa in partes:
        m=lee(f); m.density=masa/m.volume if masa else PLA; p=m.mass_properties
        L.append((p['mass'],np.array(p['center_mass']),np.array(p['inertia']))); M+=L[-1][0]; C+=L[-1][0]*L[-1][1]
    C/=M; I=sum(i+k*(np.dot(c-C,c-C)*np.eye(3)-np.outer(c-C,c-C)) for k,c,i in L); return M,C*1e-3,I*1e-6
solido=lambda m:Manifold(Mesh(vert_properties=np.array(m.vertices,np.float32),tri_verts=np.array(m.faces,np.uint32)))
hueco=lambda m:m.hull().volume()-m.volume()
def parte(m,tol,prof=0):                              # corta por donde menos hueco sobra hasta que cada trozo sea casi convexo
    if hueco(m)<tol or prof>6: return [m.hull()]
    b=np.array(m.bounding_box()).reshape(2,3); mejor=None
    for e in range(3):
        if b[1,e]-b[0,e]<4: continue
        for t in np.linspace(.04,.96,24):
            x,y=m.split_by_plane(tuple(np.eye(3)[e]),b[0,e]+t*(b[1,e]-b[0,e]))
            if min(x.volume(),y.volume())<1: continue
            h=hueco(x)+hueco(y)
            if mejor is None or h<mejor[0]: mejor=(h,x,y)
    return parte(mejor[1],tol,prof+1)+parte(mejor[2],tol,prof+1) if mejor else [m.hull()]
mallas=[];v=lambda a:' '.join(f'{x:.5g}' for x in np.ravel(a))
def geoms(f,clase,tol):
    g=[]
    for h in parte(solido(lee(f)),tol):
        n=f'{f[2:]}_{len(g)}'; mallas.append(f'<mesh name="{n}" vertex="{v(np.array(h.to_mesh().vert_properties)[:,:3]*1e-3)}"/>'); g.append(f'<geom class="{clase}" mesh="{n}"/>')
    print(f,len(g),'trozos'); return g
O=[(0,0,.062),(0,0,.022),(.09,0,0),(.09,0,0),(.03,.022,0)]; X=[(0,0,1),(0,-1,0),(0,-1,0),(0,-1,0),(0,0,1)]
N=['base','hombro','codo','muneca','dedo']; S=['s1','s2','s3','s4',None]
# inercia del motor vista en la junta y fricción de engranes: las mismas de servo.rs
K=.0980665; red=31/15; arm=[.006/red**2,.006,.0005,.0005,.0005]; roce=[9.4*K*.06/red,9.4*K*.06]+[1.8*K*.06]*3
LIM=[(-185,185),(-23,146),(-160,23),(-155,26),(-23,73)]
SW='<site name="sw" type="box" pos=".062 -.0155 0" size=".013 .003 .010"/>\n'   # microswitch en la mordaza fija
masas=[[('m/p1',0),('m/p6',0),('m/s1',.055)],[('m/p2',0),('m/s2',.0134)],[('m/p3',0),('m/s3',.0134)],[('m/p4',0),('m/s4',.0134)],[('m/p5',0)]]
tol=[2500,700,700,350,120]; b='';cierra=''
for k in range(5):
    M,C,I=cuerpo(masas[k]); g=geoms(f'm/p{k+1}','pinza' if k>2 else 'pieza',tol[k])
    if S[k]: g+=geoms('m/'+S[k],'pieza',900)
    b+=f'<body name="{N[k]}" pos="{v(O[k])}"><joint name="{N[k]}" axis="{v(X[k])}" range="{LIM[k][0]} {LIM[k][1]}" armature="{arm[k]*.1:.5g}" frictionloss="{roce[k]*.1 if k else .03:.4g}"/>\n'
    b+=f'<inertial pos="{v(C)}" mass="{M:.5g}" fullinertia="{v([I[0,0],I[1,1],I[2,2],I[0,1],I[0,2],I[1,2]])}"/>\n'+'\n'.join(g)+'\n'+(SW if k==3 else ''); cierra+='</body>'
    print(f'{N[k]}: {M*1e3:.0f} g')
# arena: piso, cono central y pared
from math import pi,cos,sin
n=48; R=.1854; w=(R+.0016)*np.tan(pi/n); arena='<geom class="arena" type="plane" size="1 1 .1" pos="0 0 .008"/>\n'
for i in range(n):
    a=2*pi*i/n; arena+=f'<geom class="arena" type="box" size=".0015 {w:.5g} .023" pos="{(R+.0015)*cos(a):.5g} {(R+.0015)*sin(a):.5g} .023" euler="0 0 {a*180/pi:.5g}"/>\n'
c=[(r*cos(a),r*sin(a),z) for r,z in((.0867,.006),(.0664,.046),(.0664,.061)) for a in np.linspace(0,2*pi,48,endpoint=False)]
mallas.append(f'<mesh name="centro" vertex="{v(c)}"/>'); arena+='<geom class="arena" type="mesh" mesh="centro"/>\n'
open(A+'/brazo.xml','w').write(f'''<mujoco model="brazo"><compiler angle="degree" autolimits="true"/>
<option timestep="0.001" integrator="implicitfast" cone="elliptic" impratio="10"/>
<default><geom friction="0.35 0.003 0.0001" solref="0.004 1" condim="4"/>
<default class="arena"><geom contype="1" conaffinity="6"/></default>
<default class="pieza"><geom type="mesh" contype="2" conaffinity="7" mass="0"/></default>
<default class="pinza"><geom type="mesh" contype="2" conaffinity="7" mass="0" friction="0.5 0.003 0.0001"/></default></default>
<asset>{chr(10).join(mallas)}</asset>
<worldbody>{arena}{b}{cierra}
<body name="cubo" pos="0.11 0.075 0.023"><freejoint/><geom name="cubo" type="box" size=".015 .015 .015" mass=".027" contype="4" conaffinity="7"/></body>
</worldbody><sensor><touch name="sw" site="sw"/></sensor></mujoco>''')
