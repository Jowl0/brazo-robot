//! Medidas del brazo (base, hombro, codo, muñeca, dedo).
pub const N: usize = 5;
/// Cinemática inversa con la pinza hacia abajo. r y z en metros, del centro del objeto.
pub fn alcanza(r: f64, z: f64) -> Option<[f64; 3]> {
    let h = z + 0.064 - 0.084; let l = 0.09; let c = (r * r + h * h - 2. * l * l) / (2. * l * l);
    if c.abs() > 1. { return None; }
    let e = -c.acos(); let s = h.atan2(r) - (l * e.sin()).atan2(l + l * e.cos());
    Some([s, e, -std::f64::consts::FRAC_PI_2 - s - e])
}
