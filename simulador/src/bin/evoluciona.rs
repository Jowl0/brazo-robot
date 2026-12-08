//! evoluciona <red.bin> <objetos.txt> <generaciones> <brazos> [genes separados por comas: sigue desde ahí; con 0 generaciones, solo los prueba]
use brazo_sim::{evo::*, red::*}; use std::sync::{atomic::*, Arc, Mutex};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let r = Arc::new(Redes::lee(&std::fs::read(&a[1]).unwrap())); let l = objetos(&a[2]); let (gs, n): (usize, usize) = (a[3].parse().unwrap(), a[4].parse().unwrap()); let (r, l) = (&r, &l);
    let corre = |s: u64, g: &(dyn Fn(usize) -> Option<[f64; GENES]> + Sync)| { let i = AtomicUsize::new(0); let v = Mutex::new(vec![0f64; n]); std::thread::scope(|h| for _ in 0..11 { h.spawn(|| loop { let j = i.fetch_add(1, Ordering::Relaxed); if j >= n { break; } let (mo, f) = &l[j % l.len()]; let mut p = Prueba::nueva(mo, *f, r, s * 100_003 + j as u64); p.empieza(g(j)); while p.fin.is_none() { p.cuadro(); } v.lock().unwrap()[j] = p.fin.unwrap(); }); }); v.into_inner().unwrap() };
    let ve = |v: &[f64]| { let b = v.iter().filter(|x| **x > 0.).count(); format!("{:.0} %", 100. * b as f64 / v.len() as f64) };
    let g0: Option<[f64; GENES]> = a.get(5).map(|g| g.split(',').map(|x| x.parse().unwrap()).collect::<Vec<f64>>().try_into().unwrap());
    if let (Some(g), 0) = (g0, gs) { println!("sin maniobra {}   con maniobra {}", ve(&corre(999, &|_| None)), ve(&corre(999, &|_| Some(g)))); return; }
    println!("sin maniobra: {}", ve(&corre(999, &|_| None))); let mut e = Evo::nueva(n, 5); if let Some(g) = g0 { e.desde(g, n); }
    for k in 0..gs { let p: Vec<_> = (0..n).map(|j| e.genes(j)).collect(); let v = corre(k as u64 + 1, &|j| Some(p[j])); for j in 0..n { e.anota(j, v[j], n); } println!("generación {}: {:.0} %  {:.2?}", k + 1, e.hist[k], e.medio); }
    let m = e.medio; println!("la mejor, en casos nuevos: {}", ve(&corre(998, &|_| Some(m))));
}
