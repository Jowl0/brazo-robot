//! Laptop -> WiFi -> ESP32 -> servos. Recibe cómo está el brazo y devuelve la fuerza de cada servo.
use crate::{algoritmo::*, brazo::*, esp32::*, mate::*, red::Piloto, servo::*};
pub const DT: f64 = 0.001;
const FUENTE: f64 = 4.3;                                         // amperes que da el regulador con la fuente de 12 V 2 A
#[derive(Clone)]
pub struct Control { pub t: f64, pub esp: Esp32, pub eng: Engrane, pub wifi: Wifi, pub azar: Azar, pub pinza: bool, pub orden: [f64; N], prox: f64, pub amp: f64, pub volts: f64, pub algo: Algoritmo, pub ia: Piloto, pub vista: Option<Vista>, pub boton: bool, prox_a: f64 }
/// postura inicial
pub fn inicio() -> [f64; N] { let a = alcanza(0.135, 0.073).unwrap(); [0., a[0], a[1], a[2], 0.7] }
impl Control {
    pub fn nuevo(semilla: u64) -> Self { let q = inicio(); Control { t: 0., esp: Esp32::nueva(q), eng: Engrane::nuevo(q), wifi: Wifi { retraso: 0.008, perdida: 0.01 }, azar: Azar(semilla), pinza: false, orden: q, prox: 0., amp: 0., volts: 5., algo: Algoritmo::nuevo(), ia: Piloto::nuevo(semilla), vista: None, boton: false, prox_a: 0. } }
    pub fn paso(&mut self, q: &[f64], v: &[f64]) -> [f64; N] {
        self.t += DT;
        if self.t >= self.prox_a { self.prox_a += 0.02; if self.ia.activo { self.pinza = true; self.orden = self.ia.tick(self.t, self.vista, &self.esp, self.boton); } else if self.algo.paso != Paso::Quieto { self.pinza = true; let r = Reporte { llego: self.esp.llego, boton: self.boton }; self.orden = self.algo.tick(self.t, self.vista, r); } }
        if self.t >= self.prox { self.prox += 0.02; if self.orden.iter().all(|x| x.is_finite()) { self.esp.manda(self.t, self.pinza, self.orden, &self.wifi, &mut self.azar); } }      // una orden inválida nunca sale hacia el brazo
        self.esp.paso(self.t);
        let mut tau = [0.; N]; let mut amp = 0.;
        for k in 0..N { let (a, i) = TIPOS[k].par(self.esp.pulso[k] - self.eng.ang[k], self.eng.vel(k), self.volts); tau[k] = self.eng.paso(k, a, q[k], v[k], DT); amp += i; }
        self.amp = amp; let vs = 5. * (FUENTE / amp).min(1.); self.volts += (vs - self.volts) * 0.05;      // si piden de más, baja el voltaje
        tau
    }
}
