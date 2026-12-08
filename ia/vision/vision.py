# Etapa 2: red que saca la silueta del objeto de una foto, sin códigos. python ia/vision/vision.py [rondas]
import torch,numpy as np,os,sys,time,mujoco,struct
from torch import nn; import torch.nn.functional as Fn
from fotos import Foto,F,N,M,L,A
class Ojo(nn.Module):
    def __init__(s):
        super().__init__(); c=lambda a,b,e=1,d=1: nn.Conv2d(a,b,3,e,d,d); s.a=c(3,12,2); s.b=c(12,24,2); s.b2=c(24,24); s.c=c(24,48,2); s.c2=c(48,48); s.c3=c(48,48,1,2); s.d=c(48,24); s.d2=c(24,24); s.e=c(24,12); s.f=c(12,1)
    def forward(s,x):
        r=Fn.relu; u=lambda x: Fn.interpolate(x,scale_factor=2,mode='nearest'); a=r(s.a(x)); b=r(s.b2(r(s.b(a)))); c=r(s.c3(r(s.c2(r(s.c(b)))))); d=r(s.d2(r(s.d(u(c)))+b)); return s.f(r(s.e(u(d)))+a)
def prepara(im): return (torch.from_numpy(im).permute(0,3,1,2).float()/255-.5)*2
def lee(y):                                                          # máscara -> hay, x, y (m), matriz de forma (m²)
    p=torch.sigmoid(y[:,0]).clone(); p[p<.3]=0; b=p.flatten(1).max(1)[1]; i=torch.arange(M); X,Y=torch.meshgrid(i,i,indexing='xy'); cx,cy=b%M,b//M
    p=p*(((X[None]-cx[:,None,None])**2+(Y[None]-cy[:,None,None])**2)<64); w=p.sum((1,2)); e=L/M; x=((X+.5)*e-L/2)[None]; yy=(L/2-(Y+.5)*e)[None]; k=w.clamp(min=1e-3)
    an=lambda v: (.8445*v-4.31e-6).clamp(min=5e-6)                  # la silueta sale borrosa: medido con objetos conocidos
    mx=(p*x).sum((1,2))/k; my=(p*yy).sum((1,2))/k; dx,dy=x-mx[:,None,None],yy-my[:,None,None]; return torch.stack([(w>4).float(),mx,my,an((p*dx*dx).sum((1,2))/k),an((p*dy*dy).sum((1,2))/k),.791*(p*dx*dy).sum((1,2))/k,.777*(p*(dx**3-3*dx*dy**2)).sum((1,2))/k,.777*(p*(3*dx**2*dy-dy**3)).sum((1,2))/k,w],1)
class Lote:
    def __init__(s,prueba,sem): s.f=[Foto(n,sem+i) for i,n in enumerate(F) if F[n]['prueba']==prueba]; s.r=np.random.default_rng(sem)
    def da(s,n):
        I=np.zeros((n,N,N,3),np.uint8); Y=np.zeros((n,M,M),np.uint8); C=np.zeros((n,3),np.float32); r=s.r
        for i in range(n):
            f=s.f[i%len(s.f)]; f.varia(); a=r.uniform(0,6.28); ra=r.uniform(.103,.169); g=r.uniform(0,6.28); hay=r.random()>.08
            q=np.array([r.uniform(-3.1,3.1),r.uniform(.6,1.7),r.uniform(-2,-.8),r.uniform(-1.6,-.6),r.choice([-.2,.7]),ra*np.cos(a) if hay else 3,ra*np.sin(a),.008+f.f['alto']/2,np.cos(g/2),0,0,np.sin(g/2)])
            I[i]=f.toma(q)
            if hay:
                R=f.R; R.enable_segmentation_rendering(); z=R.render(); R.disable_segmentation_rendering(); v=((z[:,:,0]==f.ob)&(z[:,:,1]==5)).sum(); p=f.planta(q)
                if v>.4*p.sum()/255*4: Y[i]=p; C[i]=[1,q[5],q[6]]
        return I,Y,C
if __name__=='__main__':
    torch.set_num_threads(int(os.environ.get('HILOS',8))); torch.manual_seed(0); r=Ojo(); o=torch.optim.AdamW(r.parameters(),2e-3); G=A+'/vision.pt'; k0=0; R=int(sys.argv[1]) if len(sys.argv)>1 else 30
    if os.path.exists(G): e=torch.load(G); r.load_state_dict(e['red']); o.load_state_dict(e['o']); k0=e['k']
    T=Lote(False,1000+k0); P=Lote(True,5); pi,py,pc=P.da(600); t0=time.time(); I=Y=None
    for k in range(k0,R):
        i,y,_=T.da(3000); I=i if I is None else np.concatenate([I,i])[-9000:]; Y=y if Y is None else np.concatenate([Y,y])[-9000:]; tg=time.time()-t0; s=0
        for g in o.param_groups: g['lr']=2e-3*(1-k/R)+5e-5
        r.train()
        for _ in range(3):
            for b in torch.randperm(len(I)).split(48):
                b=b.numpy(); t=torch.from_numpy(Y[b]).float()/255; l=Fn.binary_cross_entropy_with_logits(r(prepara(I[b]))[:,0],t,pos_weight=torch.tensor(4.)); o.zero_grad(); l.backward(); nn.utils.clip_grad_norm_(r.parameters(),1.); o.step(); s=.98*s+.02*l.item()
        with torch.no_grad(): z=torch.cat([lee(r(prepara(x))) for x in np.array_split(pi,10)]).numpy()
        h=pc[:,0]>0; v=h&(z[:,0]>0); e=np.hypot(*(z[v,1:3]-pc[v,1:]).T)*1e3
        print(f'ronda {k+1}: resto {s:.4f}; objetos nunca vistos: encuentra {100*v.sum()/h.sum():.1f} %, error medio {np.median(e):.1f} mm, 95 % bajo {np.percentile(e,95):.1f} mm, avisos falsos {100*(z[~h,0]>0).mean():.0f} %  ({time.time()-t0:.0f} s)',flush=True)
        torch.save(dict(red=r.state_dict(),o=o.state_dict(),k=k+1),G)
