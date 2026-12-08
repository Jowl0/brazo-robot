//! Etapa 2: saca la silueta del objeto de una foto sin códigos. Misma red que ia/vision/vision.py.
//! Entra la arena vista desde arriba: 160 x 160 a color, un cuadro de 384 mm. Da lo mismo el lente mientras la foto llegue enderezada.
pub const FOTO: usize = 160; const M: usize = 80; const L: f64 = 0.384;
struct Mapa { c: usize, n: usize, d: Vec<f32> }
pub struct Ojo(pub Vec<f32>);
impl Ojo {
    pub fn lee(b: &[u8]) -> Self { Ojo(b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()) }
    /// Convolución de 3 x 3 seguida de ReLU (si `r`); `s` es el salto y `e` la separación.
    fn conv(&self, o: &mut usize, x: &Mapa, c: usize, s: usize, e: usize, r: bool) -> Mapa {
        let (n, m) = (x.n, x.n / s); let p = &self.0[*o..*o + c * x.c * 9]; *o += c * x.c * 9; let b = &self.0[*o..*o + c]; *o += c; let mut d = vec![0f32; c * m * m];
        for (k, f) in d.chunks_exact_mut(m * m).enumerate() {
            f.fill(b[k]);
            for j in 0..x.c { let g = &x.d[j * n * n..(j + 1) * n * n]; for a in 0..9 {
                let w = p[(k * x.c + j) * 9 + a]; let (dy, dx) = ((a / 3) as isize - 1, (a % 3) as isize - 1); let (dy, dx) = (dy * e as isize, dx * e as isize);
                for y in 0..m { let yy = (y * s) as isize + dy; if yy < 0 || yy >= n as isize { continue; } let g = &g[yy as usize * n..(yy as usize + 1) * n]; let f = &mut f[y * m..(y + 1) * m];
                    let i0 = if dx < 0 { ((-dx) as usize).div_ceil(s) } else { 0 }; let i1 = (((n as isize - dx.max(0)) as usize).div_ceil(s)).min(m); let g = &g[((i0 * s) as isize + dx) as usize..];
                    if s == 1 { for (f, g) in f[i0..i1].iter_mut().zip(g) { *f += w * g; } } else { for (f, g) in f[i0..i1].iter_mut().zip(g.iter().step_by(s)) { *f += w * g; } } }
            } }
            if r { for v in f { *v = v.max(0.); } }
        }
        Mapa { c, n: m, d }
    }
    /// hay, x, y (m), forma xx, yy, xy (m²) y hacia dónde apunta (m³)
    pub fn mira(&self, f: &[u8]) -> [f64; 8] {
        let n = FOTO * FOTO; let mut x = Mapa { c: 3, n: FOTO, d: vec![0.; 3 * n] }; for i in 0..n { for k in 0..3 { x.d[k * n + i] = (f[i * 3 + k] as f32 / 255. - 0.5) * 2.; } }
        let doble = |x: &Mapa| { let n = x.n * 2; let mut d = Vec::with_capacity(x.c * n * n); for k in 0..x.c { for y in 0..n { for i in 0..n { d.push(x.d[(k * x.n + y / 2) * x.n + i / 2]); } } } Mapa { c: x.c, n, d } };
        let suma = |mut a: Mapa, b: &Mapa| { for (a, b) in a.d.iter_mut().zip(&b.d) { *a += b; } a }; let o = &mut 0;
        let a = self.conv(o, &x, 12, 2, 1, true); let b = self.conv(o, &a, 24, 2, 1, true); let b = self.conv(o, &b, 24, 1, 1, true);
        let c = self.conv(o, &b, 48, 2, 1, true); let c = self.conv(o, &c, 48, 1, 1, true); let c = self.conv(o, &c, 48, 1, 2, true);
        let d = suma(self.conv(o, &doble(&c), 24, 1, 1, true), &b); let d = self.conv(o, &d, 24, 1, 1, true);
        let e = suma(self.conv(o, &doble(&d), 12, 1, 1, true), &a); let y = self.conv(o, &e, 1, 1, 1, false).d;
        let (mut g, mut s) = (0, [0f64; 8]); for i in 0..M * M { if y[i] > y[g] { g = i; } } let (cx, cy) = ((g % M) as f64, (g / M) as f64); let e = L / M as f64; let mut q = vec![];
        for i in 0..M * M { let (a, b) = ((i % M) as f64, (i / M) as f64); let p = 1. / (1. + (-y[i] as f64).exp()); if p >= 0.3 && (a - cx).powi(2) + (b - cy).powi(2) < 64. { q.push([p, (a + 0.5) * e - L / 2., L / 2. - (b + 0.5) * e]); } }
        let w: f64 = q.iter().map(|q| q[0]).sum(); if w <= 4. { return s; } s[0] = 1.; for q in &q { s[1] += q[0] * q[1] / w; s[2] += q[0] * q[2] / w; }
        for q in &q { let (a, b) = (q[1] - s[1], q[2] - s[2]); s[3] += q[0] * a * a / w; s[4] += q[0] * b * b / w; s[5] += q[0] * a * b / w; s[6] += q[0] * (a * a * a - 3. * a * b * b) / w; s[7] += q[0] * (3. * a * a * b - b * b * b) / w; }
        for k in 3..5 { s[k] = (0.8445 * s[k] - 4.31e-6).max(5e-6); } s[5] *= 0.791; s[6] *= 0.777; s[7] *= 0.777; s      // la silueta sale borrosa: igual que vision.py
    }
}
