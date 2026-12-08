# Muestra de la base de datos de la etapa 2 para el panel («Datos»): fotos simuladas como las que se usaron para entrenar la visión,
# cada una con su respuesta (la silueta del objeto vista desde arriba, su posición y su giro).
# python ia/vision/galeria.py [cuántas]   → web/public/fotos/
import numpy as np,json,os,sys
from PIL import Image
from fotos import Foto,F,A
S=A+'/../../web/public/fotos'; os.makedirs(S,exist_ok=True); n=int(sys.argv[1]) if len(sys.argv)>1 else 24; r=np.random.default_rng(7)
nombres=[k for k in F if not F[k]['prueba']]; nuevos=[k for k in F if F[k]['prueba']]; lista=[]
for i in range(n):
    k=(nuevos if i%3==2 else nombres)[r.integers(len(nuevos if i%3==2 else nombres))]; f=Foto(k,int(r.integers(1e9))); f.varia()
    a,ra,g=r.uniform(0,6.28),r.uniform(.103,.169),r.uniform(0,6.28); hay=i!=n-1                  # la última, sin objeto: también hay fotos así
    q=np.array([r.uniform(-3.1,3.1),r.uniform(.6,1.7),r.uniform(-2,-.8),r.uniform(-1.6,-.6),r.choice([-.2,.7]),ra*np.cos(a) if hay else 3,ra*np.sin(a),.008+f.f['alto']/2,np.cos(g/2),0,0,np.sin(g/2)])
    Image.fromarray(f.toma(q)).save(f'{S}/{i:02d}.png'); m=f.planta(q) if hay else np.zeros((80,80),np.uint8); Image.fromarray(m).save(f'{S}/{i:02d}m.png')
    lista.append({'f':f'{i:02d}','objeto':k,'nuevo':bool(F[k]['prueba']),'hay':hay,'x':round(float(q[5])*1e3,1) if hay else None,'y':round(float(q[6])*1e3,1) if hay else None,'giro':round(float(np.degrees(g))%360,1) if hay else None})
open(f'{S}/fotos.rgb','wb').write(b''.join(np.array(Image.open(f'{S}/{x["f"]}.png').convert('RGB')).tobytes() for x in lista))   # los píxeles exactos, para que el navegador no los altere al leerlos
json.dump(lista,open(f'{S}/fotos.json','w'),ensure_ascii=False); print(len(lista),'fotos en',os.path.normpath(S))
