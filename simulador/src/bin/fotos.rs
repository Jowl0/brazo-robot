//! Lee fotos grises por la entrada (ancho, alto y bytes) y dice lo que ve. Uso: fotos <hfov en grados>
use std::io::Read;
fn main() {
    let f: f64 = std::env::args().nth(1).map_or(65., |x| x.parse().unwrap()); let mut e = std::io::stdin().lock(); let mut c = [0u8; 8];
    while e.read_exact(&mut c).is_ok() { let (w, h) = (u32::from_le_bytes(c[..4].try_into().unwrap()) as usize, u32::from_le_bytes(c[4..].try_into().unwrap()) as usize);
        let mut g = vec![0; w * h]; e.read_exact(&mut g).unwrap(); let t = std::time::Instant::now(); let v = brazo_sim::vista::mira(&g, w, h, f.to_radians()); let ms = t.elapsed().as_secs_f64() * 1e3;
        let k = v.cubo.unwrap_or([9.; 3]); println!("{} {:.5} {:.5} {:.4} {} {ms:.1}", v.perimetro, k[0], k[1], k[2], v.meta.is_some() as u8); }
}
