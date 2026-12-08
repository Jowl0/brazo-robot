//! El algoritmo completo contra cubos lanzados al azar. La cámara se imita con error, retraso y tapada por el brazo.
use brazo_sim::{algoritmo::*, mundo::*};
fn main() {
    let mo = &Modelo::lee(concat!(env!("CARGO_MANIFEST_DIR"), "/brazo.xml")); let a: Vec<f64> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect(); let ver = std::env::args().any(|x| x == "ver"); let a = &a[..];
    // juego en grados: uno para todas las juntas, o uno por junta
    let r: Vec<(bool, u32, f64, f64)> = std::thread::scope(|s| (0..12).map(|h| s.spawn(move || (0..25).map(|i| {
        let mut m = Mundo::nuevo(mo, h * 1000 + i); for k in 0..5 { if let Some(j) = a.get(k).or(a.first()) { m.c.eng.juego[k] = j.to_radians(); } } let (az, ra, g) = (m.c.azar.u() * 6.283, 0.106 + 0.058 * m.c.azar.u(), m.c.azar.u() * 1.57); m.pon_cubo(ra, az, 0.03, g); m.pasos(400);
        let q = m.q()[0]; let t = m.c.t; m.c.algo.empieza(t, q); let mut cola: Vec<Vista> = vec![]; let mut antes = Paso::Quieto; let t0 = m.c.t;
        while m.c.t - t0 < 120. && !matches!(m.c.algo.paso, Paso::Listo | Paso::Quieto) {
            m.pasos(100); m.c.boton = m.boton(); let c = m.cubo(); let mut e = || (m.c.azar.u() - 0.5) * 0.002; let (ex, ey) = (e(), e());
            let tapa = ((m.q()[0] - c[1].atan2(c[0]) + 9.425).rem_euclid(6.283) - 3.1416).abs() < 0.45;
            cola.push(Vista { t: m.c.t, cubo: (!tapa && c[2] < 0.03).then_some([c[0] + ex, c[1] + ey, 0.]), meta: None }); if cola.len() > 1 { m.c.vista = Some(cola.remove(0)); }
            if ver && h == 0 && i < 3 && m.c.algo.paso != antes { antes = m.c.algo.paso; println!("{:5.1} s {:?} boton={} cubo={:.3?} q={:.2?}", m.c.t - t0, antes, m.boton(), c, &m.q()[..5]); }
        }
        let c = m.cubo(); let e = (c[0] - m.c.algo.meta[0]).hypot(c[1] - m.c.algo.meta[1]); let ok = m.c.algo.paso == Paso::Listo && e < 0.008;
        if !ok && ver { println!("falla: r={ra:.3} az={az:.2} g={g:.2} {:?} intentos={} cubo={:.3?}", m.c.algo.paso, m.c.algo.intentos, c); }
        (ok, m.c.algo.intentos, m.c.t - t0, e)
    }).collect::<Vec<_>>())).collect::<Vec<_>>().into_iter().flat_map(|h| h.join().unwrap()).collect());
    let b: Vec<_> = r.iter().filter(|x| x.0).collect(); let n = b.len() as f64;
    println!("{} de {} cubos en la meta; a la primera {:.0} %; en promedio {:.1} s, error {:.1} mm", b.len(), r.len(), 100. * b.iter().filter(|x| x.1 == 1).count() as f64 / n, b.iter().map(|x| x.2).sum::<f64>() / n, 1e3 * b.iter().map(|x| x.3).sum::<f64>() / n);
}
