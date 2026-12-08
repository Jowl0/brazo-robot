# vision.pt -> ojo.bin, para usar la red en el navegador y en la laptop
import torch; from vision import A
e=torch.load(A+'/vision.pt')['red']; open(A+'/ojo.bin','wb').write(b''.join(e[f'{k}.{p}'].numpy().astype('<f4').tobytes() for k in 'a b b2 c c2 c3 d d2 e f'.split() for p in('weight','bias')))
