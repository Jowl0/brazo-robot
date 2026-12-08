//! Entrenar y comparar la red. Uso:
//!   red datos <red.bin|-> <salida> <episodios> <semilla> <mm al azar> [maestro]   ·   red compara <red.bin|-> [episodios]
use brazo_sim::{ensayo::*, mundo::*, red::*};
use std::{io::Write, sync::{atomic::{AtomicU64, Ordering::Relaxed}, Arc, Mutex}};
fn main() {
    let a: Vec<String> = std::env::args().collect(); 
    // OBJETOS=lista.txt: en vez del cubo, un objeto distinto por ensayo (archivo y forma)
    let l: Vec<(Modelo, Option<[f64; 5]>)> = match std::env::var("OBJETOS") { Err(_) => vec![(Modelo::lee(concat!(env!("CARGO_MANIFEST_DIR"), "/brazo.xml")), None)],
        Ok(f) => std::fs::read_to_string(f).unwrap().lines().map(|x| { let v: Vec<&str> = x.split(' ').collect(); let n = |i: usize| v[i].parse::<f64>().unwrap(); (Modelo::lee(v[0]), Some([n(1), n(2), n(3), n(4), n(5)])) }).collect() }; let l = &l; let redes = std::fs::read(&a[2]).ok().map(|b| Arc::new(Redes::lee(&b))); let redes = &redes;
    let corre = |n: u64, f: &(dyn Fn(u64) + Sync)| { let i = AtomicU64::new(0); let i = &i; std::thread::scope(|s| for _ in 0..10 { s.spawn(move || loop { let k = i.fetch_add(1, Relaxed); if k >= n { break; } f(k) }); }) };
    if a[1] == "datos" {
        let (n, s, ex): (u64, u64, f64) = (a[4].parse().unwrap(), a[5].parse().unwrap(), a[6].parse().unwrap()); let solo = a.get(7).is_some(); let d = Mutex::new((vec![], vec![], 0u32, 0u32, 0u64));
        corre(n, &|k| { let (mo, forma) = &l[(k as usize) % l.len()]; let mut m = Mundo::nuevo(mo, s + k); m.c.ia.redes = redes.clone(); m.c.ia.guarda = true; m.c.ia.maestro = solo; m.c.ia.explora = ex / 1000.; if forma.is_some() { m.c.ia.truco = Some(TRUCO); } let f = ensayo(&mut m, s + k, Quien::Ia, None, true, *forma, &mut None); if std::env::var("VER").is_ok() && (!f.ok || f.intentos > 5) { let c = m.cubo(); println!("caso {} ok={} intentos={} t={:.0} e={:.1} paso={:?} r={:.0} z={:.0} cubo={:.3?} juego={:.1?}", s + k, f.ok, f.intentos, f.t, f.e * 1e3, m.c.ia.paso, c[0].hypot(c[1]) * 1e3, c[2] * 1e3, m.c.ia.cubo, m.c.eng.juego.map(|x| x.to_degrees())); }
            let i = &m.c.ia; let mut d = d.lock().unwrap();
            let mut antes = None; for (j, (x, y)) in i.datos.iter().enumerate() { let cambia = antes != Some(*y); antes = Some(*y); if cambia || y[0] > 0 || j as u64 % 8 == k % 8 { d.0.extend(x.iter().flat_map(|v| v.to_le_bytes())); d.0.extend(y.iter().flat_map(|v| (*v as f32).to_le_bytes())); } }
            for i in &i.notas { d.1.push(i.tipo as f32); d.1.extend(i.ctx); d.1.extend([i.c[0], i.c[1], i.r[0], i.r[1]].map(|v| v as f32)); } d.2 += f.ok as u32; d.3 += (f.ok && f.intentos == 1) as u32; d.4 += f.intentos as u64; });
        let d = d.into_inner().unwrap(); std::fs::write(format!("{}.dec", a[3]), &d.0).unwrap(); let b: Vec<u8> = d.1.iter().flat_map(|v| v.to_le_bytes()).collect(); std::fs::File::create(format!("{}.int", a[3])).unwrap().write_all(&b).unwrap();
        println!("{n} cubos: {} logrados, {} a la primera, {:.2} intentos", d.2, d.3, d.4 as f64 / n as f64);
    } else if a[1] == "fotos" {                                         // la postura sale por stdout y lo visto entra por stdin
        use std::io::Read; let n: u64 = a[4].parse().unwrap(); let s0: u64 = std::env::var("SEMILLA").map_or(950_000_000, |x| x.parse().unwrap()); for k in 0..n { let (mo, forma) = &l[(k as usize) % l.len()]; let s = s0 + k; let mut m = Mundo::nuevo(mo, s); m.c.ia.redes = redes.clone(); m.c.ia.truco = Some(TRUCO);
            let mut ojo: Option<Ojo> = Some(Box::new(|q: &[f64]| { let mut o = std::io::stdout(); let mut b = vec![]; b.extend((k as f64).to_le_bytes()); for x in &q[..12] { b.extend(x.to_le_bytes()); } o.write_all(&b).unwrap(); o.flush().unwrap(); let mut r = [0u8; 64]; std::io::stdin().read_exact(&mut r).unwrap(); let v = |i: usize| f64::from_le_bytes(r[i * 8..i * 8 + 8].try_into().unwrap()); (v(0) > 0.5).then(|| [v(1), v(2), v(3), v(4), v(5), v(6), v(7)]) }));
            let f = ensayo(&mut m, s, Quien::Ia, Some(1.5), true, *forma, &mut ojo); eprintln!("{} {} {} {:.1} {:.1}", k as usize % l.len(), f.ok as u8, f.intentos, f.t, f.e * 1e3); }
    } else {
        let n: u64 = a.get(3).map_or(300, |x| x.parse().unwrap());
        for meta in [false, true] { println!("{}", if meta { "destino al azar" } else { "destino: la meta de la arena" });
            for j in [0., 1., 1.5, 2., 3., 4.] { print!("juego {j:3.1}°");
                for (nom, quien, reglas) in [("algoritmo", Quien::Algoritmo, false), ("red", Quien::Ia, redes.is_none())] { let r = Mutex::new(vec![]);
                    corre(n, &|k| { let s = 900_000_000 + k; let (mo, forma) = &l[(k as usize) % l.len()]; let mut m = Mundo::nuevo(mo, s); m.c.ia.redes = redes.clone(); m.c.ia.maestro = reglas; if forma.is_some() { m.c.ia.truco = Some(TRUCO); } let f = ensayo(&mut m, s, quien, Some(j), meta, *forma, &mut None); r.lock().unwrap().push(f) });
                    let r = r.into_inner().unwrap(); let b: Vec<_> = r.iter().filter(|f| f.ok).collect(); let k = b.len().max(1) as f64;
                    print!("  | {nom}: {}/{n}, a la primera {:.0} %, {:.1} s, {:.1} mm", b.len(), 100. * b.iter().filter(|f| f.intentos == 1).count() as f64 / n as f64, b.iter().map(|f| f.t).sum::<f64>() / k, 1e3 * b.iter().map(|f| f.e).sum::<f64>() / k); }
                println!(); } }
    }
}
