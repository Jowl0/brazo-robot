//! Evolución: cada brazo prueba una maniobra distinta para poder agarrar un triángulo mal girado. Las mejores se mezclan y forman la siguiente generación.
use crate::{algoritmo::*, ensayo::silueta, mate::Azar, mundo::*, red::*};
/** cuántas veces se prueba cada maniobra */ pub const VECES: usize = 4;
pub struct Evo { pub gen: u32, pub brazos: usize, pub medio: [f64; GENES], ancho: [f64; GENES], pob: Vec<[f64; GENES]>, nota: Vec<f64>, faltan: usize, bien: usize, /** % que lo agarró en cada generación */ pub hist: Vec<f64>, a: Azar, lote: u64 }
impl Evo {
    pub fn nueva(brazos: usize, s: u64) -> Self { let mut e = Evo { gen: 0, brazos, medio: [0.; GENES], ancho: [0.7; GENES], pob: vec![], nota: vec![], faltan: 0, bien: 0, hist: vec![], a: Azar(s), lote: s << 20 }; e.siembra(brazos); e }
    /// Sigue desde una maniobra ya encontrada.
    pub fn desde(&mut self, m: [f64; GENES], brazos: usize) { self.medio = m; self.ancho = [0.22; GENES]; self.gen = 0; self.siembra(brazos); }
    fn siembra(&mut self, brazos: usize) {
        let n = brazos.div_ceil(VECES); self.gen += 1; self.lote += 1; self.nota = vec![0.; n]; self.faltan = brazos; self.bien = 0;
        self.pob = (0..n).map(|_| std::array::from_fn(|k| { let z = (-2. * self.a.u().max(1e-9).ln()).sqrt() * (6.2832 * self.a.u()).cos(); (self.medio[k] + self.ancho[k] * z).clamp(-1.3, 1.3) })).collect();
    }
    pub fn genes(&self, brazo: usize) -> [f64; GENES] { self.pob[brazo / VECES] }
    pub fn lote(&self) -> u64 { self.lote }
    /// Nota de un brazo. Cuando acaban todos, nace la siguiente generación.
    pub fn anota(&mut self, brazo: usize, nota: f64, brazos: usize) {
        self.nota[brazo / VECES] += nota; self.bien += (nota > 0.) as usize; self.faltan -= 1; if self.faltan > 0 { return; }
        self.hist.push(100. * self.bien as f64 / brazos as f64); let mut o: Vec<usize> = (0..self.pob.len()).collect(); o.sort_by(|a, b| self.nota[*b].total_cmp(&self.nota[*a])); let m = (o.len() / 4).max(2).min(o.len());
        for k in 0..GENES { let x: Vec<f64> = o[..m].iter().map(|i| self.pob[*i][k]).collect(); let p = x.iter().sum::<f64>() / m as f64; let s = (x.iter().map(|x| (x - p).powi(2)).sum::<f64>() / m as f64).sqrt(); self.medio[k] += 0.7 * (p - self.medio[k]); self.ancho[k] = (0.4 * self.ancho[k] + 0.6 * s).max(0.06); }
        self.siembra(brazos);
    }
}
/// Un brazo con su triángulo, siempre puesto en un giro en el que la pinza resbala.
pub struct Prueba<'a> { pub m: Mundo<'a>, f: [f64; 5], cola: Vec<(Vista, [f64; 5])>, tv: f64, t0: f64, /** vale 0 si no pudo */ pub fin: Option<f64> }
impl<'a> Prueba<'a> {
    pub fn nueva(mo: &'a Modelo, f: [f64; 5], r: &std::sync::Arc<Redes>, s: u64) -> Self { let mut m = Mundo::nuevo(mo, s); m.c.ia.redes = Some(r.clone()); Prueba { m, f, cola: vec![], tv: 0., t0: 0., fin: Some(0.) } }
    pub fn empieza(&mut self, g: Option<[f64; GENES]>) {
        let q0 = self.m.q()[0]; let a = &mut self.m.c.azar; let az = q0 + 0.7 + a.u() * 4.88; let (r, ap, j) = (0.110 + 0.050 * a.u(), MALO.0 + 4. + (MALO.1 - MALO.0 - 8.) * a.u(), 3. * a.u());
        self.m.pon_cubo(r, az, 0.026, az + ap.to_radians()); self.m.c.eng.juego = [j.to_radians(); 5]; let t = self.m.c.t; self.cola.clear(); self.m.c.vista = None; self.m.c.ia.forma = None; self.m.c.ia.empieza(t, q0); self.m.c.ia.truco = g; self.t0 = t; self.fin = None;
    }
    pub fn cuadro(&mut self) {                                       // 20 ms
        self.m.c.boton = self.m.boton(); self.m.pasos(20); let (t, c) = (self.m.c.t, self.m.cubo());
        if t - self.tv > 0.12 { self.tv = t; let q = self.m.q(); let g = (2. * (q[8] * q[11] + q[9] * q[10])).atan2(1. - 2. * (q[10] * q[10] + q[11] * q[11])); let d = (q[0] - c[1].atan2(c[0]) + 9.4248).rem_euclid(6.2832) - 3.1416; let a = &mut self.m.c.azar; let mut e = || (a.u() + a.u() - 1.) * 0.0015;
            let f = silueta(self.f, g, &mut e); self.cola.push((Vista { t, cubo: (d.abs() > 0.45 && c[2] < 0.03).then(|| [c[0] + e(), c[1] + e(), 0.]), meta: None }, f)); }
        while self.cola.first().is_some_and(|v| t - v.0.t > 0.1) { let (v, f) = self.cola.remove(0); if v.cubo.is_some() { self.m.c.ia.forma = Some(f); } self.m.c.vista = Some(v); }
        if self.fin.is_some() { return; } let i = &self.m.c.ia; let d = t - self.t0;
        if i.paso == Paso::Llevar && i.intentos == 1 { self.fin = Some(1. - d / 40.); } else if i.intentos > 1 || d > 13. || c[0].hypot(c[1]) > 0.188 || matches!(i.paso, Paso::No | Paso::Quieto) { self.fin = Some(0.); }
    }
}
/// Lista de objetos: archivo y forma.
pub fn objetos(f: &str) -> Vec<(Modelo, [f64; 5])> { std::fs::read_to_string(f).unwrap().lines().map(|x| { let v: Vec<&str> = x.split(' ').collect(); let n = |i: usize| v[i].parse().unwrap(); (Modelo::lee(v[0]), [n(1), n(2), n(3), n(4), n(5)]) }).collect() }
