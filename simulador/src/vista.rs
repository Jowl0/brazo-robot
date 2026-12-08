//! Lo que ve el teléfono: busca los códigos en la foto y saca dónde están el cubo y la meta.
use crate::codigos::CODIGOS;
use std::f64::consts::PI;
type P = [f64; 2];
#[derive(Clone, Debug)] pub struct Marca { pub id: u8, pub esq: [P; 4] }
#[derive(Clone, Debug, Default)] pub struct Escena { pub marcas: Vec<Marca>, pub cubo: Option<[f64; 3]>, pub meta: Option<P>, pub perimetro: usize }
/// Busca códigos en una imagen gris de w x h.
pub fn marcas(g: &[u8], w: usize, h: usize) -> Vec<Marca> {
    // 1. negro = más oscuro que su alrededor
    let mut s = vec![0u32; (w + 1) * (h + 1)];
    for y in 0..h { let mut f = 0u32; for x in 0..w { f += g[y * w + x] as u32; s[(y + 1) * (w + 1) + x + 1] = s[y * (w + 1) + x + 1] + f; } }
    let k = (w / 40).max(8); let mut neg = vec![false; w * h];
    for y in 0..h { let (a, b) = (y.saturating_sub(k), (y + k + 1).min(h)); for x in 0..w { let (c, d) = (x.saturating_sub(k), (x + k + 1).min(w));
        let m = (s[b * (w + 1) + d] + s[a * (w + 1) + c] - s[a * (w + 1) + d] - s[b * (w + 1) + c]) / ((b - a) * (d - c)) as u32; neg[y * w + x] = (g[y * w + x] as u32) + 12 < m; } }
    // 2. manchas negras; el contorno de un código es un cuadro
    let mut vis = vec![false; w * h]; let mut pila: Vec<usize> = vec![]; let mut r: Vec<Marca> = vec![]; let lmin = w as f64 / 160.;
    for i0 in 0..w * h { if !neg[i0] || vis[i0] { continue; }
        pila.clear(); pila.push(i0); vis[i0] = true; let mut bor: Vec<P> = vec![]; let mut n = 0; let mut toca = false;
        while let Some(i) = pila.pop() { n += 1; let (x, y) = (i % w, i / w); if x == 0 || y == 0 || x == w - 1 || y == h - 1 { toca = true; continue; }
            let v = [i - 1, i + 1, i - w, i + w]; if v.iter().any(|&j| !neg[j]) { bor.push([x as f64, y as f64]); }
            for j in v { if neg[j] && !vis[j] { vis[j] = true; pila.push(j); } } }
        if toca || (n as f64) < lmin * lmin * 0.4 || n > w * h / 20 { continue; }
        let Some(e) = cuadro(&bor, lmin) else { continue }; let Some(e) = afina(g, w, h, e) else { continue };
        if let Some(m) = lee(g, w, h, e) { r.push(m); } }
    r
}
fn cruz(a: P, b: P, c: P) -> f64 { (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) }
fn area(e: &[P]) -> f64 { (0..e.len()).map(|i| { let (a, b) = (e[i], e[(i + 1) % e.len()]); a[0] * b[1] - a[1] * b[0] }).sum::<f64>() / 2. }
fn dist(a: P, b: P) -> f64 { (a[0] - b[0]).hypot(a[1] - b[1]) }
fn cuadro(b: &[P], lmin: f64) -> Option<[P; 4]> {
    if b.len() < 12 { return None; }
    let mut v = b.to_vec(); v.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1]))); let mut c: Vec<P> = vec![];      // envolvente
    for pasada in 0..2 { let ini = c.len(); let it: Box<dyn Iterator<Item = &P>> = if pasada == 0 { Box::new(v.iter()) } else { Box::new(v.iter().rev()) };
        for &p in it { while c.len() >= ini + 2 && cruz(c[c.len() - 2], c[c.len() - 1], p) <= 0. { c.pop(); } c.push(p); } c.pop(); }
    if c.len() < 4 { return None; }
    let (mut q, mut mejor) = ((0, 0), 0.); for i in 0..c.len() { for j in i + 1..c.len() { let d = dist(c[i], c[j]); if d > mejor { mejor = d; q = (i, j); } } }
    let lejos = |a: usize, b: usize, s: f64| (0..c.len()).map(|i| (s * cruz(c[a], c[b], c[i]), i)).max_by(|x, y| x.0.total_cmp(&y.0)).unwrap();
    let (u, t) = (lejos(q.0, q.1, 1.), lejos(q.0, q.1, -1.)); if u.0 <= 0. || t.0 <= 0. { return None; }
    let e = [c[q.0], c[t.1], c[q.1], c[u.1]]; let a = area(&e); if a < lmin * lmin || a < 0.82 * area(&c) { return None; }
    if (0..4).any(|i| dist(e[i], e[(i + 1) % 4]) < 0.55 * a.sqrt()) { return None; }
    Some(e)
}
fn luz(g: &[u8], w: usize, h: usize, p: P) -> Option<f64> {
    if p[0] < 0. || p[1] < 0. || p[0] >= w as f64 - 1. || p[1] >= h as f64 - 1. { return None; }
    let (x, y) = (p[0] as usize, p[1] as usize); let (u, v) = (p[0] - x as f64, p[1] - y as f64); let q = |i: usize| g[i] as f64; let i = y * w + x;
    Some((q(i) * (1. - u) + q(i + 1) * u) * (1. - v) + (q(i + w) * (1. - u) + q(i + w + 1) * u) * v)
}
/// Ajusta cada lado al punto exacto donde cambia de negro a blanco y cruza los lados.
fn afina(g: &[u8], w: usize, h: usize, mut e: [P; 4]) -> Option<[P; 4]> {
    for vuelta in 0..2 { let mut rec = [([0.; 2], [0.; 2]); 4]; let alc = if vuelta == 0 { 3.0 } else { 2.0 };
        for i in 0..4 { let (a, b) = (e[i], e[(i + 1) % 4]); let l = dist(a, b); let d = [(b[0] - a[0]) / l, (b[1] - a[1]) / l]; let n = [d[1], -d[0]]; let mut pts: Vec<P> = vec![];
            for k in 0..16 { let t = l * (0.12 + 0.76 * k as f64 / 15.); let c = [a[0] + d[0] * t, a[1] + d[1] * t]; let (mut sp, mut sg) = (0., 0.); let mut s = -alc;
                while s < alc { let f = |s: f64| luz(g, w, h, [c[0] + n[0] * s, c[1] + n[1] * s]); let gr = (f(s + 0.5)? - f(s - 0.5)?).max(0.); let gr = gr * gr; sg += gr; sp += gr * s; s += 0.25; }
                if sg > 50. { let s = sp / sg; pts.push([c[0] + n[0] * s, c[1] + n[1] * s]); } }
            if pts.len() < 8 { return None; }
            let m = pts.iter().fold([0.; 2], |m, p| [m[0] + p[0] / pts.len() as f64, m[1] + p[1] / pts.len() as f64]); let (mut xx, mut xy, mut yy) = (0., 0., 0.);
            for p in &pts { let (x, y) = (p[0] - m[0], p[1] - m[1]); xx += x * x; xy += x * y; yy += y * y; }
            let t = 0.5 * (2. * xy).atan2(xx - yy); rec[i] = (m, [t.cos(), t.sin()]); }
        for i in 0..4 { let ((p, d), (q, f)) = (rec[(i + 3) % 4], rec[i]); let det = d[0] * f[1] - d[1] * f[0]; if det.abs() < 0.2 { return None; }
            let t = ((q[0] - p[0]) * f[1] - (q[1] - p[1]) * f[0]) / det; let n = [p[0] + d[0] * t, p[1] + d[1] * t]; if dist(n, e[i]) > 6. { return None; } e[i] = n; } }
    Some(e)
}
fn lee(g: &[u8], w: usize, h: usize, e: [P; 4]) -> Option<Marca> {
    let hm = homografia(&[[0., 0.], [6., 0.], [6., 6.], [0., 6.]], &e)?; let mut c = [[0.; 6]; 6]; let (mut lo, mut hi) = (255f64, 0f64);
    for y in 0..6 { for x in 0..6 { let mut s = 0.; for (u, v) in [(0.3, 0.3), (0.7, 0.3), (0.5, 0.5), (0.3, 0.7), (0.7, 0.7)] { s += luz(g, w, h, aplica(&hm, [x as f64 + u, y as f64 + v]))? / 5.; } c[y][x] = s; lo = lo.min(s); hi = hi.max(s); } }
    if hi - lo < 40. { return None; } let um = (lo + hi) / 2.; let mut mal = 0;
    for i in 0..6 { for p in [(0, i), (5, i), (i, 0), (i, 5)] { if c[p.0][p.1] > um { mal += 1; } } } if mal > 1 { return None; }
    for r in 0..4 { let mut b = 0u16; for y in 0..4usize { for x in 0..4usize { let (yy, xx) = match r { 0 => (y, x), 1 => (x, 3 - y), 2 => (3 - y, 3 - x), _ => (3 - x, y) }; b = b << 1 | (c[yy + 1][xx + 1] > um) as u16; } }
        if let Some(m) = CODIGOS.iter().find(|m| m.1 == b) { let mut q = [[0.; 2]; 4]; for i in 0..4 { q[i] = e[(i + r) % 4]; } return Some(Marca { id: m.0, esq: q }); } }
    None
}
type H = [f64; 9];
fn aplica(m: &H, p: P) -> P { let d = m[6] * p[0] + m[7] * p[1] + m[8]; [(m[0] * p[0] + m[1] * p[1] + m[2]) / d, (m[3] * p[0] + m[4] * p[1] + m[5]) / d] }
fn resuelve<const N: usize>(mut a: [[f64; N]; N], mut b: [f64; N]) -> Option<[f64; N]> {
    for k in 0..N { let p = (k..N).max_by(|&i, &j| a[i][k].abs().total_cmp(&a[j][k].abs()))?; if a[p][k].abs() < 1e-12 { return None; } a.swap(k, p); b.swap(k, p);
        for i in k + 1..N { let f = a[i][k] / a[k][k]; for j in k..N { a[i][j] -= f * a[k][j]; } b[i] -= f * b[k]; } }
    for k in (0..N).rev() { for j in k + 1..N { b[k] -= a[k][j] * b[j]; } b[k] /= a[k][k]; } Some(b)
}
fn homografia(o: &[P], q: &[P]) -> Option<H> {
    let (mut a, mut b) = ([[0.; 8]; 8], [0.; 8]);
    for (p, s) in o.iter().zip(q) { for (f, v) in [([p[0], p[1], 1., 0., 0., 0., -s[0] * p[0], -s[0] * p[1]], s[0]), ([0., 0., 0., p[0], p[1], 1., -s[1] * p[0], -s[1] * p[1]], s[1])] {
        for i in 0..8 { b[i] += f[i] * v; for j in 0..8 { a[i][j] += f[i] * f[j]; } } } }
    let x = resuelve(a, b)?; Some([x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7], 1.])
}
/// Cámara: giro (vector) y posición, a partir de los códigos del borde, que no se mueven.
fn rot(v: [f64; 3]) -> [[f64; 3]; 3] { let t = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-12); let [x, y, z] = v.map(|a| a / t); let (s, c) = t.sin_cos(); let u = 1. - c;
    [[u * x * x + c, u * x * y - s * z, u * x * z + s * y], [u * x * y + s * z, u * y * y + c, u * y * z - s * x], [u * x * z - s * y, u * y * z + s * x, u * z * z + c]] }
fn proy(p: &[f64; 6], f: f64, c: P, o: [f64; 3]) -> P { let r = rot([p[0], p[1], p[2]]); let q = [0, 1, 2].map(|i| r[i][0] * o[0] + r[i][1] * o[1] + r[i][2] * o[2] + p[3 + i]); [f * q[0] / q[2] + c[0], f * q[1] / q[2] + c[1]] }
fn camara(o: &[P], q: &[P], f: f64, c: P) -> Option<([f64; 6], f64)> {
    let n: Vec<P> = q.iter().map(|p| [(p[0] - c[0]) / f, (p[1] - c[1]) / f]).collect(); let o1: Vec<P> = o.iter().map(|p| [p[0] * 10., p[1] * 10.]).collect();
    let h = homografia(&o1, &n)?; let h = [h[0] * 10., h[1] * 10., h[2], h[3] * 10., h[4] * 10., h[5], h[6] * 10., h[7] * 10., h[8]];
    let l = ((h[0] * h[0] + h[3] * h[3] + h[6] * h[6]).sqrt() + (h[1] * h[1] + h[4] * h[4] + h[7] * h[7]).sqrt()) / 2.; let h = h.map(|x| x / l);
    let a = [h[0], h[3], h[6]]; let la = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt(); let a = a.map(|x| x / la); let b = [h[1], h[4], h[7]]; let d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let b = [0, 1, 2].map(|i| b[i] - d * a[i]); let lb = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt(); let b = b.map(|x| x / lb); let z = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    // matriz -> vector de giro, por cuaternión (aguanta giros de media vuelta)
    let m = [[a[0], b[0], z[0]], [a[1], b[1], z[1]], [a[2], b[2], z[2]]]; let t = m[0][0] + m[1][1] + m[2][2];
    let mut k = if t > 0. { [t + 1., m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]] } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] { [m[2][1] - m[1][2], 1. + m[0][0] - m[1][1] - m[2][2], m[0][1] + m[1][0], m[0][2] + m[2][0]] }
        else if m[1][1] > m[2][2] { [m[0][2] - m[2][0], m[0][1] + m[1][0], 1. + m[1][1] - m[0][0] - m[2][2], m[1][2] + m[2][1]] } else { [m[1][0] - m[0][1], m[0][2] + m[2][0], m[1][2] + m[2][1], 1. + m[2][2] - m[0][0] - m[1][1]] };
    let l = k.iter().map(|x| x * x).sum::<f64>().sqrt(); k = k.map(|x| x / l); let s = (k[1] * k[1] + k[2] * k[2] + k[3] * k[3]).sqrt(); let an = 2. * s.atan2(k[0]); let e = if s > 1e-9 { an / s } else { 2. };
    let mut p = [k[1] * e, k[2] * e, k[3] * e, h[2], h[5], h[8]];
    for _ in 0..8 { let (mut aa, mut bb) = ([[0.; 6]; 6], [0.; 6]);                     // ajuste fino
        for (o, q) in o.iter().zip(q) { let o = [o[0], o[1], 0.]; let r0 = proy(&p, f, c, o); let mut j = [[0.; 6]; 2]; for i in 0..6 { let mut d = p; d[i] += 1e-6; let r = proy(&d, f, c, o); for k in 0..2 { j[k][i] = (r[k] - r0[k]) / 1e-6; } }
            for k in 0..2 { for i in 0..6 { bb[i] += j[k][i] * (q[k] - r0[k]); for l in 0..6 { aa[i][l] += j[k][i] * j[k][l]; } } } }
        for i in 0..6 { aa[i][i] *= 1. + 1e-9; } let d = resuelve(aa, bb)?; for i in 0..6 { p[i] += d[i]; } }
    let err = o.iter().zip(q).map(|(o, q)| dist(proy(&p, f, c, [o[0], o[1], 0.]), *q)).fold(0., f64::max); Some((p, err))
}
const PISO: f64 = 0.008; const ALTO: f64 = 0.038; const RM: f64 = 0.167;
/// hfov: qué tan abierto ve el lente a lo ancho, en radianes (*) se mide con el teléfono real.
pub fn mira(g: &[u8], w: usize, h: usize, hfov: f64) -> Escena {
    let m = marcas(g, w, h); let f = w as f64 / 2. / (hfov / 2.).tan(); let c = [w as f64 / 2., h as f64 / 2.]; let mut e = Escena::default();
    let cen = |m: &Marca| { let (a, b, c, d) = (m.esq[0], m.esq[2], m.esq[1], m.esq[3]); let (u, v) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]); let t = ((c[0] - a[0]) * v[1] - (c[1] - a[1]) * v[0]) / (u[0] * v[1] - u[1] * v[0]); [a[0] + u[0] * t, a[1] + u[1] * t] };
    let (mut o, mut q) = (vec![], vec![]); for x in m.iter().filter(|x| (10..18).contains(&x.id)) { let a = (x.id - 10) as f64 * PI / 4.; o.push([RM * a.cos(), RM * a.sin()]); q.push(cen(x)); }
    e.perimetro = o.len();
    if o.len() >= 4 { if let Some((p, err)) = camara(&o, &q, f, c) { if err < w as f64 / 160. {
        let r = rot([p[0], p[1], p[2]]); let t = |v: [f64; 3]| [0, 1, 2].map(|j| r[0][j] * v[0] + r[1][j] * v[1] + r[2][j] * v[2]); let k = t([-p[3], -p[4], -p[5]]);
        let plano = |q: P, z: f64| { let d = t([(q[0] - c[0]) / f, (q[1] - c[1]) / f, 1.]); let s = (z - PISO - k[2]) / d[2]; [k[0] + d[0] * s, k[1] + d[1] * s] };
        if let Some(x) = m.iter().filter(|x| x.id < 6).max_by(|a, b| area(&a.esq).total_cmp(&area(&b.esq))) { let a = cen(x); let a = plano(a, ALTO); let (u, v) = (plano(x.esq[0], ALTO), plano(x.esq[1], ALTO)); let g = (v[1] - u[1]).atan2(v[0] - u[0]); e.cubo = Some([a[0], a[1], (g + PI / 4.).rem_euclid(PI / 2.) - PI / 4.]); }
        e.meta = m.iter().find(|x| x.id == 20).map(|x| plano(cen(x), PISO));
    } } }
    e.marcas = m; e
}
