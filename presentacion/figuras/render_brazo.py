import mujoco, numpy as np, sys
from PIL import Image
m=mujoco.MjModel.from_xml_path('simulador/brazo.xml'); d=mujoco.MjData(m)
m.vis.headlight.ambient[:]=.45; m.vis.headlight.diffuse[:]=.6; m.vis.headlight.specular[:]=.1
for i in range(m.ngeom):
    if m.geom_type[i]==mujoco.mjtGeom.mjGEOM_PLANE: m.geom_rgba[i,3]=0
    m.geom_matid[i]=-1
    if m.geom_rgba[i,3]>0: g=m.geom_rgba[i,:3].mean(); m.geom_rgba[i,:3]=0.35+0.55*g
m.vis.global_.offwidth=800; m.vis.global_.offheight=600
R=mujoco.Renderer(m,600,800); P=np.array([240,238,232])
def pose(q,name,az=90,el=-5,dist=0.55,look=(0.07,0,0.09),cubo=None,tenue=False):
    m.geom_rgba[m.geom_bodyid==0,3]=np.where(m.geom_type[m.geom_bodyid==0]==mujoco.mjtGeom.mjGEOM_PLANE,0,0 if tenue else 1)
    mujoco.mj_resetData(m,d)
    for j,v in zip(['base','hombro','codo','muneca','dedo'],q): d.qpos[m.jnt_qposadr[m.joint(j).id]]=v
    if cubo: a=m.jnt_qposadr[m.joint(5).id]; d.qpos[a:a+3]=cubo
    mujoco.mj_forward(m,d)
    c=mujoco.MjvCamera(); c.lookat[:]=look; c.azimuth=az; c.elevation=el; c.distance=dist
    R.update_scene(d,c); img=R.render().copy()
    R.enable_segmentation_rendering(); R.update_scene(d,c); s=R.render()[...,0]; R.disable_segmentation_rendering()
    img[s<0]=P; Image.fromarray(img).save(f'{sys.argv[1]}/{name}.png')
pose([0,1.008,-1.268,-1.311,0.35],'lado',el=0,dist=0.42,look=(0.06,0,0.1),cubo=[0.135,-0.011,0.015],tenue=True)
pose([0.6,0.6,-0.9,-1.2,0.35],'tres',az=140,el=-28,dist=0.62,look=(0.02,0,0.05))
