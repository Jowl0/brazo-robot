"""Rechaza agujeros de tornillo con medida suelta en brazo.scad (regla del 2026-12-07).
Todo cylinder con d ≤ 4 mm debe usar una constante del bloque TORNILLOS (d_G, d_M, ...)
o llevar en su línea el comentario «no-tornillo». Imprime el estado de cada constante usada.
Sale con error si encuentra un número suelto. Uso: python impresion/revisa_tornillos.py [pieza ...]"""
import re, sys, os
CAD = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
src = open(f'{CAD}/brazo.scad').read().splitlines()
malos = []
for i, l in enumerate(src, 1):
    if 'no-tornillo' in l: continue
    for m in re.finditer(r'cylinder\(([^;]*?)\)', l):
        for v in re.findall(r'\bd1?=\s*([0-9.]+)\b', m.group(1)):
            if float(v) <= 4: malos.append((i, v, l.strip()[:110]))
est = {}
for l in src:
    m = re.match(r'\s*(d_\w+|p_\w+)\s*=\s*([0-9.]+);\s*//(.*)', l)
    if m: est[m.group(1)] = (m.group(2), m.group(3).strip())
print('Tornillos:')
for k, (v, c) in est.items(): print(f'  {k:5} = {v:4}  {"⚠ " if "SIN VALIDAR" in c else "  "}{c}')
if malos:
    print('\nERROR: agujeros con medida suelta (usa una constante d_*/p_* o marca «no-tornillo»):')
    for i, v, l in malos: print(f'  línea {i}: d={v}  {l}')
    sys.exit(1)
print('ok: ningún agujero de tornillo con medida suelta')
