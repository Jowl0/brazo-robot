"""Arma, lamina y COMPRUEBA una cama. Correr desde piezas_3d/ con: python impresion/cama.py NOMBRE PIEZA[@grados] ...

1. Regenera cada pieza con openscad desde brazo.scad y la compara con stl/: si cambió, la actualiza (nunca se lamina un STL viejo).
2. La primera pieza va en la esquina de arriba a la izquierda; las demás se acomodan solas en los huecos que quedan (4 mm de separación).
3. Lamina con Bambu Studio (m.json, p20.json, f1.json: A1 mini, 0.20 mm, PETG blanco; FIL=f_verde.json para verde).
4. Comprueba el .3mf: cada objeto debe tener el mismo volumen que la pieza pedida (±0.3 %) y no puede sobrar ni faltar ninguna.
   Si algo no cuadra, sale con error y NO copia nada a ~/bambulab.
"""
import sys, os, re, json, subprocess, zipfile, tempfile
import numpy as np, trimesh
from PIL import Image, ImageDraw
from scipy.ndimage import binary_dilation

AQUI = os.path.dirname(os.path.abspath(__file__)); CAD = os.path.dirname(AQUI)
nombre, pedidas = sys.argv[1], sys.argv[2:]
O = tempfile.mkdtemp(prefix='cama_')

def regenera(p):
    n = f'{O}/n_{p}.stl'
    subprocess.run(['openscad', '-q', '-D', f'pieza="{p}"', '-o', n, f'{CAD}/brazo.scad'], check=True, timeout=600)
    nueva, vieja = trimesh.load(n), f'{CAD}/stl/{p}.stl'
    if not os.path.exists(vieja) or abs(trimesh.load(vieja).volume / nueva.volume - 1) > 1e-3:
        print(f'  {p}: el STL estaba viejo, se actualiza'); nueva.export(vieja)
    return trimesh.load(vieja)

def gira(m, g):
    m = m.copy(); m.apply_transform(trimesh.transformations.rotation_matrix(np.radians(g), [0, 0, 1])); return m
def pon(m, x, y):  # esquina inferior izquierda en (x, y)
    m = m.copy(); m.apply_translation([x - m.bounds[0, 0], y - m.bounds[0, 1], -m.bounds[0, 2]]); return m
def huella(m):     # planta a 0.5 mm por píxel
    im = Image.new('1', (360, 360)); d = ImageDraw.Draw(im)
    for t in m.vertices[m.faces][:, :, :2] * 2: d.polygon([tuple(p) for p in t], fill=1)
    return np.array(im)

if subprocess.run([sys.executable, f'{AQUI}/revisa_tornillos.py']).returncode: sys.exit('Hay agujeros de tornillo con medida suelta. No se laminó nada.')
def sin_validar(p):  # constantes de tornillo SIN VALIDAR que cambian la pieza p (se prueba engordándolas)
    import re
    usa = []
    for l in open(f'{CAD}/brazo.scad'):
        m = re.match(r'\s*(d_\w+)\s*=\s*([0-9.]+);.*SIN VALIDAR', l)
        if not m: continue
        n = f'{O}/v_{p}_{m.group(1)}.stl'
        subprocess.run(['openscad', '-q', '-D', f'pieza="{p}"', '-D', f'{m.group(1)}={float(m.group(2)) + 0.8}', '-o', n, f'{CAD}/brazo.scad'], check=True, timeout=600)
        if abs(trimesh.load(n).volume / trimesh.load(f'{CAD}/stl/{p}.stl').volume - 1) > 1e-5: usa.append(m.group(1))
    return usa

piezas = []
for t in pedidas:
    p = t.split('@')[0]
    if not p.startswith(('prueba', 'probeta')) and not os.environ.get('SIN_VALIDAR_OK'):
        regenera(p); u = sin_validar(p)
        if u: sys.exit(f'{p} usa tornillos SIN VALIDAR ({", ".join(u)}): imprime antes su prueba. No se laminó nada.')
for t in pedidas:
    p, g = (t.split('@') + ['0'])[:2]; piezas.append((p, float(g), regenera(p)))

colocadas, ocu = [], np.zeros((360, 360), bool)
yy, xx = np.mgrid[:17, :17]; disco = (xx - 8) ** 2 + (yy - 8) ** 2 <= 64
for i, (p, g, m) in enumerate(piezas):
    if i == 0:
        m = gira(m, g); e = m.extents
        c = pon(m, 90 - e[0]/2, 90 - e[1]/2) if os.environ.get('CENTRO') else pon(m, 3, 177 - e[1])   # CENTRO=1: al centro; si no, en una esquina
    else:
        lleno = binary_dilation(ocu, disco); c = None
        for gg in [g + a for a in range(0, 180, 15)]:
            mg = gira(m, gg); e = mg.extents
            for x in range(3, int(177 - e[0])):
                for y in range(3, int(177 - e[1])):
                    if lleno[int(y * 2):int((y + e[1]) * 2) + 1, int(x * 2):int((x + e[0]) * 2) + 1].any():
                        q = pon(mg, x, y)
                        if (lleno & huella(q)).any(): continue
                    c = pon(mg, x, y); break
                if c is not None: break
            if c is not None: break
        if c is None: sys.exit(f'NO CABE: {p}. No se laminó nada.')
    b = c.bounds; assert b[0, :2].min() >= 1 and b[1, :2].max() <= 179, (p, b)
    ocu |= huella(c); colocadas.append((p, c)); print(f'  {p} en x {b[0,0]:.0f}–{b[1,0]:.0f}, y {b[0,1]:.0f}–{b[1,1]:.0f}')

obj = []
for i, (p, c) in enumerate(colocadas):
    n = f'{O}/{i}_{p}.stl'; c.export(n)
    obj.append({"path": n, "count": 1, "filaments": [1], "assemble_index": [1], "pos_x": [0.0], "pos_y": [0.0], "pos_z": [0.0]})
json.dump({"plates": [{"plate_name": nombre, "need_arrange": False, "objects": obj}]}, open(f'{O}/a.json', 'w'))
Image.fromarray(~ocu[::-1]).save(f'{O}/planta.png')
r = subprocess.run([os.path.expanduser('~/.local/bin/bambu-studio'), '--slice', '0', '--load-settings', 'm.json;p20.json',
                    '--load-filaments', os.environ.get('FIL', 'f1.json'), '--load-assemble-list', f'{O}/a.json', '--outputdir', O,
                    '--export-3mf', 'c.gcode.3mf'], cwd=AQUI, capture_output=True, timeout=400)
f3 = f'{O}/c.gcode.3mf'
if not os.path.exists(f3): sys.exit(f'Bambu no laminó (código {r.returncode}).')

# --- comprobación: lo laminado es exactamente lo pedido ---
z = zipfile.ZipFile(f3); info = z.read('Metadata/slice_info.config').decode()
if 'value="true"' in re.search(r'key="outside" value="\w+"', info).group(0): sys.exit('Algo queda fuera de la cama.')
vol = []
for f in [n for n in z.namelist() if n.startswith('3D/Objects/')]:
    for o in re.findall(r'<object id="\d+".*?</object>', z.read(f).decode(), re.S):
        v = np.array(re.findall(r'<vertex x="([^"]+)" y="([^"]+)" z="([^"]+)"', o), float)
        t = np.array(re.findall(r'<triangle v1="(\d+)" v2="(\d+)" v3="(\d+)"', o), int)
        vol.append(trimesh.Trimesh(v, t, process=False).volume)
quiero = sorted((c.volume, p) for p, c in colocadas); hay = sorted(vol)
if len(hay) != len(quiero): sys.exit(f'Se pidieron {len(quiero)} piezas y el 3mf tiene {len(hay)}.')
for (vq, p), vh in zip(quiero, hay):
    if abs(vh / vq - 1) > 3e-3: sys.exit(f'{p}: el 3mf tiene {vh/1000:.2f} cm³, la pieza mide {vq/1000:.2f} cm³.')
    print(f'  ok {p}: {vh/1000:.2f} cm³')
t = int(re.search(r'key="prediction" value="(\d+)"', info).group(1)); w = re.search(r'key="weight" value="([\d.]+)"', info).group(1)
dest = os.path.expanduser(f'~/bambulab/{nombre}.gcode.3mf'); os.replace(f3, dest)
print(f'LISTO {dest}: {t//3600} h {t%3600//60} min, {w} g. Planta: {O}/planta.png')
