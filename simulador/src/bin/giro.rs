//! Prueba: ¿cómo le va a la red según hacia dónde apunta el objeto? giro <red.bin> <vueltas iguales del objeto> <n>   (OBJETOS=lista)
use brazo_sim::{ensayo::*, mundo::*, red::*, mate::Azar}; use std::{sync::{Arc, Mutex, atomic::*}, f64::consts::PI};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let k: f64 = a[2].parse().unwrap(); let n: u64 = a[3].parse().unwrap(); let r = Arc::new(Redes::lee(&std::fs::read(&a[1]).unwrap()));
    let l: Vec<(Modelo, [f64; 5])> = std::fs::read_to_string(std::env::var("OBJETOS").unwrap()).unwrap().lines().map(|x| { let v: Vec<&str> = x.split(' ').collect(); let n = |i: usize| v[i].parse().unwrap(); (Modelo::lee(v[0]), [n(1), n(2), n(3), n(4), n(5)]) }).collect(); let l = &l; let r = &r;
    let t = Mutex::new([[0f64; 5]; 8]); let i = AtomicU64::new(0); let (i, t) = (&i, &t);
    std::thread::scope(|s| for _ in 0..8 { s.spawn(move || loop { let j = i.fetch_add(1, Ordering::Relaxed); if j >= n { break; } let s = 910_000_000 + j; let (mo, f) = &l[j as usize % l.len()]; let mut m = Mundo::nuevo(mo, s); m.c.ia.redes = Some(r.clone()); m.c.ia.guarda = true; if std::env::var("TRUCO").is_ok() { m.c.ia.truco = Some(TRUCO); }
        let mut z = Azar(s.wrapping_mul(0x5851F42D4C957F2D) ^ 0xABCD); for _ in 0..7 { z.u(); } let az = z.u() * 6.283; z.u(); let g = z.u() * 1.57; let f = ensayo(&mut m, s, Quien::Ia, Some(1.5), true, Some(*f), &mut None);
        let b = ((((g - az) * k).rem_euclid(2. * PI)) / (2. * PI) * 8.) as usize % 8; let mut t = t.lock().unwrap(); let c = &mut t[b]; c[0] += 1.; c[1] += f.ok as u8 as f64; c[2] += (f.ok && f.intentos == 1) as u8 as f64; for n in &m.c.ia.notas { if n.tipo == 0 { c[3] += 1.; c[4] += n.r[0]; } } }); });
    let v = t.lock().unwrap().iter().fold([0.; 5], |mut s: [f64; 5], c| { for k in 0..5 { s[k] += c[k]; } s }); println!("TODOS: {} casos, logra {:.1} %, a la primera {:.0} %", v[0], 100. * v[1] / v[0], 100. * v[2] / v[0]);
    for (i, c) in t.lock().unwrap().iter().enumerate() { println!("giro {:3.0}°: {:3} casos, logra {:3.0} %, a la primera {:3.0} %, agarres buenos {:3.0} %", i as f64 * 360. / 8. / k, c[0], 100. * c[1] / c[0].max(1.), 100. * c[2] / c[0].max(1.), 100. * c[4] / c[3].max(1.)); }
}
