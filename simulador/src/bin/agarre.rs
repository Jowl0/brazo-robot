//! Qué tan seguro es el agarre según altura, recorrido y apertura de la pinza.
use brazo_sim::{brazo::*, mundo::*};
fn main() {
    let mo = &Modelo::lee(concat!(env!("CARGO_MANIFEST_DIR"), "/brazo.xml")); let mut casos = vec![];
    for z in [0.0195, 0.022, 0.0245] { for lado in [0.009, 0.011, 0.013] { for abre in [0.7, 0.95] { casos.push((z, lado, abre)); } } }
    let sig = std::sync::atomic::AtomicUsize::new(0); let casos = &casos; let sig = &sig;
    std::thread::scope(|s| for _ in 0..12 { s.spawn(move || loop {
        let i = sig.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if i >= casos.len() { break; } let (z, lado, abre) = casos[i];
        let mut t = format!("altura {:4.1} recorre {:2.0} abre {:2.0}°:", z * 1e3, lado * 1e3, f64::to_degrees(abre));
        for g in [0, 15, 30, 45, 60, 75] { let mut ok = 0; for s in 0..40 {
            let mut m = Mundo::nuevo(mo, s); let (r, az) = (0.110 + 0.05 * m.c.azar.u(), (m.c.azar.u() - 0.5) * 6.); let gi = az + (g as f64 + 14. * m.c.azar.u() - 7.).to_radians(); m.pon_cubo(r, az, 0.023, gi);
            let ve = |m: &mut Mundo, z: f64, g: f64, n: usize| { let a = alcanza(r, z).unwrap(); m.c.orden = [az - lado / r, a[0], a[1], a[2], g]; m.pasos(n) };
            ve(&mut m, 0.080, abre, 1800); ve(&mut m, z, abre, 800); ve(&mut m, z, -0.25, 900); ve(&mut m, 0.080, -0.25, 1100);
            if m.cubo()[2] > 0.05 { ok += 1; } } t += &format!(" {:4.0}", 100. * ok as f64 / 40.); }
        println!("{t}");
    }); });
}
