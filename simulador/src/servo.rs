//! Servo con motor, engranes y control interno. Los valores marcados (*) se miden con los servos reales.
pub struct Tipo { pub par: f64, pub vel: f64, pub inercia: f64, pub amp: f64, pub reduce: f64 }
const K: f64 = 0.0980665; // kg·cm -> N·m
/// par a 4.8 V, velocidad sin carga a 4.8 V, inercia del motor vista a la salida (*), corriente máxima, engrane externo
pub const G: Tipo = Tipo { par: 9.4 * K, vel: 1.0472 / 0.17, inercia: 0.006, amp: 2.5, reduce: 1. };
pub const M: Tipo = Tipo { par: 1.8 * K, vel: 1.0472 / 0.10, inercia: 0.0005, amp: 0.7, reduce: 1. };
pub const BASE: Tipo = Tipo { reduce: 31. / 15., ..G };
pub const TIPOS: [&Tipo; 5] = [&BASE, &G, &M, &M, &M];
pub const ZONA: f64 = 0.0079;       // zona muerta: 5 µs de pulso = 0.45°
pub const LLENO: f64 = 0.087;           // (*) error con el que empuja al máximo: 5°
// 90 % de la inercia y la fricción va en el motor (aquí) y 10 % en la junta (modelo.py).
impl Tipo {
    /// error y velocidad de la junta -> (par en la junta, corriente)
    pub fn par(&self, error: f64, v: f64, volts: f64) -> (f64, f64) {
        let (e, w, kv) = (error / self.reduce, v / self.reduce, volts / 4.8);
        let e = if e.abs() < ZONA { 0. } else { e - ZONA * e.signum() };
        let td = if self.inercia > 0.002 { 0.032 } else { 0.026 };          // (*) amortiguación del control
        let u = if e == 0. && w.abs() < 0.02 { 0. } else { ((e - td * w) / LLENO).clamp(-1., 1.) };
        let x = u - w / (self.vel * kv);
        (self.par * kv * x / self.reduce, 0.01 + self.amp * kv * (u * x).max(0.))
    }
}
/// El motor de cada servo, unido a su junta por engranes con juego.
#[derive(Clone)]
pub struct Engrane { pub ang: [f64; 5], vel: [f64; 5], /** (*) juego total de cada junta, en radianes */ pub juego: [f64; 5] }
const INERCIA: [f64; 5] = [0.0012643, 0.0054, 0.00045, 0.00045, 0.00045]; const ROCE: [f64; 5] = [0.02408, 0.04978, 0.00953, 0.00953, 0.00953];
const DURO: [f64; 5] = [150., 150., 30., 15., 15.]; const FRENO: [f64; 5] = [0.2, 0.2, 0.03, 0.02, 0.02];       // (*) qué tanto ceden los engranes
impl Engrane {
    pub fn nuevo(q: [f64; 5]) -> Self { Engrane { ang: q, vel: [0.; 5], juego: [1.5f64.to_radians(); 5] } }
    pub fn vel(&self, k: usize) -> f64 { self.vel[k] }
    /// fuerza del motor -> fuerza que llega a la junta
    pub fn paso(&mut self, k: usize, par: f64, q: f64, v: f64, dt: f64) -> f64 {
        let (d, h) = (self.ang[k] - q, self.juego[k] / 2.); let e = if d.abs() <= h { 0. } else { d - h * d.signum() };
        let f = if e == 0. { 0. } else { let f = DURO[k] * e + FRENO[k] * (self.vel[k] - v); if f * e < 0. { 0. } else { f } };       // los dientes empujan, no jalan
        let w = self.vel[k] + (par - f) / INERCIA[k] * dt; let r = ROCE[k] / INERCIA[k] * dt; self.vel[k] = if w.abs() < r { 0. } else { w - r * w.signum() };
        self.ang[k] += self.vel[k] * dt; f
    }
}
