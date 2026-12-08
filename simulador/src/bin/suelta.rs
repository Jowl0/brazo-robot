//! Soltar a mano un cubo a cada distancia: ¿se sale? Y la traza de un caso (TRAZA=semilla,objeto).
use brazo_sim::{ensayo::*, mundo::*, red::*};
use std::sync::{Arc, atomic::Ordering::Relaxed};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let l: Vec<String> = std::fs::read_to_string(&a[1]).unwrap().lines().map(String::from).collect();
    if let Ok(t) = std::env::var("TRAZA") { let (s, o) = t.split_once(',').unwrap(); let (s, o): (u64, usize) = (s.parse().unwrap(), o.parse().unwrap()); let v: Vec<&str> = l[o].split(' ').collect(); let n = |i: usize| v[i].parse::<f64>().unwrap(); let mo = Modelo::lee(v[0]);
        DESDE.store((a[3].parse::<f64>().unwrap() * 1e3) as u32, Relaxed); LEJOS.store(145_000, Relaxed); let mut m = Mundo::nuevo(&mo, s); m.c.ia.redes = Some(Arc::new(Redes::lee(&std::fs::read(&a[2]).unwrap()))); m.c.ia.truco = Some(TRUCO);
        ensayo(&mut m, s, Quien::Ia, Some(a[4].parse().unwrap()), true, Some([n(1), n(2), n(3), n(4), n(5)]), &mut None); return; }
    let mo = Modelo::lee(concat!(env!("CARGO_MANIFEST_DIR"), "/brazo.xml"));
    for r in [140, 145, 150, 155, 160, 165] { let (mut f, mut q) = (0, 0); for k in 0..60u64 { let mut m = Mundo::nuevo(&mo, k); let az = k as f64 * 0.1 - 3.; m.pon_cubo(0.135, az, 0.023, k as f64 * 0.7); m.c.ia.activo = false; m.pasos(200);
        let mut ve = |m: &mut Mundo, r: f64, z: f64, d: f64, t: usize| { for _ in 0..t * 25 { let x = [az + 0.011 / r, r, z, 0., d]; m.c.pinza = true; m.c.orden = x; m.pasos(20); } };
        ve(&mut m, 0.135, 0.085, 0.8, 4); ve(&mut m, 0.135, 0.0245, 0.8, 2); ve(&mut m, 0.135, 0.0245, -0.25, 2); ve(&mut m, 0.135, 0.085, -0.25, 2); let alto = m.cubo()[2] > 0.05; ve(&mut m, r as f64 / 1e3, 0.085, -0.25, 2); ve(&mut m, r as f64 / 1e3, 0.0255, -0.25, 2); ve(&mut m, r as f64 / 1e3, 0.0255, 0.8, 2); ve(&mut m, r as f64 / 1e3, 0.085, 0.8, 2); let c = m.cubo(); q += alto as u32; f += (alto && (c[0].hypot(c[1]) > 0.186 || c[2] > 0.028)) as u32; } println!("soltar a {r} mm: {q} tomados, {f} montados en la pared o fuera"); }
}
