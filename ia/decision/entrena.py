# Etapa 1: imitación con DAgger (decide) y aprendizaje de los propios intentos (toma y deja).
# Desde la raíz, con el simulador ya compilado: python ia/decision/entrena.py. Sigue donde se quedó: estado en ia/decision/
import torch,numpy as np,subprocess,struct,os,glob,sys
A=os.path.dirname(os.path.abspath(__file__)); S=A+'/../../simulador'; A=os.environ.get('CARPETA',A); OBS,CTX=23,10; torch.manual_seed(1); torch.set_num_threads(6); os.makedirs(A+'/datos',exist_ok=True)
def red(*t): return torch.nn.Sequential(*[m for a,b in zip(t,t[1:]) for m in (torch.nn.Linear(a,b),torch.nn.ReLU())][:-1])
def guarda(R,f):
    with open(f,'wb') as o:
        for r in R:
            L=[m for m in r if isinstance(m,torch.nn.Linear)]; t=[L[0].in_features]+[l.out_features for l in L]; o.write(struct.pack(f'<{len(t)+1}I',len(t),*t))
            for l in L: o.write(l.weight.detach().numpy().astype('<f4').tobytes()+l.bias.detach().numpy().astype('<f4').tobytes())
def ajusta(r,X,f,pasos,lr=2e-3,lote=2048):
    o=torch.optim.AdamW(r.parameters(),lr,weight_decay=1e-4); h=torch.optim.lr_scheduler.OneCycleLR(o,lr*2,pasos); s=0
    for k in range(pasos):
        i=torch.randint(len(X),(lote,)); l=f(r(X[i]),i); o.zero_grad(); l.backward(); o.step(); h.step(); s=.98*s+.02*l.item()
    return s
def lee(p,n): return torch.tensor(np.concatenate([np.fromfile(f,'<f4').reshape(-1,n) for f in sorted(glob.glob(f'{A}/datos/{p}'))]))
D=red(OBS,64,64,11); T=red(CTX,48,48,2); P=red(CTX,64,64,2); J=red(CTX+2,64,64,1)      # J: ¿lo agarraría con esta corrección?
for r in (T,P): torch.nn.init.zeros_(r[-1].weight); torch.nn.init.zeros_(r[-1].bias)
RON=[(3000,5,True),(2500,3,False),(2500,2,False),(2500,1,False)]
for v,(n,mm,solo) in enumerate(RON):
    b=f'{A}/datos/v{v}'
    if not os.path.exists(b+'.dec'):
        c=['nice','-n','15',S+'/target/release/red','datos',f'{A}/red.bin' if v else '-',b,str(n),str(1_000_000*(v+1)),str(mm)]+(['maestro'] if solo else []); print(v,subprocess.run(c,capture_output=True,text=True).stdout.strip(),flush=True)
    d=lee('v*.dec',OBS+3); X,Y=d[:,:OBS],d[:,OBS:].long(); ce=torch.nn.functional.cross_entropy
    w=torch.ones(5); w[1:]=3.
    l=ajusta(D,X,lambda y,i: ce(y[:,:5],Y[i,0],weight=w)+ce(y[:,5:8],Y[i,1])+ce(y[:,8:],Y[i,2]),6000)
    with torch.no_grad(): y=D(X); ok=((y[:,:5].argmax(1)==Y[:,0])&(y[:,5:8].argmax(1)==Y[:,1])&(y[:,8:].argmax(1)==Y[:,2])).float().mean().item()
    d=lee('v*.int',1+CTX+4); t=d[d[:,0]==0]; p=d[d[:,0]==1]
    x=p[:,1:1+CTX]; c=p[:,-4:-2]; r=p[:,-2:]; b2=r.norm(dim=1)<.02; x=x[b2]; q=((c-r)[b2]/.005)
    lp=ajusta(P,x,lambda y,i: torch.nn.functional.huber_loss(y,q[i],delta=.4),4000)
    z=torch.cat([t[:,1:1+CTX],t[:,-4:-2]/.005],1); g=(t[:,-2:-1]); lj=ajusta(J,z,lambda y,i: torch.nn.functional.binary_cross_entropy_with_logits(y,g[i]),4000)
    e=torch.linspace(-1.2,1.2,13); G=torch.cartesian_prod(e,e)                                # la mejor corrección según J, sin alejarse sin motivo
    with torch.no_grad():
        x=t[torch.randperm(len(t))[:6000],1:1+CTX]; s=torch.stack([torch.sigmoid(J(torch.cat([x,k.expand(len(x),2)],1)))[:,0]-.01*k.pow(2).sum() for k in G],1); w2=torch.softmax(s/.01,1); m=w2@G
    ajusta(T,x,lambda y,i: torch.nn.functional.mse_loss(y,m[i]),3000)
    guarda((D,T,P),A+'/red.bin'); torch.save([r.state_dict() for r in (D,T,P,J)],A+'/estado.pt')
    print(f'vuelta {v}: imita {100*ok:.2f} %, agarres {len(t)} ({100*g.mean():.0f} % bien; con la mejor corrección {100*s.max(1)[0].mean():.0f} %), entregas {len(p)}, resto {lp:.3f}',flush=True)
