//! La laptop manda órdenes por WiFi; la ESP32 las recibe, las limita y mueve los servos cada 20 ms.
use crate::{brazo::*, mate::Azar};
pub const RECORRE: f64 = 0.011;                                 // la pinza baja a un lado para no encimarse en el cubo
pub const CUADRO: f64 = 0.020;                                  // periodo del pulso del servo
/// límites de cada junta en radianes: base, hombro, codo, muñeca, dedo
pub const LIM: [(f64, f64); N] = [(-3.1416, 3.1416), (-0.35, 2.50), (-2.75, 0.35), (-2.65, 0.40), (-0.35, 1.22)];
const CENTRO: [f64; N] = [0., 0.96, -1.2217, -1.1345, 0.349];   // ángulo con el servo a la mitad (docs/ARMADO.md)
#[derive(Clone, Copy, Default)]
struct Paquete { llega: f64, sale: f64, num: u32, pinza: bool, orden: [f64; N] }
/// Zona de la pinza (m): distancia al centro y altura del centro del objeto.
pub const ZR: (f64, f64) = (0.105, 0.165); pub const ZZ: (f64, f64) = (0.0245, 0.133);
/// Con la pinza cerrada no se aleja más que esto del eje (m): si el objeto se resbala, cae adentro de la arena.
pub const CARGA: f64 = 0.150; const CERRADA: f64 = -0.2; const PISO: f64 = 0.030;
pub fn recorta(r: f64, z: f64) -> (f64, f64) {
    let r = r.clamp(ZR.0, ZR.1); (r, z.clamp(ZZ.0, ZZ.1.min((0.177f64 * 0.177 - r * r).sqrt() + 0.020)))   // más lejos, menos alto
}
/// Cuánto cuelga cada junta por el peso (rad). Se suma a la orden para que el brazo quede donde se pidió. (*) Se calibra con el brazo real.
pub fn cuelga(q: &[f64; N]) -> [f64; N] {
    let (a1, a2) = (q[1], q[1] + q[2]); let a3 = a2 + q[3]; let g = 9.81;
    let m = g * (0.026 * (0.0338 * a3.cos() - 0.008 * a3.sin()) + 0.003 * 0.050 * a3.cos());
    let c = m + g * (0.023 * 0.0666 + 0.029 * 0.09) * a2.cos(); let h = c + g * (0.027 * 0.0617 + 0.052 * 0.09) * a1.cos();
    let e = |t: f64, par: f64| { let x = crate::servo::LLENO * t / par; x + crate::servo::ZONA * (x / 0.002).clamp(-1., 1.) };
    [0., e(h, crate::servo::G.par), e(c, crate::servo::M.par), e(m, crate::servo::M.par), 0.]
}
/// Cuánto se sale el brazo de lo permitido (m); 0 = bien. Vale para cualquier postura.
pub fn fuera(q: &[f64; N]) -> f64 {
    let (a1, a2) = (q[1], q[1] + q[2]); let a3 = a2 + q[3]; let mut peor = 0f64;
    let sig = |o: (f64, f64), a: f64, x: f64, n: f64| (o.0 + x * a.cos() - n * a.sin(), o.1 + x * a.sin() + n * a.cos());
    let codo = sig((0., 0.084), a1, 0.09, 0.); let mun = sig(codo, a2, 0.09, 0.);
    let mut ve = |p: (f64, f64), lado: f64| {
        let r = p.0.abs().hypot(lado); let z = p.1; let mut d = (0.011 - z).max(r - 0.202);
        if r > 0.180 { d = d.max((0.051 - z).min(r - 0.180)); }                                  // pared
        if p.0.abs() < 0.090 { d = d.max(0.066 + 0.003 - z - ((p.0.abs() - 0.064).max(0.) * 1.9)); }  // centro
        if p.0 > -0.045 && p.0 < 0.026 { d = d.max(0.104 - z); }                                  // servo del hombro
        peor = peor.max(d);
    };
    for n in [-0.0125, 0.0125] { ve(sig((0., 0.084), a1, 0.103, n), 0.02); ve(sig(codo, a2, 0.103, n), 0.02); }
    for (x, n) in [(0.073, -0.009), (0.073, 0.009), (0.050, -0.009), (0.037, 0.027), (0.023, 0.027)] { ve(sig(mun, a3, x, n), 0.035); }
    let (gs, gc) = q[4].sin_cos(); for n in [-0.008, 0.008] { ve(sig(mun, a3, 0.030 + 0.044 * gc, n), 0.027 + 0.044 * gs.max(0.)); }   // dedo abierto
    // la pinza no se dobla contra el brazo
    for (x, n) in [(0.073, -0.009), (0.073, 0.009), (0.037, 0.027)] { let p = sig(mun, a3, x, n);
        let (c, s) = (a1.cos(), a1.sin()); let (u, v) = (p.0 * c + (p.1 - 0.084) * s, -p.0 * s + (p.1 - 0.084) * c); if u > -0.02 && u < 0.11 { peor = peor.max(0.020 - v.abs()); } }
    peor
}
#[derive(Clone)]
pub struct Wifi { pub retraso: f64, pub perdida: f64 }          // retraso medio (s) y fracción perdida
#[derive(Clone)]
pub struct Esp32 {
    cola: Vec<Paquete>, num: u32, ultimo: u32, pub orden: [f64; N], pub salida: [f64; N], pub pulso: [f64; N], pinza: bool, pub punto: [f64; 3], pub llego: bool,
    prox: f64, oido: f64, pub latencia: f64, pub vmax: f64, pub sin_senal: bool, pub recibidos: u32, pub perdidos: u32,
}
impl Esp32 {
    pub fn nueva(q: [f64; N]) -> Self {
        Esp32 { cola: Vec::with_capacity(32), num: 0, ultimo: 0, orden: q, salida: q, pulso: q, pinza: false, punto: [0., 0.135, 0.073], llego: false, prox: 0., oido: 0., latencia: 0., vmax: 3.0, sin_senal: false, recibidos: 0, perdidos: 0 }
    }
    /// La laptop manda un paquete. El retraso tiene una parte fija, variación y a veces un tirón.
    pub fn manda(&mut self, t: f64, pinza: bool, orden: [f64; N], w: &Wifi, a: &mut Azar) {
        self.num += 1;
        if a.u() < w.perdida || self.cola.len() >= 64 { self.perdidos += 1; return; }
        let mut d = w.retraso * 0.5 + a.exp(w.retraso * 0.5);
        if a.u() < 0.01 { d += w.retraso * 8. * a.u(); }
        self.cola.push(Paquete { llega: t + d, sale: t, num: self.num, pinza, orden });
    }
    fn entra(&mut self, pinza: bool, orden: [f64; N]) {
        if pinza && !self.pinza {                                 // viene de servo por servo: empieza desde donde está la punta
            let s = self.salida; let (a, b) = (s[1], s[1] + s[2]); let c = b + s[3];
            let (r, z) = recorta(0.09 * a.cos() + 0.09 * b.cos() + 0.064 * c.cos(), 0.084 + 0.09 * a.sin() + 0.09 * b.sin() + 0.064 * c.sin());
            self.punto = [s[0] + RECORRE / r, r, z.max(0.07)];
        }
        self.pinza = pinza; self.orden = orden;
    }
    /// Cerrada o abriéndose: mientras el dedo no termine de abrir, sigue tratando el objeto como cargado.
    fn cerrada(&self) -> bool { self.orden[4] <= CERRADA || self.salida[4] < self.orden[4] - 0.05 }
    /// A dónde va la pinza: lo que se pidió, dentro de los límites.
    fn va(&self) -> (f64, f64) {
        let o = self.orden; let tope = if !self.cerrada() { ZR.1 } else if o[2] > PISO { CARGA } else { self.punto[1].max(CARGA) }; recorta(o[1].min(tope), o[2])
    }
    /// Punto de la pinza -> ángulos. Se mueve en línea recta, así no baja al piso a medio camino.
    fn meta(&mut self) -> [f64; N] {
        if !self.pinza { return self.orden; }
        let o = self.orden; let (r, mut z) = self.va(); if self.cerrada() && self.punto[1] > CARGA + 0.0005 { z = z.min(self.punto[2]); }      // junto a la pared: primero lo jala hacia adentro y luego lo levanta
        let gira = if self.cerrada() && self.punto[1] > CARGA + 0.0005 { self.punto[0] } else { o[0] }; let d = [gira - self.punto[0], r - self.punto[1], z - self.punto[2]];
        let k = (d[0].abs() / 2.5).max(d[1].abs() / 0.2).max(d[2].abs() / 0.2) / CUADRO; let f = if k > 1. { 1. / k } else { 1. };
        let ang = |p: &[f64; 3]| { let (r, z) = recorta(p[1], p[2]); let a = alcanza(r, z).unwrap(); [p[0] - RECORRE / r, a[0], a[1], a[2], o[4]] };
        let m = ang(&self.punto); if (1..4).all(|k| (m[k] - self.salida[k]).abs() < 0.15) { for i in 0..3 { self.punto[i] += d[i] * f; } }
        ang(&self.punto)
    }
    pub fn paso(&mut self, t: f64) {
        let mut i = 0;
        while i < self.cola.len() {
            if self.cola[i].llega > t { i += 1; continue; }
            let p = self.cola.swap_remove(i); self.recibidos += 1;
            if p.num > self.ultimo { self.ultimo = p.num; self.entra(p.pinza, p.orden); self.oido = t; self.latencia += 0.1 * (t - p.sale - self.latencia); }  // los atrasados se ignoran
        }
        if t < self.prox { return; }
        self.prox += CUADRO; self.sin_senal = t - self.oido > 0.5;
        if !self.sin_senal {                                      // sin señal se queda quieta donde está
            let (o, m, s) = (self.meta(), self.vmax * CUADRO, self.salida); let mut n = s;
            for k in 0..N { n[k] += (o[k].clamp(LIM[k].0, LIM[k].1) - s[k]).clamp(-m, m); }
            let pl = !self.pinza || { let (r, z) = self.va(); (self.punto[0] - self.orden[0]).abs() < 0.002 && (self.punto[1] - r).abs() < 0.0005 && (self.punto[2] - z).abs() < 0.0005 };
            self.llego = pl && (0..4).all(|k| (o[k] - s[k]).abs() < 0.01);        // se lo avisa a la laptop
            let tope = fuera(&s).max(0.);
            if fuera(&n) <= tope { self.salida = n; } else {      // chocaría: mueve solo las juntas que puedan
                for k in 0..N { let mut p = self.salida; p[k] = n[k]; if fuera(&p) <= tope { self.salida = p; } }
            }
        }
        let peso = cuelga(&self.salida);
        for k in 0..N {
            let red = if k == 0 { 31. / 15. } else { 1. }; let us = 2000. / 3.14159265;                  // 2000 µs en 180°
            self.pulso[k] = (((self.salida[k] + peso[k] - CENTRO[k]) / red * us).round() / us) * red + CENTRO[k];
        }
    }
}
