import trimesh,numpy as np,json,manifold3d as m3
O='/tmp/claude-1000/s/331584044943/scratchpad/lam5/'
def pon(f,x,y,g=0):
    m=trimesh.load(f'stl/{f}.stl'); m.apply_transform(trimesh.transformations.rotation_matrix(np.radians(g),[0,0,1]))
    m.apply_translation([x-m.bounds[:,0].mean(),y-m.bounds[0,1],0]); return m
placas={'partes2a7':[('sector',90,34,90),('union',18,6,0)],
 'meta':[('sector_meta',90,46,90),('union',11,6,0),('union_base',47,6,0),('union_base',97,6,0),('union_caja',150,6,0)]}
for k,L in placas.items():
    obj=[];M=[]
    for i,(f,x,y,g) in enumerate(L):
        m=pon(f,x,y,g); n=f'{O}{k}_{i}_{f}.stl'; m.export(n); b=m.bounds; assert b[0,:2].min()>=1 and b[1,:2].max()<=179,(f,b)
        a=m3.Manifold(m3.Mesh(np.array(m.vertices,np.float32),np.array(m.faces,np.uint32)))
        for q,fq in M: print(k,f,fq,'separación',round(a.min_gap(q,20),1))
        M.append((a,f)); obj.append({"path":n,"count":1,"filaments":[1],"assemble_index":[1],"pos_x":[0.0],"pos_y":[0.0],"pos_z":[0.0]})
    json.dump({"plates":[{"plate_name":k,"need_arrange":False,"objects":obj}]},open(O+k+'.json','w'))
