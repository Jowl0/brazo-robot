//! ¿Se sale el objeto de la arena según qué tan a la orilla esté el destino? Uso: orilla <red.bin> [ensayos]   (OBJETOS=lista, como en bin/red)
use brazo_sim::{ensayo::*, mundo::*, red::*};
use std::sync::{atomic::{AtomicU64, Ordering::Relaxed}, Arc, Mutex};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let redes = Some(Arc::new(Redes::lee(&std::fs::read(&a[1]).unwrap()))); let n: u64 = a.get(2).map_or(2000, |x| x.parse().unwrap()); let s0: u64 = std::env::var("SEMILLA").map_or(970_000_000, |x| x.parse().unwrap());
    let l: Vec<(Modelo, Option<[f64; 5]>)> = match std::env::var("OBJETOS") { Err(_) => vec![(Modelo::lee(concat!(env!("CARGO_MANIFEST_DIR"), "/brazo.xml")), None)],
        Ok(f) => std::fs::read_to_string(f).unwrap().lines().map(|x| { let v: Vec<&str> = x.split(' ').collect(); let n = |i: usize| v[i].parse::<f64>().unwrap(); (Modelo::lee(v[0]), Some([n(1), n(2), n(3), n(4), n(5)])) }).collect() };
    if let Ok(x) = std::env::var("R") { LEJOS.store((x.parse::<f64>().unwrap() * 1e3) as u32, Relaxed); }
    if let Ok(x) = std::env::var("D") { DESDE.store((x.parse::<f64>().unwrap() * 1e3) as u32, Relaxed); }
    let (i, r) = (AtomicU64::new(0), Mutex::new([[0u32; 4]; 6]));
    std::thread::scope(|h| for _ in 0..10 { h.spawn(|| loop { let k = i.fetch_add(1, Relaxed); if k >= n { break; }
        let (mo, forma) = &l[k as usize % l.len()]; let mut m = Mundo::nuevo(mo, s0 + k); m.c.ia.redes = redes.clone(); if forma.is_some() { m.c.ia.truco = Some(TRUCO); }
        m.c.ia.guarda = true; let f = ensayo(&mut m, s0 + k, if std::env::var("ALGO").is_ok() { Quien::Algoritmo } else { Quien::Ia }, Some(std::env::var("JUEGO").map_or(1.5, |x| x.parse().unwrap())), true, *forma, &mut None); let (c, p) = (m.cubo(), m.c.ia.meta); let d = p[0].hypot(p[1]); let fuera = c[0].hypot(c[1]) > 0.188 || c[2] < 0.005;
        if fuera && std::env::var("VER").is_ok() { println!("fuera {} objeto {} destino {:.0} mm az {:.0}° quedó en {:.0} mm z {:.0}", s0 + k, k as usize % l.len(), d * 1e3, p[1].atan2(p[0]).to_degrees(), c[0].hypot(c[1]) * 1e3, c[2] * 1e3); }
        if std::env::var("NOTAS").is_ok() { let i = &m.c.ia; let mut l = String::new(); for x in &i.notas { if x.tipo == 0 { l += if x.r[0] > 0.5 { "T " } else { "t " }; } else { l += &format!("D{:.0}:{:.0}:{:.0}:{:.0} ", 1e3 * x.r[0].hypot(x.r[1]), 1e3 * x.r[0], 1e3 * x.r[1], x.ctx[1]); } } println!("NOTA {} {} {}", f.ok as u8, f.intentos, l); }
        let b = &mut r.lock().unwrap()[(((d - 0.107) / 0.0094) as usize).min(5)]; b[0] += 1; b[1] += f.ok as u32; b[2] += (f.ok && f.intentos == 1) as u32; b[3] += fuera as u32; }); });
    for (j, b) in r.lock().unwrap().iter().enumerate() { println!("destino {:.0}–{:.0} mm: {} ensayos, {:.1} % bien, {:.1} % a la primera, {} fuera", 107. + 9.4 * j as f64, 116.4 + 9.4 * j as f64, b[0], 100. * b[1] as f64 / b[0] as f64, 100. * b[2] as f64 / b[0] as f64, b[3]); }
}
