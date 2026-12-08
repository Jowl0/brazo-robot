//! Un cubo al azar con un brazo y una cámara imperfectos. Es igual para el algoritmo y para la red: mismas semillas, mismo caso.
use crate::{algoritmo::*, mate::Azar, mundo::*};
#[derive(Clone, Copy, PartialEq)] pub enum Quien { Algoritmo, Ia }
/// Para probar con fotos: recibe la postura y devuelve x, y y forma, si ve algo.
pub type Ojo<'a> = Box<dyn FnMut(&[f64]) -> Option<[f64; 7]> + 'a>;
pub struct Fin { pub ok: bool, pub intentos: u32, pub t: f64, pub e: f64 }
/// Prueba con todos los destinos a esta distancia del eje, en µm (0: al azar).
/// Desde dónde se toma, en µm (0: al azar).
pub static DESDE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub static LEJOS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// `juego` en grados; sin él, cada junta sale con uno distinto entre 0 y 3.5. `meta`: al azar o la de la arena.
pub fn ensayo(m: &mut Mundo, s: u64, quien: Quien, juego: Option<f64>, meta_azar: bool, forma: Option<[f64; 5]>, ojo: &mut Option<Ojo>) -> Fin {
    let mut a = Azar(s.wrapping_mul(0x5851F42D4C957F2D) ^ 0xABCD); for k in 0..5 { m.c.eng.juego[k] = juego.unwrap_or_else(|| 3.5 * a.u()).to_radians(); }
    m.c.wifi.retraso = 0.004 + 0.02 * a.u(); m.c.wifi.perdida = 0.04 * a.u();
    let (dx, dy, esc, ruido, tarda) = ((a.u() - 0.5) * 0.002, (a.u() - 0.5) * 0.002, 1. + (a.u() - 0.5) * 0.01, 0.0005 + 0.001 * a.u(), 0.07 + 0.12 * a.u());      // lente mal medido, ruido y retraso
    let (az, r, g) = (a.u() * 6.283, 0.106 + 0.058 * a.u(), a.u() * 1.57); let k = DESDE.load(std::sync::atomic::Ordering::Relaxed); let (r, g) = if k > 0 { (k as f64 * 1e-6, if k > 163_000 { az } else { g }) } else { (r, g) }; m.pon_cubo(r, az, 0.03, g); m.pasos(400);
    if meta_azar { let (z, r) = (a.u() * 6.283, 0.107 + 0.056 * a.u()); let k = LEJOS.load(std::sync::atomic::Ordering::Relaxed); let r = if k > 0 { k as f64 * 1e-6 } else { r }; m.c.ia.meta = if std::env::var("TODO").is_ok() { [r * z.cos(), r * z.sin()] } else { crate::algoritmo::cabe([r * z.cos(), r * z.sin()]) }; m.c.algo.meta = m.c.ia.meta; }
    let (q, t0) = (m.q()[0], m.c.t); if quien == Quien::Ia { m.c.ia.empieza(t0, q) } else { m.c.algo.empieza(t0, q) }
    let meta = m.c.ia.meta; let mut cola: Vec<Vista> = vec![]; let mut tv = 0.;
    loop {
        m.c.boton = m.boton(); m.pasos(20); let t = m.c.t;
        while cola.first().is_some_and(|v| t - v.t > tarda) { m.c.vista = Some(cola.remove(0)); }
        let (p, n) = if quien == Quien::Ia { (m.c.ia.paso, m.c.ia.intentos) } else { (m.c.algo.paso, m.c.algo.intentos) };
        if matches!(p, Paso::Listo | Paso::Quieto | Paso::No) || t - t0 > 120. { let c = m.cubo(); let e = (c[0] - meta[0]).hypot(c[1] - meta[1]); return Fin { ok: p == Paso::Listo && e < 0.0085, intentos: n, t: t - t0, e }; }
        if t - tv > 0.12 { tv = t; let (c, q) = (m.cubo(), m.q().to_vec()); let (w, x, y, z) = (q[8], q[9], q[10], q[11]); let g = (2. * (w * z + x * y)).atan2(1. - 2. * (y * y + z * z)); let mut e = || (a.u() + a.u() - 1.) * ruido * 1.5; if let Some(f) = forma { m.c.ia.forma = Some(silueta(f, g, &mut e)); }
            if let Some(o) = ojo { let v = o(m.q()); if let Some(v) = v { m.c.ia.forma = Some([v[2], v[3], v[4], v[5], v[6]]); } cola.push(Vista { t, cubo: v.map(|v| [v[0], v[1], 0.]), meta: None }); continue; }
            let d = (q[0] - c[1].atan2(c[0]) + 9.4248).rem_euclid(6.2832) - 3.1416;
            cola.push(Vista { t, cubo: (d.abs() > 0.45 && c[2] < 0.03).then(|| [c[0] * esc + dx + e(), c[1] * esc + dy + e(), g + e() * 40.]), meta: None }); }
    }
}
/// La forma del objeto girado, con el error que tienen las fotos.
pub fn silueta(f: [f64; 5], g: f64, e: &mut dyn FnMut() -> f64) -> [f64; 5] {
    let (s, k) = g.sin_cos(); let (s3, k3) = (3. * g).sin_cos();
    [(f[0] * k * k + f[1] * s * s - 2. * f[2] * s * k) * (1. + e() * 200.), (f[0] * s * s + f[1] * k * k + 2. * f[2] * s * k) * (1. + e() * 200.), (f[0] - f[1]) * s * k + f[2] * (k * k - s * s) + e() * 6.7e-3, f[3] * k3 - f[4] * s3 + e() * 1.7e-4, f[3] * s3 + f[4] * k3 + e() * 1.7e-4]
}
