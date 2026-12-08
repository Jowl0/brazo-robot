# Objetos distintos que caben en la pinza -> un modelo de MuJoCo por objeto. Cada cuerpo se describe por su planta (polígono, en metros) y su altura.
import numpy as np,json,os,re
A=os.path.dirname(os.path.abspath(__file__)); X=open(A+'/../../simulador/brazo.xml').read(); rg=np.random.default_rng(3)
def reg(n,r,g=0): a=np.arange(n)*2*np.pi/n+g; return np.c_[r*np.cos(a),r*np.sin(a)]
def rec(a,b): return np.array([[-a,-b],[a,-b],[a,b],[-a,b]])/2
F={}
for i in range(36):
    h=rg.uniform(.026,.036); k=i%6
    if k==0: p,t=rec(*rg.uniform(.018,.034,2)),'caja'
    elif k==1: p,t=reg(24,rg.uniform(.009,.017)),'cilindro'
    elif k==2: p,t=reg(6,rg.uniform(.012,.0185)),'hexágono'
    elif k==3: p,t=reg(3,rg.uniform(.016,.021)),'triángulo'
    elif k==4: p,t=reg(24,1)*[rg.uniform(.014,.02),rg.uniform(.009,.014)],'óvalo'
    else: p,t=reg(8,1)*[rg.uniform(.012,.017)]*1.,'octágono'
    p=p-p.mean(0); F[f'o{i:02d}']=dict(tipo=t,alto=round(h,4),planta=p.round(5).tolist(),prueba=i>=30)
for n,f in F.items():
    p=np.array(f['planta']); h=f['alto']/2; v=' '.join(f'{x:.5f} {y:.5f} {z:.5f}' for z in(-h,h) for x,y in p); a=abs(np.sum(p[:,0]*np.roll(p[:,1],-1)-np.roll(p[:,0],-1)*p[:,1]))/2
    s=re.sub(r'<body name="cubo".*?</body>',f'<body name="cubo" pos="0.11 0.075 {.008+h:.4f}"><freejoint/><geom name="cubo" type="mesh" mesh="objeto" mass="{a*2*h*700:.4f}" contype="4" conaffinity="7"/></body>',X,flags=re.S)
    s=s.replace('<worldbody>',f'<asset><mesh name="objeto" vertex="{v}"/></asset><worldbody>',1); open(f'{A}/objetos/{n}.xml','w').write(s)
json.dump(F,open(A+'/objetos.json','w'),ensure_ascii=False)
