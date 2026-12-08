# Firmware del brazo (ESP32)

`brazo.ino` es el programa de la ESP32 normal. Es la copia en C++ de las reglas que ya se probaron en la simulación (`simulador/src/esp32.rs`).

## Qué hace

La ESP32 crea su propia red WiFi (`RED` y `CLAVE` en `secretos.h`). La laptop se conecta a esa red y le manda una orden cada 20 ms por UDP, al puerto 4210. En cada ciclo de 20 ms, la ESP32 hace esto:

1. Ignora las órdenes atrasadas y las que traen algo que no es un número.
2. Si pasa medio segundo sin recibir órdenes, se queda quieta.
3. Recorta la orden a la zona segura: de 105 a 165 mm del centro y de 24.5 a 133 mm de alto.
4. Con la pinza cerrada, no pasa de 150 mm. Si tomó algo más afuera, primero lo jala hacia adentro por el piso y luego lo levanta.
5. Mueve la pinza en línea recta y a velocidad limitada.
6. Calcula el ángulo de cada servo (cinemática inversa).
7. Antes de moverse, revisa que el brazo no vaya a chocar con el piso, la pared, la columna del centro ni consigo mismo. Si un movimiento chocaría, solo mueve los servos que no empeoran el choque.
8. Suma lo que el brazo cuelga por su peso y convierte cada ángulo en un pulso de servo.
9. Le contesta a la laptop si ya llegó y si el microswitch está apretado.

## Conexiones

| Servo | GPIO |
|---|---|
| Base (MG996R, con engranes 31:15) | 13 |
| Hombro (MG996R) | 14 |
| Codo (MG90S) | 27 |
| Muñeca (MG90S) | 26 |
| Dedo (MG90S) | 25 |
| Microswitch (el otro lado a tierra) | 33 |

Los servos se alimentan con el regulador de 5 V, nunca con la ESP32. La tierra es común con la ESP32.

## Mensajes

La laptop manda 25 bytes, en little endian:

- el número de la orden (`uint32`), que siempre debe subir;
- el modo (`uint8`);
- 5 valores (`float`).

| Modo | Para qué | Los 5 valores |
|---|---|---|
| 1, pinza | uso normal | giro (rad), distancia (m), altura (m), sin uso, dedo (rad) |
| 0, servo por servo | calibrar | un ángulo por junta (rad) |
| 2, centrar | montar los horns (`docs/ARMADO.md`) | se ignoran: todos los servos van a la mitad |

La ESP32 contesta con 36 bytes:

- el número de la última orden aceptada;
- los avisos: el bit 0 indica que llegó y el bit 1 que el microswitch está apretado;
- los 5 ángulos;
- el punto de la pinza.

## Cargarlo

1. Copia `secretos.h.ejemplo` como `secretos.h` y cambia la clave.
2. En el Arduino IDE o con `arduino-cli`, usa la placa `esp32:esp32:esp32` (Arduino core 3.x o 4.x) y súbelo por USB.

**Con los servos conectados, la primera orden los hace saltar a la postura de reposo**, porque un servo no sabe dónde está. La primera vez, prueba sin servos, o con el brazo sin armar y los horns sueltos.

## Lo que falta calibrar con el brazo real

- `CENTRO`: el ángulo de cada junta con el servo a la mitad.
- `LLENO`, `ZONA` y la función `cuelga`: cuánto cuelga el brazo por su peso.
- Que la pinza no choque al cerrar hasta -0.34 rad.

## Para que Gemini te lo explique

Pégale `brazo.ino` con este texto:

> Explícame este firmware de ESP32 para un brazo robótico de 5 servos, parte por parte y en español sencillo: qué recibe, qué hace cada función, por qué existe cada regla de seguridad y cómo se convierte un punto (giro, distancia, altura) en ángulos de servo. Usa ejemplos con números.
