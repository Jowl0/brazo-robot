//! Muchos brazos a la vez en la laptop, vistos desde la página «Brazos». Solo simula si alguien mira.
//! Uso: servidor <brazo.xml> <carpeta del sitio> <ip:puerto>...
use brazo_sim::{algoritmo::*, evo::*, mundo::*, red::Redes};
use std::{io::{BufRead, BufReader, Read, Write}, net::{TcpListener, TcpStream}, path::{Component, Path, PathBuf}, sync::{Arc, atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::Relaxed}, Mutex}, time::{Duration, Instant}};
const MAX: usize = 256; const DATOS: usize = 12;               // 5 ángulos, cubo: 3 de posición y 4 de giro
static IA: AtomicBool = AtomicBool::new(true);               // quién los mueve: la red o el algoritmo
static EVOL: AtomicBool = AtomicBool::new(true); static EVO: Mutex<Option<Evo>> = Mutex::new(None); static VEZ: AtomicU32 = AtomicU32::new(1);      // o aprenden en vivo a girar un triángulo
fn evo_nueva() { let v = VEZ.fetch_add(1, Relaxed) as u64; *EVO.lock().unwrap() = Some(Evo::nueva(N.load(Relaxed), v)); }
static N: AtomicUsize = AtomicUsize::new(120); static METAS: AtomicU32 = AtomicU32::new(0); static MIRAN: AtomicUsize = AtomicUsize::new(0);
static EST: Mutex<[f32; MAX * DATOS]> = Mutex::new([0.; MAX * DATOS]);
struct B<'a> { m: Mundo<'a>, listo: f64, cola: Vec<Vista>, tv: f64, ia: bool }
impl<'a> B<'a> {
    fn nuevo(mo: &'a Modelo, i: usize, r: &Arc<Redes>) -> Self { let mut b = B { ia: true, m: Mundo::nuevo(mo, i as u64 * 7919 + 1), listo: 0., cola: vec![], tv: 0. }; b.m.c.ia.redes = Some(r.clone()); b.lanza(); b }
    fn lanza(&mut self) {                                        // cae dentro de la arena, lejos del brazo
        let q0 = self.m.q()[0]; let a = &mut self.m.c.azar; let (az, r, g) = (q0 + 0.7 + a.u() * 4.88, 0.118 + 0.034 * a.u(), a.u() * 3.14); self.m.pon_cubo(r, az, 0.07, g);
        let t = self.m.c.t; self.cola.clear(); self.m.c.vista = None; self.ia = IA.load(Relaxed); self.m.c.ia.activo = false; self.m.c.algo.paso = Paso::Quieto; if self.ia { self.m.c.ia.empieza(t, q0); } else { self.m.c.algo.empieza(t, q0); } self.listo = 0.;
    }
    fn cuadro(&mut self) {                                       // 20 ms
        self.m.c.boton = self.m.boton(); self.m.pasos(20); let (t, c) = (self.m.c.t, self.m.cubo());
        if t - self.tv > 0.12 { self.tv = t; let g = { let q = self.m.q(); (2. * (q[8] * q[11] + q[9] * q[10])).atan2(1. - 2. * (q[10] * q[10] + q[11] * q[11])) }; let d = (self.m.q()[0] - c[1].atan2(c[0]) + 9.4248).rem_euclid(6.2832) - 3.1416; let a = &mut self.m.c.azar; let e = [(a.u() - 0.5) * 0.002, (a.u() - 0.5) * 0.002];
            self.cola.push(Vista { t, cubo: (d.abs() > 0.45 && c[2] < 0.03).then_some([c[0] + e[0], c[1] + e[1], g]), meta: None }); }      // la foto: con error, retraso y tapada por el brazo
        while self.cola.first().is_some_and(|v| t - v.t > 0.1) { self.m.c.vista = Some(self.cola.remove(0)); }
        if c[0].hypot(c[1]) > 0.188 { self.lanza(); return; }
        let p = if self.ia { self.m.c.ia.paso } else { self.m.c.algo.paso }; if self.ia != IA.load(Relaxed) { self.lanza(); return; }
        match p { Paso::Listo | Paso::Quieto => if self.listo == 0. { self.listo = t; if p == Paso::Listo { METAS.fetch_add(1, Relaxed); } } else if t - self.listo > 1.2 { self.lanza(); }, _ => self.listo = 0. }
    }
}
/// Un brazo que prueba la maniobra que le toca en esta generación.
struct E<'a> { p: Prueba<'a>, lote: u64, dijo: bool }
impl E<'_> {
    fn cuadro(&mut self, i: usize) {
        { let mut g = EVO.lock().unwrap(); let Some(g) = g.as_mut() else { return }; if i >= g.brazos { return; }
          if self.lote != g.lote() { self.lote = g.lote(); self.dijo = false; self.p.empieza(Some(g.genes(i))); }
          else if let (Some(n), false) = (self.p.fin, self.dijo) { self.dijo = true; if n > 0. { METAS.fetch_add(1, Relaxed); } g.anota(i, n, g.brazos); return; } }
        if self.p.fin.is_none() { self.p.cuadro(); }
    }
}
fn trabaja(mo: &Modelo, tri: &[(Modelo, [f64; 5])], r2: &Arc<Redes>, r: &Arc<Redes>, h: usize, hilos: usize, vel: &AtomicU32) {
    let mut v: Vec<B> = vec![]; let mut w: Vec<E> = vec![]; let mut sig = Instant::now(); let mut media = 1f64;
    loop {
        if MIRAN.load(Relaxed) == 0 { std::thread::sleep(Duration::from_millis(200)); sig = Instant::now(); continue; }
        let n = (0..N.load(Relaxed)).filter(|i| i % hilos == h).count(); let ev = EVOL.load(Relaxed);
        if ev { v.clear(); w.truncate(n); while w.len() < n { let i = w.len() * hilos + h; let (m, f) = &tri[i % tri.len()]; w.push(E { p: Prueba::nueva(m, *f, r2, i as u64 * 7919 + 1), lote: 0, dijo: true }); } } else { w.clear(); v.truncate(n); }
        while !ev && v.len() < n { let i = v.len() * hilos + h; v.push(B::nuevo(mo, i, r)); }
        let t = Instant::now(); for b in &mut v { b.cuadro(); } for (k, b) in w.iter_mut().enumerate() { b.cuadro(k * hilos + h); }
        { let mut e = EST.lock().unwrap(); for (k, m) in v.iter().map(|b| &b.m).chain(w.iter().map(|b| &b.p.m)).enumerate() { let o = (k * hilos + h) * DATOS; for (j, x) in m.q().iter().enumerate() { e[o + j] = *x as f32; } } }
        media += ((t.elapsed().as_secs_f64() / 0.02) - media) * 0.05; vel.store((100. / media.max(1.)) as u32, Relaxed);
        sig += Duration::from_millis(20); let a = Instant::now(); if sig > a { std::thread::sleep(sig - a); } else { sig = a; }
    }
}
fn archivo(raiz: &Path, ruta: &str) -> Option<(PathBuf, &'static str)> {
    let r = Path::new(ruta.trim_start_matches('/')); if !r.components().all(|c| matches!(c, Component::Normal(_))) { return None; }
    let mut p = raiz.join(r); if p.is_dir() { p = p.join("index.html"); }
    let t = match p.extension()?.to_str()? { "html" => "text/html; charset=utf-8", "js" => "text/javascript", "css" => "text/css", "png" => "image/png", "wasm" => "application/wasm", "woff2" => "font/woff2", "xml" => "text/xml", "txt" => "text/plain; charset=utf-8", "json" => "application/json", "ico" => "image/x-icon", _ => "application/octet-stream" };
    p.is_file().then_some((p, t))
}
fn atiende(s: TcpStream, raiz: &Path, vel: &[AtomicU32]) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(10)))?; s.set_write_timeout(Some(Duration::from_secs(10)))?; s.set_nodelay(true)?;
    let mut l = BufReader::new(s.try_clone()?.take(16384)); let mut s = s; let mut p = String::new(); l.read_line(&mut p)?; let mut propio = false;
    loop { let mut h = String::new(); if l.read_line(&mut h)? == 0 || h.trim().is_empty() { break; } if h.to_ascii_lowercase().starts_with("x-brazo:") { propio = true; } }
    let mut c = p.split(' '); let (m, u) = (c.next().unwrap_or(""), c.next().unwrap_or("/")); let ruta = u.split('?').next().unwrap();
    let corto = |s: &mut TcpStream, e: &str| s.write_all(format!("HTTP/1.1 {e}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes());
    match (m, ruta) {
        ("POST", "/cantidad") if propio => { if let Some(n) = u.split("n=").nth(1).and_then(|n| n.parse::<usize>().ok()) { N.store(n.clamp(1, MAX), Relaxed); evo_nueva(); } corto(&mut s, "204 No Content") }
        ("POST", "/modo") if propio => { IA.store(u.ends_with("ia=1"), Relaxed); EVOL.store(u.ends_with("ia=2"), Relaxed); evo_nueva(); METAS.store(0, Relaxed); corto(&mut s, "204 No Content") }
        ("GET", "/flujo") => {
            s.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nCache-Control: no-store\r\nX-Accel-Buffering: no\r\nConnection: close\r\n\r\n")?;
            struct Mira; impl Drop for Mira { fn drop(&mut self) { MIRAN.fetch_sub(1, Relaxed); } } MIRAN.fetch_add(1, Relaxed); let _m = Mira;
            loop { let n = N.load(Relaxed); let v = vel.iter().map(|v| v.load(Relaxed)).min().unwrap(); let mut b = Vec::with_capacity(32 + n * DATOS * 4); let ev = EVOL.load(Relaxed); let g = EVO.lock().unwrap().as_ref().map_or([0; 3], |e| [e.gen, e.hist.last().map_or(0, |x| x.round() as u32), e.hist.first().map_or(0, |x| x.round() as u32)]);
                for x in [n as u32, METAS.load(Relaxed), v, if ev { 2 } else { IA.load(Relaxed) as u32 }, g[0], g[1], g[2], 0] { b.extend(x.to_le_bytes()); } { let e = EST.lock().unwrap(); for x in &e[..n * DATOS] { b.extend(x.to_le_bytes()); } }
                s.write_all(&b)?; std::thread::sleep(Duration::from_millis(33)); }
        }
        ("GET" | "HEAD", r) => match archivo(raiz, r) {
            Some((f, t)) => { let d = std::fs::read(f)?; s.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: {t}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n", d.len()).as_bytes())?; if m == "GET" { s.write_all(&d)?; } Ok(()) }
            None => corto(&mut s, "404 Not Found") },
        _ => corto(&mut s, "405 Method Not Allowed"),
    }
}
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let mo = &Modelo::lee(&a[0]); let raiz = Path::new(&a[1]);
    let hilos = std::thread::available_parallelism().unwrap().get().saturating_sub(1).max(1); let vel: Vec<AtomicU32> = (0..hilos).map(|_| AtomicU32::new(100)).collect(); let vel = &vel[..]; let r = &Arc::new(Redes::lee(include_bytes!("../../red.bin"))); let r2 = &Arc::new(Redes::lee(include_bytes!("../../red2.bin")));
    let tri = &objetos(Path::new(&a[0]).with_file_name("triangulos.txt").to_str().unwrap())[..]; evo_nueva();
    std::thread::scope(|s| {
        for h in 0..hilos { s.spawn(move || trabaja(mo, tri, r2, r, h, hilos, &vel[h])); }
        for d in &a[2..] { s.spawn(move || { let l = loop { match TcpListener::bind(d) { Ok(l) => break l, Err(e) => { eprintln!("{d}: {e}; reintento"); std::thread::sleep(Duration::from_secs(5)); } } }; println!("http://{d}");      // la VPN puede tardar en levantar
            for c in l.incoming().flatten() { s.spawn(move || { let _ = atiende(c, raiz, vel); }); } }); }
    });
}
