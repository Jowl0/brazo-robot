//! ¿El microswitch avisa «lo tengo» cuando la pinza está vacía?
use brazo_sim::{algoritmo::*, brazo::*, mundo::*};
fn main() {
    let mo = &Modelo::lee(concat!(env!("CARGO_MANIFEST_DIR"), "/brazo.xml"));
    for (r, z) in [(0.11, 0.085), (0.11, 0.0245), (0.135, 0.0245), (0.165, 0.0245), (0.165, 0.08)] { let mut m = Mundo::nuevo(mo, 1); m.pon_cubo(0.13, 3., 0.023, 0.); m.c.pinza = true; m.c.orden = [0., r, z, 0., 0.8]; m.pasos(2000); let a = m.boton(); m.c.orden[4] = -0.25; m.pasos(1500); println!("vacía r={r} z={z}: abierta {a}, cerrada {}", m.boton()); }
    let _ = alcanza; let (mut sin, mut con, mut caidas) = (0, 0, 0);
    for s in 0..60 { let mut m = Mundo::nuevo(mo, s); let (az, ra, g) = (m.c.azar.u() * 6.283, 0.106 + 0.05 * m.c.azar.u(), m.c.azar.u() * 1.57); m.pon_cubo(ra, az, 0.023, g); m.pasos(100); let (q, t) = (m.q()[0], m.c.t); m.c.algo.empieza(t, q); let mut tuvo = false; let mut ant = Paso::Quieto;
        while m.c.t < 60. && m.c.algo.paso != Paso::Listo { m.pasos(20); m.c.boton = m.boton(); let c = m.cubo(); m.c.vista = Some(Vista { t: m.c.t, cubo: (c[2] < 0.03).then_some([c[0], c[1], 0.]), meta: None }); let p = m.c.algo.paso;
            if p == Paso::Llevar { if c[2] < 0.04 { if m.boton() { sin += 1 } if tuvo || ant != p { caidas += 1; tuvo = false; println!("se quedó sin cubo: r={ra:.3} g={g:.2} cubo={c:.3?} boton={} dedo={:.2}", m.boton(), m.q()[4]); } } else { con += 1; tuvo = true; } } ant = p; } }
    println!("cuadros llevando: con cubo {con}, vacío y con botón apretado {sin}; caídas {caidas}");
}
