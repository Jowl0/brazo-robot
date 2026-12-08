import json,re,numpy as np,sys
B='/home/jowl/Documents/IA_esfm/brazo-robot'; X=open(B+'/simulador/brazo.xml').read(); F=json.load(open(B+'/web/lib/objetos.json')); out=[]
import trimesh
for i,f in enumerate(F):
    p=np.array(f['planta']); h=f['alto']/2; v=' '.join(f'{x:.5f} {y:.5f} {z:.5f}' for z in(-h,h) for x,y in p); a=abs(np.sum(p[:,0]*np.roll(p[:,1],-1)-np.roll(p[:,0],-1)*p[:,1]))/2
    s=re.sub(r'<body name="cubo".*?</body>',f'<body name="cubo" pos="0.11 0.075 {.008+h:.4f}"><freejoint/><geom name="cubo" type="mesh" mesh="objeto" mass="{a*2*h*700:.4f}" contype="4" conaffinity="7"/></body>',X,flags=re.S)
    s=s.replace('<worldbody>',f'<asset><mesh name="objeto" vertex="{v}"/></asset><worldbody>',1); n=f'p{i}.xml'; open(n,'w').write(s)
    g=np.mgrid[-.03:.03:600j,-.03:.03:600j].reshape(2,-1).T; e=np.roll(p,-1,0)-p; c=e[:,0][None]*(g[:,1][:,None]-p[:,1][None])-e[:,1][None]*(g[:,0][:,None]-p[:,0][None]); g=g[(c>=0).all(1)|(c<=0).all(1)]; z=(g[:,0]+1j*g[:,1])**3
    out.append(f"{sys.argv[1]}/{n} {np.mean(g[:,0]**2):.3e} {np.mean(g[:,1]**2):.3e} {np.mean(g[:,0]*g[:,1]):.3e} {z.mean().real:.3e} {z.mean().imag:.3e}  # {f['n']}")
open('lista_n.txt','w').write('\n'.join(out)+'\n')
