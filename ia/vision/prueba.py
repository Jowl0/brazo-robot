# Prueba completa de la etapa 2: el brazo simulado solo ve fotos, sin códigos. python prueba.py <ensayos> <proceso>
import sys,subprocess,numpy as np,os,torch
from vision import Ojo,prepara,lee,A
from fotos import Foto
torch.set_num_threads(1); n=int(sys.argv[1]); h=int(sys.argv[2]) if len(sys.argv)>2 else 0; L=[l.split()[0] for l in open(A+'/prueba.txt')]; r=Ojo(); r.load_state_dict(torch.load(A+'/vision.pt')['red']); r.eval()
f=[Foto(os.path.basename(x)[:-4],77+h) for x in L]; e=dict(os.environ,OBJETOS=A+'/prueba.txt',SEMILLA=str(950_000_000+h*1000)); p=subprocess.Popen([A+'/../../simulador/target/release/red','fotos',A+'/red.bin','-',str(n)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,env=e); antes=-1
while True:
    b=p.stdout.read(104)
    if len(b)<104: break
    v=np.frombuffer(b,'<f8'); k=int(v[0]); o=f[k%len(f)]
    if k!=antes: o.varia(); antes=k                                  # otra luz, otro color y otro lente en cada ensayo
    with torch.no_grad(): s=lee(r(prepara(o.toma(v[1:13])[None])))[0].numpy().astype('<f8')
    p.stdin.write(s[:8].tobytes()); p.stdin.flush()
