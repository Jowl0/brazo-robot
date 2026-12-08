pub mod algoritmo; pub mod brazo; pub mod codigos; pub mod vista; pub mod control; pub mod esp32; pub mod mate; pub mod ojo; pub mod red; pub mod servo;
#[cfg(not(target_arch = "wasm32"))] pub mod mundo; #[cfg(not(target_arch = "wasm32"))] pub mod evo; #[cfg(not(target_arch = "wasm32"))] pub mod ensayo;
/// Puerta para el navegador: ahí la física la lleva el MuJoCo oficial y aquí va el control.
#[cfg(target_arch = "wasm32")]
#[allow(static_mut_refs)]
mod web {
    use crate::{algoritmo::*, control::*, red::Redes};
    static mut W: Option<Control> = None; static mut E: [f64; 32] = [0.; 32]; static mut O: [f64; 5] = [0.; 5]; static mut P: bool = false;
    #[no_mangle] pub extern "C" fn inicia(s: f64) { unsafe { let c = Control::nuevo(s as u64); let mut c = c; c.ia.redes = Some(std::sync::Arc::new(Redes::lee(include_bytes!("../red.bin")))); O = c.orden; E[..5].copy_from_slice(&O); W = Some(c); } }
    #[no_mangle] pub extern "C" fn orden() -> *mut f64 { unsafe { O.as_mut_ptr() } }
    /// entra: 0..5 ángulos, 5..10 velocidades. Sale: 10..15 fuerzas, 15 amperes, 16 retraso, 17 sin señal, 18 tiempo
    #[no_mangle] pub extern "C" fn estado() -> *mut f64 { unsafe { E.as_mut_ptr() } }
    #[no_mangle] pub extern "C" fn wifi(ms: f64, perdida: f64) { unsafe { let w = W.as_mut().unwrap(); w.wifi.retraso = ms / 1000.; w.wifi.perdida = perdida; } }
    /// 1: cubo con códigos. 2: cualquier objeto, sin códigos
    #[no_mangle] pub extern "C" fn etapa(n: f64) { unsafe { let w = W.as_mut().unwrap(); w.vista = None; w.ia.forma = None; w.ia.truco = (n == 2.).then_some(crate::red::TRUCO); w.ia.redes = Some(std::sync::Arc::new(Redes::lee(if n == 2. { include_bytes!("../red2.bin") } else { include_bytes!("../red.bin") }))); } }
    /// como `vista`, pero de la foto sin códigos: además, qué tan ancho se ve el objeto
    #[no_mangle] pub extern "C" fn silueta(t: f64, hay: f64, x: f64, y: f64, xx: f64, yy: f64, xy: f64, c3: f64, s3: f64, mx: f64, my: f64) { unsafe { let w = W.as_mut().unwrap(); if hay > 0. { w.ia.forma = Some([xx, yy, xy, c3, s3]); } w.vista = Some(Vista { t, cubo: (hay > 0.).then_some([x, y, 0.]), meta: (mx + my).is_finite().then_some([mx, my]) }); } }
    static mut J: Option<crate::ojo::Ojo> = None;
    /// foto de 160 x 160 a color (en la memoria de `foto(480, 160)`): hay, x, y, xx, yy, xy
    #[no_mangle] pub extern "C" fn objeto() -> *const f64 { unsafe { let o = J.get_or_insert_with(|| crate::ojo::Ojo::lee(include_bytes!("../ojo.bin"))); R[..8].copy_from_slice(&o.mira(&F)); R.as_ptr() } }
    /// juego de los engranes, en grados
    #[no_mangle] pub extern "C" fn juego(g: f64) { unsafe { W.as_mut().unwrap().eng.juego = [g.to_radians(); 5]; } }
    /// 0 nadie, 1 algoritmo, 2 red
    #[no_mangle] pub extern "C" fn recoge(q: f64) { unsafe { let w = W.as_mut().unwrap(); let g = w.esp.salida[0]; w.algo.paso = Paso::Quieto; w.ia.activo = false; w.ia.paso = Paso::Quieto; if q == 1. { w.algo.empieza(w.t, g); } else if q == 2. { w.ia.empieza(w.t, g); } } }
    /// lo que se vio en la foto tomada en t (metros, radianes)
    #[no_mangle] pub extern "C" fn vista(t: f64, hay: f64, x: f64, y: f64, g: f64, hay_meta: f64, mx: f64, my: f64) { unsafe { W.as_mut().unwrap().vista = Some(Vista { t, cubo: (hay > 0.).then_some([x, y, g]), meta: (hay_meta > 0.).then_some([mx, my]) }); } }
    static mut F: Vec<u8> = Vec::new(); static mut R: [f64; 160] = [0.; 160];
    /// memoria para una foto gris de w x h
    #[no_mangle] pub extern "C" fn foto(w: f64, h: f64) -> *mut u8 { unsafe { F.resize((w * h) as usize, 0); F.as_mut_ptr() } }
    /// 0 códigos del borde, 1 hay cubo, 2..5 x y giro, 5 hay meta, 6..8 x y, 8 número de códigos, 9.. id y 4 esquinas de cada uno
    #[no_mangle] pub extern "C" fn mira(w: f64, h: f64, hfov: f64) -> *const f64 { unsafe {
        let e = crate::vista::mira(&F, w as usize, h as usize, hfov); let c = e.cubo.unwrap_or([0.; 3]); let m = e.meta.unwrap_or([0.; 2]);
        R[..9].copy_from_slice(&[e.perimetro as f64, e.cubo.is_some() as u8 as f64, c[0], c[1], c[2], e.meta.is_some() as u8 as f64, m[0], m[1], e.marcas.len().min(16) as f64]);
        for (i, k) in e.marcas.iter().take(16).enumerate() { R[9 + i * 9] = k.id as f64; for j in 0..4 { R[10 + i * 9 + j * 2] = k.esq[j][0]; R[11 + i * 9 + j * 2] = k.esq[j][1]; } }
        R.as_ptr() } }
    /// 1: la orden es giro, distancia, altura, -, dedo. 0: un ángulo por servo.
    #[no_mangle] pub extern "C" fn modo(p: f64) { unsafe { P = p > 0.; } }
    #[no_mangle] pub extern "C" fn altura_max(r: f64) -> f64 { crate::esp32::recorta(r, 1.).1 }
    static mut D: Vec<f32> = Vec::new();
    /// Página «Datos»: decide el maestro (las reglas que imita la red) y se guarda cada decisión, como al juntar la base de datos.
    #[no_mangle] pub extern "C" fn maestro(si: f64) { unsafe { let w = W.as_mut().unwrap(); let si = si > 0.; w.ia.maestro = si; w.ia.guarda = si; w.ia.datos.clear(); w.ia.notas.clear();
        w.ia.redes = if si { None } else { Some(std::sync::Arc::new(Redes::lee(include_bytes!("../red.bin")))) }; } }
    /// Entrega las filas nuevas (23 entradas + 3 decisiones) y dice cuántas son; luego se leen en `datos_ptr`.
    #[no_mangle] pub extern "C" fn datos() -> f64 { unsafe { let w = W.as_mut().unwrap(); D.clear(); for (x, y) in w.ia.datos.drain(..) { D.extend(x); D.extend(y.map(|v| v as f32)); } w.ia.notas.clear(); (D.len() / 26) as f64 } }
    #[no_mangle] pub extern "C" fn datos_ptr() -> *const f32 { unsafe { D.as_ptr() } }
    #[no_mangle] pub extern "C" fn paso() { unsafe {
        let w = W.as_mut().unwrap(); w.boton = E[27] > 0.4; let solo = w.algo.paso == Paso::Quieto && !w.ia.activo; if solo { w.orden = O; w.pinza = P; } let t = w.paso(&E[..5], &E[5..10]); E[10..15].copy_from_slice(&t);
        E[15] = w.amp; E[16] = w.esp.latencia * 1000.; E[17] = w.esp.sin_senal as u8 as f64; E[18] = w.t; E[19..24].copy_from_slice(&w.esp.salida); E[24..27].copy_from_slice(&w.esp.punto); let (p, n, e) = if w.ia.activo { (w.ia.paso, w.ia.intentos, w.ia.error) } else { (w.algo.paso, w.algo.intentos, w.algo.error) }; E[28] = p as u8 as f64; E[29] = n as f64; E[30] = e; if !solo { O = w.orden; P = true; }
    } }
}
