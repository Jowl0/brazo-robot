/// Azar reproducible.
#[derive(Clone)]
pub struct Azar(pub u64);
impl Azar {
    pub fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn exp(&mut self, media: f64) -> f64 { -media * (1. - self.u()).ln() }
}
