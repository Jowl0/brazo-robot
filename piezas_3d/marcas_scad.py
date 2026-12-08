"""Escribe marcas.scad con los cuadros de cada marca (0 = negro), para imprimirlas en otro color."""
import cv2
D=cv2.aruco.getPredefinedDictionary(cv2.aruco.DICT_4X4_50)
f=open("marcas.scad","w"); f.write("function marca_bits(id)=")
for i in [*range(6),*range(10,18),20]:
    f.write(f"id=={i}?{(cv2.aruco.generateImageMarker(D,i,6)//255).tolist()}:\n")
f.write("[];\n")
