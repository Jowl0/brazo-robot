# Brazo robot

Brazo robótico impreso en 3D que **aprende** a encontrar un objeto con la cámara de un celular, tomarlo y dejarlo donde se le pide.

Proyecto final de **Fundamentos de Inteligencia Artificial** (ESFM), diciembre de 2026.
Joel Reyes García y Rodrigo Sosa Mendoza.

<p align="center"><img src="presentacion/figuras/portada.png" width="380" alt="El brazo en su arena"></p>

## La idea

El brazo lo diseñamos e imprimimos nosotros: 5 servos, una ESP32 que los mueve y un celular arriba como cámara.
El proyecto de IA es estudiar **qué datos tiene el brazo, cómo conseguir muchos y cómo aprender de ellos** a controlarlo.

La laptop manda una orden 50 veces por segundo: **un punto** a donde llevar la pinza (giro, distancia, altura) y cuánto abrirla.
Esa orden la puede llenar una persona con flechas, un algoritmo de reglas o las redes neuronales; la ESP32 la convierte en ángulos y nunca deja salir de la zona segura.

```
cámara ──► redes: qué hacer y cuánto corregir ──► orden (punto) ──► ESP32 ──► 5 servos
   ▲                                                                  │
   └──────────── «ya llegué», botón de la pinza, ángulos ◄────────────┘
```

## Técnicas que combina

| Técnica | Red | Qué aprende |
|---|---|---|
| Red neuronal: clasificación | `decide` (23 → 64 → 64 → 11) | qué hacer ahora: a dónde ir, a qué altura, cómo la pinza |
| Red neuronal: regresión | `toma`, `deja` | cuántos milímetros corregir al tomar y al dejar |
| Red convolucional (segmentación, tipo U-Net) | `Ojo` | dónde está el objeto y su forma, sin códigos |
| Algoritmo evolutivo (método de entropía cruzada) | maniobra | 5 números para girar y tomar un triángulo |
| Aprendizaje por imitación (DAgger) | entrenamiento de `decide` | cómo juntar datos útiles |

## Base de datos propia

Toda generada en simulación (Rust + MuJoCo), sin etiquetar a mano: un **maestro** de reglas anota la respuesta correcta cada 20 ms.

- **1 034 996 decisiones** etiquetadas (23 entradas + 3 etiquetas), de 10 500 ensayos.
- **29 664 intentos** de tomar y dejar (situación, corrección usada y resultado).
- **Fotos simuladas** de objetos variados para la visión.

La simulación incluye juego en los engranes, retraso y pérdida de paquetes del WiFi, y ruido y retraso de la cámara.
Los datos (207 MB) no van en el repositorio porque se regeneran (ver abajo).

## Cada etapa resolvió un problema

| Etapa | Qué logró | Problema que quedaba |
|---|---|---|
| 1. Algoritmo (reglas a mano) | 299 de 300; 66 % a la primera | no aprende; un cubo tomado en diagonal gira dentro de la pinza |
| 2. Imitación del maestro | la red aprende las reglas | copia también sus tropiezos: 48 % a la primera |
| 3. DAgger | 79 % a la primera | siguen faltando milímetros |
| 4. Correcciones aprendidas | 83 %; 300 de 300 con engranes flojos | necesita códigos para ver |
| 5. Visión (`Ojo`) | cualquier objeto, a 1.4 mm | el triángulo resbala en ciertos giros: 52 % |
| 6. Evolución | triángulo: 91 % a la primera | — |

## Resultados

Los mismos 300 casos nuevos (no usados al entrenar) para el algoritmo y para la red. «En su lugar» = el cubo queda a menos de 8.5 mm del centro de la meta.

| | Algoritmo (1.5°) | Red (1.5°) | Algoritmo (4°) | Red (4°) |
|---|---|---|---|---|
| Cubos en su lugar | 299 | **300** | 275 | **300** |
| A la primera | 66 % | **83 %** | 59 % | **76 %** |
| Tiempo promedio | 10.9 s | **8.0 s** | 10.9 s | **8.8 s** |
| Error al dejarlo | 3.1 mm | **1.7 mm** | 3.1 mm | **2.4 mm** |

Los grados son el juego de los engranes. **Todo está medido en simulación**; falta comprobarlo en el brazo real.

## Carpetas

| Carpeta | Qué hay | Lenguaje |
|---|---|---|
| `ia/decision/` | Redes `decide`, `toma` y `deja`: imitación con DAgger y correcciones aprendidas | Python (PyTorch) |
| `ia/vision/` | Red `Ojo` (silueta del objeto desde la foto) y agarre según la forma | Python (PyTorch) |
| `ia/codigos_aruco/` | Primer detector de códigos ArUco (prototipo) | Python (OpenCV) |
| `simulador/` | Física, maestro, algoritmo, ESP32 simulada y evolución (`src/evo.rs`) | Rust + MuJoCo |
| `firmware_esp32/` | Programa de la ESP32 que mueve los servos | C++ (Arduino) |
| `piezas_3d/` | Piezas del brazo y la arena, y scripts para imprimirlas | OpenSCAD, Python |
| `presentacion/` | Presentación (`presentacion_brazo.pdf`) y material de apoyo del firmware (`apendice_brazo.pdf`) | LaTeX |

## Cómo correrlo

Funciona en Linux y macOS. En Windows, usa WSL (Ubuntu).

**1. Lo que hay que instalar**

- [Rust](https://rustup.rs) y un compilador de C (`build-essential` en Ubuntu, Xcode Command Line Tools en macOS).
- Python 3.10 o más nuevo.
- [MuJoCo 4.0.1](https://github.com/google-deepmind/mujoco/releases/tag/4.0.1): descarga el archivo de tu sistema y descomprímelo donde quieras.

```bash
# Ejemplo en Linux (x86_64)
curl -LO https://github.com/google-deepmind/mujoco/releases/download/4.0.1/mujoco-4.0.1-linux-x86_64.tar.gz
tar xzf mujoco-4.0.1-linux-x86_64.tar.gz
export MUJOCO_DIR=$PWD/mujoco-4.0.1
```

**2. Compilar el simulador** (con `MUJOCO_DIR` apuntando a la carpeta de MuJoCo)

```bash
cd simulador
cargo build --release
cd ..
```

**3. Instalar lo de Python** (en un entorno virtual)

```bash
python3 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt
```

Sin tarjeta NVIDIA, torch para CPU pesa mucho menos: añade `--extra-index-url https://download.pytorch.org/whl/cpu`.

**4. Usarlo** (desde la raíz del repositorio)

```bash
# Comparar la red entrenada contra el algoritmo en 300 casos nuevos
simulador/target/release/red compara ia/decision/red.bin

# Volver a entrenar las redes de decisión (genera la base de datos si no está)
python ia/decision/entrena.py

# Entrenar la red de visión
python ia/vision/vision.py
```

Las redes ya entrenadas vienen en el repositorio (`ia/decision/*.bin`, `ia/vision/*.bin`), así que la comparación funciona sin entrenar nada.

**Firmware:** copia `firmware_esp32/brazo/secretos.h.ejemplo` como `secretos.h`, pon una clave propia y carga `brazo.ino` en la ESP32 con el IDE de Arduino.

## Versión

**v1** (7 de diciembre de 2026): la versión que se entrega, marcada con la etiqueta `v1`.
Pendiente para una v2: armar y calibrar el brazo real y reentrenar la visión con fotos reales.
