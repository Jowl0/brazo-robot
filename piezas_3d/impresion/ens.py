import trimesh,numpy as np,json
C='/home/jowl/Documents/IA_esfm/brazo-robot/piezas_3d/impresion/'; O='/tmp/claude-1000/s/331584044943/scratchpad/lam/'
a=trimesh.load(C+'sector_color.stl'); b=trimesh.load(C+'tintas.stl'); c=(a.bounds[0]+a.bounds[1])/2
T=trimesh.transformations.rotation_matrix(np.pi/2,[0,0,1])
for q,n in((a,'cuerpo'),(b,'codigos')): q.apply_translation([-c[0],-c[1],0]); q.apply_transform(T); q.export(O+n+'.stl')
print(a.bounds.round(1).tolist(),b.bounds.round(1).tolist())
json.dump({"plates":[{"plate_name":"sector meta","need_arrange":False,"objects":[
 {"path":O+n+'.stl',"count":1,"filaments":[f],"assemble_index":[1],"pos_x":[90.0],"pos_y":[84.0],"pos_z":[0.0]} for n,f in(('cuerpo',1),('codigos',2))]}]},open(O+'ens.json','w'))
