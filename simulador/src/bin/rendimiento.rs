//! Cuántos brazos a la vez aguanta la laptop, tomando el cubo una y otra vez.
use brazo_sim::mundo::*;
use std::{sync::atomic::*, time::*};
fn mem() -> f64 { let s = std::fs::read_to_string("/proc/self/statm").unwrap(); s.split(' ').nth(1).unwrap().parse::<f64>().unwrap() * 4096. / 1e6 }
/// un brazo que repite: ir al cubo, bajar, cerrar, levantar, soltar
struct B<'a> { m: Mundo<'a>, f: usize }
impl B<'_> { fn cuadro(&mut self) {              // 20 ms: una decisión de la red
    if self.f % 350 == 0 { let (r, a, g) = (0.11 + 0.05 * self.m.c.azar.u(), (self.m.c.azar.u() - 0.5) * 6., self.m.c.azar.u()); self.m.pon_cubo(r, a, 0.023, g); self.m.c.pinza = true; self.m.c.orden = [a, r, 0.08, 0., 0.8]; }
    let o = &mut self.m.c.orden; match self.f % 350 { 110 => o[2] = 0.0245, 160 => o[4] = -0.25, 210 => o[2] = 0.08, 300 => o[4] = 0.8, _ => {} }
    self.f += 1; self.m.pasos(20);
} }
fn main() {
    let mo = &Modelo::lee(&std::env::args().nth(1).unwrap_or("brazo.xml".into())); let nt = std::thread::available_parallelism().unwrap().get();
    let corre = |h: usize, n: usize, seg: f64| { let tot = &AtomicU64::new(0); let t = Instant::now(); let ram = AtomicU64::new(0); let ram = &ram;
        std::thread::scope(|s| for i in 0..h { s.spawn(move || { let mut v: Vec<B> = (0..n / h).map(|k| B { m: Mundo::nuevo(mo, (i * 100000 + k) as u64), f: k * 37 }).collect();
            for b in &mut v { b.f -= b.f % 350; } let mut c = 0; 'a: loop { for b in &mut v { b.cuadro(); c += 1; if t.elapsed().as_secs_f64() > seg { break 'a; } } } ram.fetch_max(mem() as u64, Ordering::Relaxed); tot.fetch_add(c, Ordering::Relaxed); }); });
        (tot.load(Ordering::Relaxed) as f64 * 0.02 / t.elapsed().as_secs_f64(), ram.load(Ordering::Relaxed)) };
    for h in [1, 2, 4, 6, 8, 12].into_iter().filter(|h| *h <= nt) { println!("{h:2} hilos: {:.0} brazos en tiempo real", corre(h, h, 6.).0); }
    for n in [120, 1200, 6000] { let (x, r) = corre(nt, n, 8.); println!("{n} brazos cargados a la vez: {x:.0} en tiempo real, {r} MB"); }
    for i in 0..6 { println!("sostenido, segundo {}: {:.0}", (i + 1) * 15, corre(nt, 120, 15.).0); }
}
