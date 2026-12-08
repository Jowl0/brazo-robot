//! El brazo y el cubo en MuJoCo, manejados por el mismo control que usará la ESP32.
use crate::{brazo::N, control::*};
use std::{ffi::{c_char, c_void, CString}, slice::{from_raw_parts, from_raw_parts_mut}};
type P = *mut c_void;
extern "C" {
    fn b_modelo(f: *const c_char) -> P; fn b_datos(m: P) -> P; fn b_borra(d: P); fn b_paso(m: P, d: P); fn b_adelante(m: P, d: P);
    fn b_qpos(d: P) -> *mut f64; fn b_qvel(d: P) -> *mut f64; fn b_fuerza(d: P) -> *mut f64; fn b_boton(d: P) -> f64; fn b_choque(m: P, d: P) -> f64;
}
/// Forma y masas: se comparte entre todos los brazos simulados.
pub struct Modelo(P);
unsafe impl Sync for Modelo {} unsafe impl Send for Modelo {}
impl Modelo { pub fn lee(f: &str) -> Self { let c = CString::new(f).unwrap(); let m = unsafe { b_modelo(c.as_ptr()) }; assert!(!m.is_null(), "no se pudo leer {f}"); Modelo(m) } }
pub struct Mundo<'a> { m: &'a Modelo, d: P, pub c: Control }
unsafe impl Send for Mundo<'_> {}
impl Drop for Mundo<'_> { fn drop(&mut self) { unsafe { b_borra(self.d) } } }
impl<'a> Mundo<'a> {
    pub fn nuevo(m: &'a Modelo, semilla: u64) -> Self {
        let mut w = Mundo { m, d: unsafe { b_datos(m.0) }, c: Control::nuevo(semilla) };
        w.q_mut()[..N].copy_from_slice(&inicio()); unsafe { b_adelante(m.0, w.d) } w
    }
    /// 5 juntas, luego posición (3) y giro (4) del cubo
    pub fn q(&self) -> &[f64] { unsafe { from_raw_parts(b_qpos(self.d), 12) } }
    pub fn q_mut(&mut self) -> &mut [f64] { unsafe { from_raw_parts_mut(b_qpos(self.d), 12) } }
    pub fn v(&self) -> &[f64] { unsafe { from_raw_parts(b_qvel(self.d), 11) } }
    /// el microswitch se aprieta con 0.4 N
    pub fn boton(&self) -> bool { unsafe { b_boton(self.d) > 0.4 } }
    /// qué tanto se encima el brazo con la arena o consigo mismo (m)
    pub fn choque(&self) -> f64 { unsafe { b_choque(self.m.0, self.d) } }
    pub fn cubo(&self) -> [f64; 3] { let q = self.q(); [q[5], q[6], q[7]] }
    pub fn pon_cubo(&mut self, r: f64, az: f64, z: f64, giro: f64) {
        self.q_mut()[5..12].copy_from_slice(&[r * az.cos(), r * az.sin(), z, (giro / 2.).cos(), 0., 0., (giro / 2.).sin()]);
        unsafe { from_raw_parts_mut(b_qvel(self.d).add(5), 6).fill(0.) }
    }
    pub fn paso(&mut self) {
        let (q, v) = unsafe { (from_raw_parts(b_qpos(self.d), N), from_raw_parts(b_qvel(self.d), N)) }; let t = self.c.paso(q, v);
        unsafe { from_raw_parts_mut(b_fuerza(self.d), N).copy_from_slice(&t); b_paso(self.m.0, self.d) }
    }
    pub fn pasos(&mut self, n: usize) { for _ in 0..n { self.paso() } }
}
