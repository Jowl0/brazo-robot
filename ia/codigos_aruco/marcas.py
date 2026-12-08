"""Hoja carta con las marcas (imprimir al 100 %) y sus imágenes para el visor."""
import cv2, numpy as np, os
from PIL import Image, ImageDraw, ImageFont
from detectar import DIC
A=os.path.dirname(os.path.abspath(__file__)); mm=300/25.4; L=round(28*mm); M=43*6
hoja=Image.new("L",(2550,3300),255); d=ImageDraw.Draw(hoja); F=ImageFont.load_default(34); os.makedirs(A+"/../../web/public/marcas",exist_ok=True)
d.text((200,130),"Imprimir al 100 %, sin ajustar a la página. La línea mide 100 mm.",fill=0,font=F); d.line((200,200,200+100*mm,200),fill=0,width=5)
for k,i in enumerate([*range(6),*range(10,18),20]):
    x=200+(k%4)*560; y=300+(k//4)*560; g=cv2.aruco.generateImageMarker(DIC,i,M)
    d.rectangle((x,y,x+L,y+L),outline=170); hoja.paste(Image.fromarray(g),(x+(L-M)//2,y+(L-M)//2))
    d.text((x,y+L+12),f"Cubo, cara {i+1}" if i<6 else "Meta" if i==20 else f"Perímetro {i-9}",fill=0,font=F)
    v=np.full((140,140),255,np.uint8); v[16:124,16:124]=cv2.aruco.generateImageMarker(DIC,i,108); cv2.imwrite(f"{A}/../../web/public/marcas/{i}.png",v)
hoja.save(A+"/marcas.pdf",resolution=300)
