//! Modo IA: 50 veces por segundo una red decide a dónde ir, a qué altura y qué hace la pinza; otras dos corrigen milímetros.
//! Solo usa lo que tendrá el brazo real: fotos del teléfono, microswitch y lo que reporta la ESP32.
use crate::{algoritmo::{alcanza_giro, cabe, envuelve, Paso, Vista}, brazo::N, esp32::{Esp32, RECORRE, ZR}, mate::Azar};
use std::{f64::consts::PI, sync::Arc};
pub const OBS: usize = 23; pub const CTX: usize = 10; pub const GENES: usize = 5;
/** lo que encontró la evolución (bin/evoluciona): baja a un lado con la pinza casi cerrada y lo barre para girarlo */ pub const TRUCO: [f64; GENES] = [-1.00, -0.54, 1.03, -0.27, -0.70];
/** giros del triángulo en los que la pinza resbala, en grados */ pub const MALO: (f64, f64) = (38., 84.);
/** lo que da un triángulo de 18 mm */ const PUNTA: f64 = 5.8e-7;
const ALTO: [f64; 3] = [0.0245, 0.085, 0.120];
/// Red de capas densas (ReLU). Archivo: capas, tamaños y pesos en f32.
#[derive(Clone, Default)] pub struct Mlp { tam: Vec<usize>, p: Vec<f32> }
impl Mlp {
    fn lee(b: &[u8], i: &mut usize) -> Self {
        let mut u = || { *i += 4; u32::from_le_bytes(b[*i - 4..*i].try_into().unwrap()) }; let n = u() as usize; let tam: Vec<usize> = (0..n).map(|_| u() as usize).collect();
        let k = tam.windows(2).map(|w| w[1] * (w[0] + 1)).sum(); Mlp { p: (0..k).map(|_| f32::from_bits(u())).collect(), tam }
    }
    pub fn usa(&self, x: &[f32]) -> Vec<f32> {
        let mut x = x.to_vec(); let mut o = 0;
        for (k, w) in self.tam.windows(2).enumerate() { let (a, b) = (w[0], w[1]); let (p, s) = (&self.p[o..], &self.p[o + a * b..]);
            x = (0..b).map(|j| { let y = p[j * a..(j + 1) * a].iter().zip(&x).map(|(p, x)| p * x).sum::<f32>() + s[j]; if k + 2 < self.tam.len() { y.max(0.) } else { y } }).collect(); o += b * (a + 1); }
        x
    }
}
#[derive(Clone, Default)] pub struct Redes { pub decide: Mlp, /** mm al tomar el cubo */ pub toma: Mlp, /** mm al dejarlo */ pub deja: Mlp }
impl Redes { pub fn lee(b: &[u8]) -> Self { let mut i = 0; Redes { decide: Mlp::lee(b, &mut i), toma: Mlp::lee(b, &mut i), deja: Mlp::lee(b, &mut i) } } }
/// Un intento, para aprender de él: 0 = tomar, 1 = dejar; qué se sabía; corrección usada (m); resultado.
#[derive(Clone)] pub struct Intento { pub tipo: u8, pub ctx: [f32; CTX], pub c: [f64; 2], pub r: [f64; 2] }
#[derive(Clone)]
pub struct Piloto {
    pub activo: bool, pub paso: Paso, pub orden: [f64; N], pub meta: [f64; 2], pub intentos: u32, pub error: f64, pub redes: Option<Arc<Redes>>,
    /** milímetros al azar para aprender */ pub explora: f64, pub azar: Azar, pub notas: Vec<Intento>, pub guarda: bool, pub datos: Vec<([f32; OBS], [u8; 3])>, /** quién decide: la red o las reglas que imita */ pub maestro: bool,
    /** maniobra para girar un triángulo mal puesto (la encontró la evolución) */ pub truco: Option<[f64; GENES]>, pub trucos: u32, va: usize, c0: [f64; 3],
    vistas: Vec<[f64; 3]>, ultima: f64, sucio: f64, /** etapa 2: qué tan ancho se ve el objeto (xx, yy, xy en m²) y hacia dónde apunta (m³) */ pub forma: Option<[f64; 5]>, pub cubo: Option<[f64; 3]>, visto: f64, pedido: [f64; 2], donde: usize, alto: usize, dedo: usize, td: f64, tc: f64, toco: f64, quieto: f64, err: [f64; 2], nerr: f64, uso: [f64; 2], /** cómo estaba girado al tomarlo: de eso depende cómo queda en la pinza */ giro: [f32; 4], pend: [Option<Intento>; 2], no: f64,
}
fn dist(a: [f64; 2], b: [f64; 2]) -> f64 { (a[0] - b[0]).hypot(a[1] - b[1]) }
impl Piloto {
    pub fn nuevo(s: u64) -> Self { Piloto { activo: false, paso: Paso::Quieto, orden: [0.; N], meta: [0.125 * (-PI / 4.).cos(), 0.125 * (-PI / 4.).sin()], intentos: 0, error: 0., redes: None, explora: 0., azar: Azar(s ^ 77), notas: vec![], guarda: false, datos: vec![], maestro: false,
        truco: None, trucos: 0, va: 0, c0: [0.; 3], vistas: vec![], ultima: 0., sucio: 0., forma: None, cubo: None, visto: 0., pedido: [9.; 2], donde: 3, alto: 2, dedo: 2, td: 0., tc: 0., toco: -9., quieto: 0., err: [0.; 2], nerr: 0., uso: [0.; 2], giro: [0.; 4], pend: [None, None], no: 0. } }
    pub fn empieza(&mut self, t: f64, giro: f64) { self.activo = true; self.paso = Paso::Mirar; self.intentos = 0; self.vistas.clear(); self.cubo = None; self.sucio = t; self.orden = [envuelve(giro), 0.110, ALTO[2], 0., 0.8]; self.trucos = 0; self.va = 0; self.donde = 3; self.alto = 2; self.dedo = 2; self.td = t; self.tc = t; self.quieto = 0.; self.pend = [None, None]; }
    fn mira(&mut self, t: f64, v: Option<Vista>, p: &[f64; 3]) {
        if self.dedo < 2 || p[2] < 0.05 { self.sucio = t; if self.dedo < 2 && p[2] > 0.05 { self.cubo = None; } if self.dedo == 1 { self.cubo = None; } self.vistas.clear(); }
        let Some(v) = v else { return }; if v.t <= self.sucio + 0.1 || v.t <= self.ultima { return; } self.ultima = v.t; if let Some(m) = v.meta { self.meta = cabe(m); }
        let Some(c) = v.cubo else { return }; self.vistas.push(c); let n = self.vistas.len(); if n < 3 { return; }
        let u = &self.vistas[n - 3..]; if u.iter().any(|a| dist([a[0], a[1]], [u[2][0], u[2][1]]) > 0.0025) { return; }
        let m = |k: usize| (u[0][k] + u[1][k] + u[2][k]) / 3.; let g = u.iter().map(|a| (4. * a[2]).sin()).sum::<f64>().atan2(u.iter().map(|a| (4. * a[2]).cos()).sum()) / 4.;
        let c = [m(0), m(1), g]; self.cubo = Some(c); self.error = dist([c[0], c[1]], self.meta); self.visto = t; if n > 8 { self.vistas.remove(0); }
        if let Some(mut i) = self.pend[1].take() {                                    // así quedó lo que se dejó: de ahí se corrige
            let a = self.meta[1].atan2(self.meta[0]); let d = [c[0] - self.meta[0], c[1] - self.meta[1]]; i.r = [-d[0] * a.sin() + d[1] * a.cos(), d[0] * a.cos() + d[1] * a.sin()];
            if i.r[0].hypot(i.r[1]) < 0.025 { self.err = [i.r[0] - i.c[0], i.r[1] - i.c[1]]; self.nerr = 1.; } if self.guarda { self.notas.push(i); }
        }
    }
    fn ve(&self, t: f64, llego: bool, p: &[f64; 3]) -> [f32; OBS] {
        let mut x = [0f32; OBS]; let m = self.cubo.is_some(); let c = self.cubo.map_or([0.; 2], |c| [c[0], c[1]]);
        x[0] = m as u8 as f32; x[1] = if m { (self.error / 0.02).min(1.) as f32 } else { 0. }; x[2] = if m { (dist(c, self.pedido) / 0.02).min(1.) as f32 } else { 0. };
        x[3 + self.alto] = 1.; x[6 + self.dedo] = 1.; x[9 + self.donde] = 1.; x[14] = ((t - self.toco) / 0.5).min(1.) as f32; let q = if self.quieto > 0. { t - self.quieto } else { 0. };
        x[15] = (q / 0.5).min(1.) as f32; x[16] = ((t - self.td) / 2.).min(1.) as f32; x[17] = ((t - self.tc) / 4.).min(1.) as f32; x[18] = (p[2] / 0.1) as f32; x[19] = llego as u8 as f32;
        x[20] = (self.error < 0.006) as u8 as f32 * x[0]; x[21] = (t - self.toco < 0.2) as u8 as f32; x[22] = (dist(c, self.pedido) > 0.004) as u8 as f32 * x[0]; x
    }
    /// Lo que la red aprende a imitar. Devuelve dónde (0 sigue, 1 cubo, 2 meta, 3 busca, 4 se aparta), altura y pinza.
    fn maestro(x: &[f32; OBS]) -> [u8; 3] {
        let uno = |a: usize, n: usize| (0..n).find(|i| x[a + i] > 0.5).unwrap_or(0); let (m, a, k, w) = (x[0] > 0.5, uno(3, 3), uno(6, 3), uno(9, 5)); let (tiene, q, td, tc) = (x[21] > 0.5, x[15] * 0.5, x[16] * 2., x[17] * 4.);
        let (a8, k8) = (a as u8, k as u8);
        match (k, a) {
            (0, 0) if m => if (x[14] < 0.05 && td > 0.7) || td > 1.2 { [0, 1, 0] } else { [0, a8, k8] },
            (0, 0) => if q > 0.15 || !tiene { [0, 0, 1] } else { [0, a8, k8] },
            (0, _) => if w == 2 { if !tiene { [3, 2, 2] } else if q > 0.2 { [0, 0, 0] } else { [0, a8, k8] } } else if q > 0.2 { if tiene { [2, 1, 0] } else { [3, 2, 2] } } else { [0, a8, k8] },
            (1, _) => if td > 0.5 { [4, 0, 2] } else { [0, a8, k8] },
            (_, 0) => if m && w == 1 { if q > 0.15 { [0, 0, 0] } else { [0, a8, k8] } } else if q > 0.2 { [0, 1, 2] } else { [0, a8, k8] },
            _ if m => if x[20] > 0.5 { [0, a8, k8] } else if w != 1 || x[22] > 0.5 { [1, 1, 2] } else if q > 0.15 { [0, 0, 2] } else { [0, a8, k8] },
            (_, 1) => if q > 0.1 { [3, 2, 2] } else { [0, a8, k8] },
            _ => if tc > 2.5 { [3, 2, 2] } else { [0, a8, k8] },
        }
    }
    fn corrige(&mut self, tipo: usize, p: [f64; 2], giro: f64) -> [f64; 2] {
        let az = p[1].atan2(p[0]); let lado = if envuelve(az) > giro { 1. } else { -1. }; let rel = self.cubo.map_or(0., |c| c[2]) - az;
        let x = [((p[0].hypot(p[1]) - 0.135) / 0.03) as f32, lado as f32, (4. * rel).cos() as f32, (4. * rel).sin() as f32, (self.err[0] / 0.005) as f32, (self.err[1] / 0.005) as f32, self.nerr as f32, (az / PI) as f32, 0., 0.];
        let x = if tipo == 1 { let mut x = x; x[2] = (self.uso[0] / 0.005) as f32; x[3] = (self.uso[1] / 0.005) as f32; x[6] = self.giro[0]; x[7] = self.giro[1]; x[8] = self.giro[2]; x[9] = self.giro[3]; x } else { x };
        let mut x = x; if tipo == 0 { self.giro = [x[2], x[3], 0., 0.]; }
        if let (0, Some(f)) = (tipo, self.forma) { let (s, k) = az.sin_cos(); let n = |v: f64| ((v.max(0.).sqrt() - 0.0075) / 0.002) as f32; let (tt, rr, tr) = (f[0] * s * s + f[1] * k * k - 2. * f[2] * s * k, f[0] * k * k + f[1] * s * s + 2. * f[2] * s * k, (f[1] - f[0]) * s * k + f[2] * (k * k - s * s));
            x[7] = n(tt); x[2] = n(rr); x[3] = (tr / 2e-5) as f32; let (s, k) = (3. * az).sin_cos(); x[8] = ((f[3] * k + f[4] * s) / PUNTA) as f32; x[9] = ((f[4] * k - f[3] * s) / PUNTA) as f32; self.giro = [x[7], x[3], x[8], x[9]]; }
        let mut c = [0.; 2]; if let Some(r) = &self.redes { let m = if tipo == 0 { &r.toma } else { &r.deja }; if m.p.len() > 0 { let y = m.usa(&x); c = [(y[0] as f64 * 0.005).clamp(-0.009, 0.009), (y[1] as f64 * 0.005).clamp(-0.009, 0.009)]; } }
        for k in 0..2 { c[k] += (self.azar.u() * 2. - 1.) * self.explora * if tipo == 0 { 1. } else { 0.3 }; } self.pend[tipo] = Some(Intento { tipo: tipo as u8, ctx: x, c, r: [0.; 2] }); if tipo == 0 { self.uso = c; } c
    }
    /// Hacia dónde apunta un triángulo, en grados (0 a 120), visto desde la base. Nada si el objeto no es puntiagudo.
    fn apunta(&self) -> Option<f64> { let (c, f) = (self.cubo?, self.forma?); if f[3].hypot(f[4]) < 0.55 * PUNTA { return None; } Some((f[4].atan2(f[3]) - 3. * c[1].atan2(c[0])).rem_euclid(2. * PI).to_degrees() / 3.) }
    /// Baja a un lado del triángulo, lo empuja y se levanta. Genes: de dónde a dónde (lado, hacia afuera) y qué tan abierta va la pinza.
    fn acomoda(&mut self, t: f64) -> bool {
        let Some(g) = self.truco else { return false };
        if self.va == 0 { if self.dedo < 2 || self.alto == 0 || self.trucos >= 3 || self.error < 0.006 || !self.apunta().is_some_and(|a| (MALO.0..MALO.1).contains(&a)) { return false; } self.c0 = self.cubo.unwrap(); }
        else if !(self.quieto > 0. && t - self.quieto > 0.06) && t - self.tc < 1.5 { return true; }
        let c = self.c0; let (az, r) = (c[1].atan2(c[0]), c[0].hypot(c[1])); let p = |u: f64, v: f64| { let r = (r + v).clamp(ZR.0, ZR.1); (u / r, r) }; let (a, b) = (p(g[0] * 0.035, g[1] * 0.035), p(g[2] * 0.045, g[3] * 0.045)); let g0 = alcanza_giro(az, r); let lim = |x: f64| x.clamp(-PI, PI);
        let dedo = (0.25 + 0.5 * g[4]).clamp(-0.25, 0.8); self.va += 1; self.tc = t; self.quieto = 0.; self.paso = Paso::Ir;
        match self.va {
            1 => self.orden = [lim(g0 + a.0), a.1, ALTO[1], 0., dedo], 2 => self.orden[2] = ALTO[0], 3 => { self.orden[0] = lim(g0 + b.0); self.orden[1] = b.1; } 4 => self.orden[2] = ALTO[1],
            _ => { self.va = 0; self.trucos += 1; self.orden[4] = 0.8; self.cubo = None; self.vistas.clear(); self.sucio = t; self.donde = 3; self.alto = 1; self.dedo = 2; self.td = t; }
        }
        true
    }
    pub fn tick(&mut self, t: f64, v: Option<Vista>, e: &Esp32, boton: bool) -> [f64; N] {
        if boton { self.toco = t; } if !e.llego || t - self.tc < 0.1 { self.quieto = 0.; } else if self.quieto == 0. { self.quieto = t; }
        if self.no > 0. { if t - self.no > 0.5 { self.no = 0.; self.activo = false; self.paso = Paso::Quieto; } return self.orden; }
        self.mira(t, v, &e.punto); if self.acomoda(t) { return self.orden; } let x = self.ve(t, e.llego, &e.punto); let bien = Self::maestro(&x); if self.guarda { self.datos.push((x, bien)); }
        let a = match &self.redes { Some(r) if !self.maestro => { let y = r.decide.usa(&x); let m = |i: usize, n: usize| (0..n).max_by(|a, b| y[i + a].total_cmp(&y[i + b])).unwrap() as u8; [m(0, 5), m(5, 3), m(8, 3)] } _ => bien };
        if self.cubo.is_some() && self.dedo == 2 && self.alto > 0 {
            let c = self.cubo.unwrap(); let r = c[0].hypot(c[1]); if self.error < 0.006 { self.paso = Paso::Listo; return self.orden; }
            if self.intentos >= 8 || r < ZR.0 - 0.006 || r > ZR.1 + 0.007 { self.paso = Paso::No; self.no = t; return self.orden; }
        }
        let a = if t - self.tc > 6. { if self.alto == 0 { [0, 1, 2] } else { [3, 2, 2] } } else { a };              // no pudo llegar: lo deja y vuelve a buscar
        let mut o = self.orden; let (d, al, k) = (a[0] as usize, a[1] as usize, a[2] as usize); let rc = |p: [f64; 2]| p[0].hypot(p[1]).clamp(ZR.0, ZR.1);
        match d {
            1 if self.cubo.is_some() && (self.donde != 1 || dist([self.cubo.unwrap()[0], self.cubo.unwrap()[1]], self.pedido) > 0.004) => { let c = self.cubo.unwrap(); let p = [c[0], c[1]]; let m = self.corrige(0, p, o[0]); let r = (rc(p) + m[1]).clamp(ZR.0, ZR.1); o[0] = alcanza_giro(p[1].atan2(p[0]) + m[0] / r, r); o[1] = r; self.pedido = p; self.donde = 1; }
            2 if self.donde != 2 => { let p = self.meta; let m = self.corrige(1, p, o[0]); let r = (rc(p) + m[1]).clamp(ZR.0, ZR.1); o[0] = alcanza_giro(p[1].atan2(p[0]) + (RECORRE + m[0]) / r, r); o[1] = r; self.donde = 2; }
            3 if t - self.tc > 0.3 || self.donde != 3 => { o[0] = envuelve(o[0] + PI / 2.); o[1] = 0.110; self.donde = 3; }
            4 if self.donde != 4 => { o[0] = (o[0] - 0.005 / o[1]).max(RECORRE / o[1] - PI); self.donde = 4; }
            _ => {}
        }
        if k != self.dedo { self.td = t; if k == 0 { self.intentos += 1; } if k == 1 || self.dedo == 1 { self.donde = if d == 4 { 4 } else { self.donde }; } }
        if self.dedo == 0 && al == 1 && d != 0 { if let Some(mut i) = self.pend[0].take() { i.r = [(d == 2) as u8 as f64, 0.]; if self.guarda { self.notas.push(i); } } }
        if self.dedo == 0 && d == 3 { self.pend[1] = None; if let Some(i) = self.pend[0].take() { if self.guarda { self.notas.push(i); } } }
        o[2] = ALTO[al] + if al == 0 && self.donde == 2 { 0.001 } else { 0. }; o[4] = [if self.forma.is_some() { -0.34 } else { -0.25 }, 0.35, if o[1] > 0.152 { 0.55 } else { 0.8 }][k];
        if o != self.orden { self.tc = t; self.quieto = 0.; } self.orden = o; self.alto = al; self.dedo = k;
        self.paso = match (self.donde, al, k) { (_, 0, 1) => Paso::Abrir, (2, 1, 0) => Paso::Llevar, (2, 0, 0) => Paso::Posar, (_, 0, 0) => Paso::Cerrar, (_, 1, 0) => Paso::Subir, (1, 0, _) => Paso::Bajar, (1, ..) => Paso::Ir, (4, 0, _) => Paso::Apartar, (4, ..) => Paso::Salir, _ => Paso::Mirar };
        o
    }
}
