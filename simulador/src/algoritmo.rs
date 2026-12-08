//! Recoge el cubo y lo deja en la meta. Solo usa lo que tendrá el brazo real:
//! lo que ve el teléfono, el microswitch de la pinza y el aviso de la ESP32 de que ya llegó.
use crate::{brazo::N, esp32::{RECORRE, ZR}};
use std::f64::consts::PI;
/// Lo que se sacó de una foto: cuándo se tomó, cubo (x, y, giro) y meta (x, y), en metros y radianes.
#[derive(Clone, Copy, Debug)] pub struct Vista { pub t: f64, pub cubo: Option<[f64; 3]>, pub meta: Option<[f64; 2]> }
#[derive(Clone, Copy)] pub struct Reporte { pub llego: bool, pub boton: bool }
#[derive(Clone, Copy, PartialEq, Debug)] #[repr(u8)]
pub enum Paso { Quieto, Mirar, Ir, Bajar, Cerrar, Subir, Llevar, Posar, Abrir, Apartar, Salir, Listo, No }
use Paso::*;
const ALTO: f64 = 0.085; const CUBO: f64 = 0.0245; const ABRE: f64 = 0.80; const CIERRA: f64 = -0.25;
#[derive(Clone)]
pub struct Algoritmo { pub paso: Paso, desde: f64, quieto: f64, pub orden: [f64; N], cubo: [f64; 2], pub meta: [f64; 2], vistas: Vec<[f64; 2]>, ultima: f64, toco: f64, pub intentos: u32, vueltas: u32, pub error: f64 }
impl Algoritmo {
    pub fn nuevo() -> Self { Algoritmo { paso: Quieto, desde: 0., quieto: 0., orden: [0.; N], cubo: [0.; 2], meta: [0.125 * (-PI / 4.).cos(), 0.125 * (-PI / 4.).sin()], vistas: vec![], ultima: 0., toco: 0., intentos: 0, vueltas: 0, error: 0. } }
    pub fn empieza(&mut self, t: f64, giro: f64) { self.intentos = 0; self.vueltas = 0; self.mira(t, giro); }
    fn va(&mut self, p: Paso, t: f64) { self.paso = p; self.desde = t; self.quieto = 0.; }
    fn mira(&mut self, t: f64, giro: f64) { self.vistas.clear(); self.orden = [envuelve(giro), 0.110, 0.120, 0., ABRE]; self.va(Mirar, t); }
    /// polar del punto; corrige el giro para que la base no pase de media vuelta
    fn polar(p: [f64; 2], extra: f64) -> (f64, f64) { let r = p[0].hypot(p[1]); let rc = r.clamp(ZR.0, ZR.1); (alcanza_giro(p[1].atan2(p[0]) + extra / rc, rc), rc) }
    /// Cada 20 ms. Devuelve giro, distancia, altura, -, dedo.
    pub fn tick(&mut self, t: f64, vista: Option<Vista>, rep: Reporte) -> [f64; N] {
        if rep.llego && t - self.desde > 0.1 { if self.quieto == 0. { self.quieto = t; } } else { self.quieto = 0.; }
        if matches!(self.paso, Ir | Bajar | Llevar | Posar | Apartar | Salir | Subir) && t - self.desde > 4. { let g = self.orden[0] + PI / 2.; self.mira(t, g); }   // algo lo frenó
        if rep.boton { self.toco = t; }
        if matches!(self.paso, Llevar | Posar) && t - self.toco > 0.2 { let g = self.orden[0] + PI / 2.; self.mira(t, g); }           // se le cayó en el camino
        let listo = |s: f64| self.quieto > 0. && t - self.quieto > s; let lleva = t - self.desde;
        match self.paso {
            Quieto | Listo => {}
            Mirar => {
                if let Some(v) = vista { if self.quieto > 0. && v.t > self.quieto + 0.1 && v.t > self.ultima {      // solo fotos con el brazo ya quieto
                    self.ultima = v.t; if let Some(m) = v.meta { self.meta = cabe(m); }
                    if let Some(c) = v.cubo { self.vistas.push([c[0], c[1]]); }
                } }
                let n = self.vistas.len();
                if n >= 3 && (n - 3..n).all(|i| dist(self.vistas[i], self.vistas[n - 1]) < 0.002) {                // tres fotos iguales: el cubo no se mueve
                    let m = |k: usize| (self.vistas[n - 3][k] + self.vistas[n - 2][k] + self.vistas[n - 1][k]) / 3.; self.cubo = [m(0), m(1)];
                    self.error = dist(self.cubo, self.meta); let r = self.cubo[0].hypot(self.cubo[1]); self.vueltas = 0;
                    if self.error < 0.006 { self.va(Listo, t); }
                    else if self.intentos >= 8 || r < ZR.0 - 0.006 || r > ZR.1 + 0.007 { self.va(No, t); }
                    else { self.intentos += 1; let (g, r) = Self::polar(self.cubo, 0.); self.orden = [g, r, ALTO, 0., if r > 0.152 { 0.55 } else { ABRE }]; self.va(Ir, t); }
                } else if lleva > 3.5 {                                                                            // el brazo puede estar tapando: se quita y vuelve a ver
                    self.vueltas += 1; if self.vueltas > 4 { self.va(No, t); } else { let g = self.orden[0] + PI / 2.; self.mira(t, g); }
                }
            }
            Ir => if listo(0.15) { self.orden[2] = CUBO; self.va(Bajar, t); },
            Bajar => if listo(0.15) { self.orden[4] = CIERRA; self.va(Cerrar, t); },
            Cerrar => if (rep.boton && lleva > 0.7) || lleva > 1.2 { self.orden[2] = ALTO; self.va(Subir, t); },
            Subir => if listo(0.2) {
                if rep.boton { let (g, r) = Self::polar(self.meta, RECORRE); self.orden = [g, r, ALTO, 0., CIERRA]; self.va(Llevar, t); }
                else { let g = self.orden[0] + PI / 2.; self.mira(t, g); }                                         // no lo agarró: vuelve a mirar
            },
            Llevar => if listo(0.2) { self.orden[2] = CUBO + 0.001; self.va(Posar, t); },
            Posar => if listo(0.15) { self.orden[4] = 0.35; self.va(Abrir, t); },
            Abrir => if lleva > 0.5 { self.orden[0] = (self.orden[0] - 0.005 / self.orden[1]).max(RECORRE / self.orden[1] - PI); self.orden[4] = ABRE; self.va(Apartar, t); },   // separa la mordaza fija antes de subir
            Apartar => if listo(0.2) { self.orden[2] = ALTO; self.va(Salir, t); },
            Salir => if listo(0.1) { let g = self.orden[0] + PI / 2.; self.mira(t, g); },
            No => { let k = (lleva / 0.35) as u32; if lleva < 0.05 { self.orden[2] = 0.110; self.vistas = vec![[self.orden[0], 0.]]; }       // dice que no con la cabeza
                let b = self.vistas.first().map_or(self.orden[0], |v| v[0]); if k < 6 { self.orden[0] = b + if k % 2 == 0 { 0.25 } else { -0.25 }; } else { self.orden[0] = b; self.paso = Quieto; } }
        }
        self.orden
    }
}
fn dist(a: [f64; 2], b: [f64; 2]) -> f64 { (a[0] - b[0]).hypot(a[1] - b[1]) }
/// El mismo giro, dicho de modo que la base (que va RECORRE a un lado) no pase de media vuelta
pub fn alcanza_giro(g: f64, r: f64) -> f64 { (g - RECORRE / r + PI).rem_euclid(2. * PI) - PI + RECORRE / r }
pub fn envuelve(g: f64) -> f64 { let mut g = (g + PI).rem_euclid(2. * PI) - PI; if g < -PI + 0.12 { g += 2. * PI; } g }
/// Lo más lejos del eje que se deja algo (m). Más afuera, un cubo girado se monta en la pared y se sale de la arena.
pub const ORILLA: f64 = 0.140;
pub fn cabe(p: [f64; 2]) -> [f64; 2] { let r = p[0].hypot(p[1]); if r > ORILLA { [p[0] * ORILLA / r, p[1] * ORILLA / r] } else { p } }
