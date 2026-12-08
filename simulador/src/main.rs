//! Comprobaciones y velocidad.
use brazo_sim::{brazo::*, mundo::*};
use std::{f64::consts::PI, time::Instant};
fn main() {
    let mo = Modelo::lee(concat!(env!("CARGO_MANIFEST_DIR"), "/brazo.xml")); let mo = &mo;
    for (k, n, d) in [(0, "base", 1.0472), (1, "hombro", 0.5), (2, "codo", 0.5), (3, "muñeca", 0.5), (4, "dedo", 0.5)] {
        let mut m = Mundo::nuevo(mo, 1); m.pon_cubo(0.14, PI, 0.023, 0.); m.c.esp.vmax = 100.; m.pasos(1500);
        let q0 = m.q()[k]; m.c.orden[k] += d; let (mut ini, mut fin, mut pico) = (0, 0, 0f64);
        for t in 1..2000 { m.paso(); let x = (m.q()[k] - q0) / d; if ini == 0 && x > 0.02 { ini = t; } if fin == 0 && x > 0.9 { fin = t; } pico = pico.max(x); }
        println!("{n:7} empieza a los {ini:3} ms, llega al 90 % a los {fin:3} ms, se pasa {:4.1} %, error final {:+.2}°", (pico - 1.).max(0.) * 100., (m.q()[k] - m.c.orden[k]).to_degrees());
    }
    // toda la zona de la pinza debe estar permitida
    let mut peor = (0f64, 0., 0.); for i in 0..=60 { for j in 0..=110 { let (r, z) = brazo_sim::esp32::recorta(0.105 + i as f64 * 1e-3, 0.0235 + j as f64 * 1e-3); let a = alcanza(r, z).unwrap(); let f = brazo_sim::esp32::fuera(&[0., a[0], a[1], a[2], 0.]); if f > peor.0 { peor = (f, r, z); } } }
    println!("zona de la pinza: se sale {:.1} mm en r={:.3} z={:.3}", peor.0 * 1e3, peor.1, peor.2);
    // órdenes al azar: el brazo no debe rozar la arena ni a sí mismo
    for pinza in [true, false] {
        let r: Vec<(u32, f64, [f64; 5])> = std::thread::scope(|s| (0..12).map(|h| s.spawn(move || { let (mut malos, mut peor, mut q) = (0, 0f64, [0.; 5]);
            for s in 0..10 { let mut m = Mundo::nuevo(mo, h * 100 + s); m.pon_cubo(1., 0., 0.023, 0.); m.c.pinza = pinza;
                for _ in 0..40 { let mut o = [0.; 5]; for k in 0..5 { let l = if pinza { [(-3.1, 3.1), (0.05, 0.25), (-0.1, 0.15), (0., 0.), (-0.2, 1.2)][k] } else { brazo_sim::esp32::LIM[k] }; o[k] = l.0 + (l.1 - l.0) * m.c.azar.u(); } m.c.orden = o;
                    let mut c = 0f64; for _ in 0..200 { m.pasos(5); let x = m.choque(); if x > c { c = x; if x > peor { peor = x; q.copy_from_slice(&m.q()[..5]); } } } if c > 0. { malos += 1; } } }
            (malos, peor, q) })).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
        let p = r.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        println!("{}: {} de 4800 órdenes al azar rozan algo, la peor {:.2} mm en {:.2?}", if pinza { "mover la pinza" } else { "servo por servo" }, r.iter().map(|x| x.0).sum::<u32>(), p.1 * 1e3, p.2); }
    let n = std::thread::available_parallelism().unwrap().get(); let t = Instant::now();
    std::thread::scope(|s| for i in 0..n { s.spawn(move || { let mut m = Mundo::nuevo(mo, i as u64); for k in 0..100_000 { if k % 1000 == 0 { m.c.orden[0] = m.c.azar.u(); } m.paso(); } }); });
    println!("{n} hilos: {:.0} veces el tiempo real", n as f64 * 100. / t.elapsed().as_secs_f64());
}
