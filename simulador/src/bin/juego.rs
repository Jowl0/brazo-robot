//! Llega al mismo punto desde los dos lados y mide cuánto cambia la pinza (así se medirá el brazo real).
use brazo_sim::mundo::*;
fn main() {
    let mo = &Modelo::lee(concat!(env!("CARGO_MANIFEST_DIR"), "/brazo.xml"));
    for j in [0., 1., 2., 3., 5f64] {
        let mut f = vec![];
        for lado in [-0.4, 0.4] { let mut m = Mundo::nuevo(mo, 1); m.c.eng.juego = [j.to_radians(); 5]; m.pon_cubo(0.13, 3., 0.023, 0.); m.c.pinza = true;
            m.c.orden = [lado, 0.135, if lado < 0. { 0.085 } else { 0.035 }, 0., 0.5]; m.pasos(2500); m.c.orden = [0., 0.135, 0.06, 0., 0.5]; m.pasos(3000);
            let q = m.q()[..5].to_vec(); let (a, b, c) = (q[1], q[1] + q[2], q[1] + q[2] + q[3]); let r = 0.09 * (a.cos() + b.cos()) + 0.064 * c.cos(); let z = 0.084 + 0.09 * (a.sin() + b.sin()) + 0.064 * c.sin();
            f.push([r * q[0].sin() * 1e3, r * 1e3, z * 1e3]); let v: f64 = m.v()[..5].iter().map(|x| x.abs()).fold(0., f64::max); if v > 0.02 { println!("  sigue temblando: {v:.3} rad/s"); } }
        println!("juego {j}°: de lado {:.1} mm, hacia afuera {:.1} mm, altura {:.1} mm", (f[0][0] - f[1][0]).abs(), (f[0][1] - f[1][1]).abs(), (f[0][2] - f[1][2]).abs());
    }
}
