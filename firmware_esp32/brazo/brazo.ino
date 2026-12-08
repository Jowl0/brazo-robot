// Firmware del brazo del cubo (ESP32 normal, Arduino core 3.x o 4.x).
//
// La ESP32 crea su propia red WiFi. La laptop le manda una orden cada 20 ms por UDP y la ESP32:
//   1. ignora órdenes atrasadas o que no son números,
//   2. si pasa 0.5 s sin órdenes, se queda quieta,
//   3. recorta la orden a la zona segura,
//   4. mueve la pinza en línea recta y a velocidad limitada,
//   5. calcula los ángulos de cada servo (cinemática inversa),
//   6. no se mueve si el brazo fuera a chocar,
//   7. compensa lo que el brazo cuelga por su peso,
//   8. manda el pulso a los 5 servos,
//   9. le contesta a la laptop si ya llegó.
//
// Es la copia de simulador/src/esp32.rs (la simulación). Si cambia una regla allá, cambia aquí también.
// Unidades: metros y radianes. Juntas: 0 base, 1 hombro, 2 codo, 3 muñeca, 4 dedo.

#include <WiFi.h>
#include <WiFiUdp.h>
#include "secretos.h"          // RED y CLAVE de la red WiFi que crea la ESP32 (copiar secretos.h.ejemplo)

// ---------- Conexiones ----------
const int PIN_SERVO[5] = {13, 14, 27, 26, 25};   // base, hombro, codo, muñeca, dedo
const int PIN_BOTON = 33;                         // microswitch de la pinza, a tierra (se aprieta = LOW)
const int PUERTO = 4210;                          // UDP

// ---------- Medidas del brazo (iguales a la simulación) ----------
const float L1 = 0.09f, L2 = 0.09f;      // brazo y antebrazo
const float HOMBRO = 0.084f;             // altura del hombro
const float TCP = 0.064f;                // de la muñeca al centro del objeto
const float RECORRE = 0.011f;            // la pinza baja recorrida a un lado para no encimarse en el objeto
const float CUADRO = 0.020f;             // un ciclo: 20 ms
const float LIM[5][2] = {{-3.1416f, 3.1416f}, {-0.35f, 2.50f}, {-2.75f, 0.35f}, {-2.65f, 0.40f}, {-0.35f, 1.22f}};
const float CENTRO[5] = {0.f, 0.96f, -1.2217f, -1.1345f, 0.349f};   // ángulo de la junta con el servo a la mitad (1500 µs)
const float REDUCE[5] = {31.f / 15.f, 1.f, 1.f, 1.f, 1.f};           // engranes de la base: el servo gira menos que la junta
const float ZR[2] = {0.105f, 0.165f}, ZZ[2] = {0.0245f, 0.133f};    // zona de la pinza: distancia al eje y altura
const float CARGA = 0.150f;              // con la pinza cerrada no pasa de aquí: si el objeto se resbala, cae adentro
const float CERRADA = -0.2f;             // dedo por debajo de esto = está apretando algo
const float PISO = 0.030f;               // pinza más baja que esto = está en el piso
const float VMAX = 3.0f;                 // rad/s de cada junta
const float SIN_SENAL = 0.5f;            // s sin órdenes -> se queda quieta
// (*) Se calibran con el brazo real:
const float LLENO = 0.087f, ZONA = 0.0079f;              // cómo empuja el servo (para lo que cuelga)
const float PAR_G = 9.4f * 0.0980665f, PAR_M = 1.8f * 0.0980665f;   // MG996R y MG90S a 4.8 V, en N·m

// ---------- Estado ----------
WiFiUDP udp;
float orden[5];        // lo último que pidió la laptop
float salida[5];       // ángulos que se mandan a los servos (sin lo que cuelga)
float punto[3];        // dónde va la pinza ahora: giro, distancia, altura
bool modoPinza = false, llego = false, prendido = false;
uint32_t ultimo = 0;   // número de la última orden aceptada
uint32_t oido = 0, prox = 0;   // millis de la última orden y del próximo ciclo
IPAddress laptop; uint16_t puertoLaptop = 0;

// Paquete de la laptop (little endian, 25 bytes): número, modo, 5 valores.
//   modo 1 = pinza: giro, distancia, altura, (sin uso), dedo
//   modo 0 = servo por servo: un ángulo por junta (para calibrar)
//   modo 2 = centrar: todos los servos a la mitad (para montar los horns, docs/ARMADO.md)
struct __attribute__((packed)) Orden { uint32_t num; uint8_t modo; float v[5]; };
// Respuesta (36 bytes): número aceptado, avisos (bit 0 llegó, bit 1 microswitch), 5 ángulos y el punto.
struct __attribute__((packed)) Reporte { uint32_t num; uint8_t avisos; float ang[5]; float punto[3]; };

static float limita(float x, float a, float b) { return x < a ? a : (x > b ? b : x); }

// ---------- Geometría ----------
// Cinemática inversa con la pinza hacia abajo: (distancia, altura) -> hombro, codo, muñeca. false si no alcanza.
bool alcanza(float r, float z, float a[3]) {
  float h = z + TCP - HOMBRO, c = (r * r + h * h - 2 * L1 * L1) / (2 * L1 * L1);
  if (fabsf(c) > 1) return false;
  float e = -acosf(c), s = atan2f(h, r) - atan2f(L2 * sinf(e), L1 + L2 * cosf(e));
  a[0] = s; a[1] = e; a[2] = -PI / 2 - s - e; return true;
}
// Lleva (distancia, altura) a la zona permitida: más lejos, menos alto.
void recorta(float &r, float &z) {
  r = limita(r, ZR[0], ZR[1]); z = limita(z, ZZ[0], fminf(ZZ[1], sqrtf(0.177f * 0.177f - r * r) + 0.020f));
}
// Cuánto se sale el brazo de lo permitido (m); 0 = bien. Revisa puntos del brazo contra piso, pared, centro y él mismo.
static float peor;
static void ve(float x, float z, float lado) {
  float r = hypotf(fabsf(x), lado), d = fmaxf(0.011f - z, r - 0.202f);
  if (r > 0.180f) d = fmaxf(d, fminf(0.051f - z, r - 0.180f));                               // pared
  if (fabsf(x) < 0.090f) d = fmaxf(d, 0.069f - z - fmaxf(fabsf(x) - 0.064f, 0.f) * 1.9f);    // columna del centro
  if (x > -0.045f && x < 0.026f) d = fmaxf(d, 0.104f - z);                                    // servo del hombro
  peor = fmaxf(peor, d);
}
static void sig(float ox, float oz, float a, float x, float n, float &px, float &pz) { px = ox + x * cosf(a) - n * sinf(a); pz = oz + x * sinf(a) + n * cosf(a); }
float fuera(const float q[5]) {
  float a1 = q[1], a2 = q[1] + q[2], a3 = a2 + q[3], cx, cz, mx, mz, px, pz; peor = 0;
  sig(0, HOMBRO, a1, L1, 0, cx, cz); sig(cx, cz, a2, L2, 0, mx, mz);
  for (float n : {-0.0125f, 0.0125f}) { sig(0, HOMBRO, a1, 0.103f, n, px, pz); ve(px, pz, 0.02f); sig(cx, cz, a2, 0.103f, n, px, pz); ve(px, pz, 0.02f); }
  const float P[5][2] = {{0.073f, -0.009f}, {0.073f, 0.009f}, {0.050f, -0.009f}, {0.037f, 0.027f}, {0.023f, 0.027f}};
  for (auto &p : P) { sig(mx, mz, a3, p[0], p[1], px, pz); ve(px, pz, 0.035f); }
  float gs = sinf(q[4]), gc = cosf(q[4]);                                                     // dedo abierto
  for (float n : {-0.008f, 0.008f}) { sig(mx, mz, a3, 0.030f + 0.044f * gc, n, px, pz); ve(px, pz, 0.027f + 0.044f * fmaxf(gs, 0.f)); }
  const float D[3][2] = {{0.073f, -0.009f}, {0.073f, 0.009f}, {0.037f, 0.027f}};             // la pinza no se dobla contra el brazo
  for (auto &p : D) { sig(mx, mz, a3, p[0], p[1], px, pz); float c = cosf(a1), s = sinf(a1), u = px * c + (pz - HOMBRO) * s, v = -px * s + (pz - HOMBRO) * c;
    if (u > -0.02f && u < 0.11f) peor = fmaxf(peor, 0.020f - fabsf(v)); }
  return peor;
}
// Cuánto cuelga cada junta por el peso (rad): se suma para que el brazo quede donde se pidió. (*) Calibrar.
void cuelga(const float q[5], float c[5]) {
  float a1 = q[1], a2 = q[1] + q[2], a3 = a2 + q[3], g = 9.81f;
  float m = g * (0.026f * (0.0338f * cosf(a3) - 0.008f * sinf(a3)) + 0.003f * 0.050f * cosf(a3));
  float co = m + g * (0.023f * 0.0666f + 0.029f * 0.09f) * cosf(a2), h = co + g * (0.027f * 0.0617f + 0.052f * 0.09f) * cosf(a1);
  auto e = [](float t, float par) { float x = LLENO * t / par; return x + ZONA * limita(x / 0.002f, -1, 1); };
  c[0] = 0; c[1] = e(h, PAR_G); c[2] = e(co, PAR_M); c[3] = e(m, PAR_M); c[4] = 0;
}

// ---------- Pinza ----------
// Mientras el dedo no termine de abrir, sigue tratando el objeto como cargado.
bool cerrada() { return orden[4] <= CERRADA || salida[4] < orden[4] - 0.05f; }
// A dónde va la pinza: lo pedido, dentro de los límites.
void va(float &r, float &z) {
  float tope = !cerrada() ? ZR[1] : (orden[2] > PISO ? CARGA : fmaxf(punto[1], CARGA));
  r = fminf(orden[1], tope); z = orden[2]; recorta(r, z);
}
void angulos(const float p[3], float dedo, float q[5]) {
  float r = p[1], z = p[2], a[3]; recorta(r, z); alcanza(r, z, a);
  q[0] = p[0] - RECORRE / r; q[1] = a[0]; q[2] = a[1]; q[3] = a[2]; q[4] = dedo;
}
// Un paso de la pinza hacia la meta, en línea recta. Devuelve los ángulos a los que hay que ir.
void meta(float q[5]) {
  if (!modoPinza) { for (int k = 0; k < 5; k++) q[k] = orden[k]; return; }
  float r, z; va(r, z); bool jala = cerrada() && punto[1] > CARGA + 0.0005f;
  if (jala) z = fminf(z, punto[2]);                       // junto a la pared: primero lo jala hacia adentro y luego lo levanta
  float d[3] = {(jala ? punto[0] : orden[0]) - punto[0], r - punto[1], z - punto[2]};
  float k = fmaxf(fabsf(d[0]) / 2.5f, fmaxf(fabsf(d[1]) / 0.2f, fabsf(d[2]) / 0.2f)) / CUADRO, f = k > 1 ? 1 / k : 1;
  float m[5]; angulos(punto, orden[4], m); bool sigue = true;
  for (int j = 1; j < 4; j++) if (fabsf(m[j] - salida[j]) >= 0.15f) sigue = false;   // si los servos van atrás, los espera
  if (sigue) for (int i = 0; i < 3; i++) punto[i] += d[i] * f;
  angulos(punto, orden[4], q);
}
// Al pasar de servo por servo a pinza, empieza desde donde está la punta.
void entraPinza() {
  float a = salida[1], b = salida[1] + salida[2], c = b + salida[3];
  float r = L1 * cosf(a) + L2 * cosf(b) + TCP * cosf(c), z = HOMBRO + L1 * sinf(a) + L2 * sinf(b) + TCP * sinf(c); recorta(r, z);
  punto[0] = salida[0] + RECORRE / r; punto[1] = r; punto[2] = fmaxf(z, 0.07f);
}

// ---------- Servos ----------
void pulsos() {
  float c[5]; cuelga(salida, c);
  for (int k = 0; k < 5; k++) {
    float us = 1500 + (salida[k] + c[k] - CENTRO[k]) / REDUCE[k] * (2000 / PI);    // 2000 µs en 180° del servo
    us = limita(us, 500, 2500); ledcWrite(PIN_SERVO[k], (uint32_t)(us / 20000.f * 16383));
  }
}
void centra() { for (int k = 0; k < 5; k++) ledcWrite(PIN_SERVO[k], (uint32_t)(1500 / 20000.f * 16383)); }
void prende() { if (prendido) return; for (int k = 0; k < 5; k++) ledcAttach(PIN_SERVO[k], 50, 14); prendido = true; }

// ---------- Órdenes ----------
void recibe() {
  int n;
  while ((n = udp.parsePacket()) > 0) {
    Orden o; if (n != sizeof(o)) { udp.flush(); continue; }
    udp.read((uint8_t *)&o, sizeof(o));
    bool numeros = true; for (int k = 0; k < 5; k++) if (!isfinite(o.v[k])) numeros = false;
    if (!numeros || o.modo > 2 || o.num <= ultimo) continue;        // inválida o atrasada: se ignora
    ultimo = o.num; oido = millis(); laptop = udp.remoteIP(); puertoLaptop = udp.remotePort();
    if (o.modo == 2) { prende(); centra(); modoPinza = false; for (int k = 0; k < 5; k++) salida[k] = orden[k] = CENTRO[k]; continue; }
    bool pinza = o.modo == 1;
    if (pinza && !modoPinza) entraPinza();
    modoPinza = pinza; for (int k = 0; k < 5; k++) orden[k] = o.v[k];
    prende();
  }
}
void reporta() {
  if (!puertoLaptop) return;
  Reporte r{ultimo, (uint8_t)(llego | (digitalRead(PIN_BOTON) == LOW) << 1), {}, {}};
  for (int k = 0; k < 5; k++) r.ang[k] = salida[k]; for (int i = 0; i < 3; i++) r.punto[i] = punto[i];
  udp.beginPacket(laptop, puertoLaptop); udp.write((uint8_t *)&r, sizeof(r)); udp.endPacket();
}

// ---------- Ciclo ----------
void ciclo() {
  if (!prendido || millis() - oido > SIN_SENAL * 1000) return;     // sin señal: se queda quieta donde está
  float o[5], n[5]; meta(o); float m = VMAX * CUADRO;
  for (int k = 0; k < 5; k++) n[k] = salida[k] + limita(limita(o[k], LIM[k][0], LIM[k][1]) - salida[k], -m, m);
  bool pl = true;
  if (modoPinza) { float r, z; va(r, z); pl = fabsf(punto[0] - orden[0]) < 0.002f && fabsf(punto[1] - r) < 0.0005f && fabsf(punto[2] - z) < 0.0005f; }
  llego = pl; for (int k = 0; k < 4; k++) if (fabsf(o[k] - salida[k]) >= 0.01f) llego = false;
  float tope = fmaxf(fuera(salida), 0.f);
  if (fuera(n) <= tope) memcpy(salida, n, sizeof(n));
  else for (int k = 0; k < 5; k++) { float p[5]; memcpy(p, salida, sizeof(p)); p[k] = n[k]; if (fuera(p) <= tope) salida[k] = n[k]; }   // chocaría: mueve solo las juntas que puedan
  pulsos();
}

void setup() {
  Serial.begin(115200); pinMode(PIN_BOTON, INPUT_PULLUP);
  // Postura de reposo (la misma con la que empieza la simulación). Los servos no reciben pulso hasta la primera orden.
  float a[3]; alcanza(0.135f, 0.073f, a); float q[5] = {0, a[0], a[1], a[2], 0.7f};
  for (int k = 0; k < 5; k++) salida[k] = orden[k] = q[k]; punto[0] = RECORRE / 0.135f; punto[1] = 0.135f; punto[2] = 0.073f;
  WiFi.mode(WIFI_AP); WiFi.softAP(RED, CLAVE); WiFi.setTxPower(WIFI_POWER_8_5dBm);   // potencia baja: con más, el USB se reiniciaba
  udp.begin(PUERTO); prox = millis();
  Serial.printf("Red %s, IP %s, puerto %d\n", RED, WiFi.softAPIP().toString().c_str(), PUERTO);
}
void loop() {
  recibe();
  if ((int32_t)(millis() - prox) >= 0) { prox += (uint32_t)(CUADRO * 1000); ciclo(); reporta(); }
}
