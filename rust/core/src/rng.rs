use serde::{Deserialize, Serialize};
/// Small xorshift RNG (no dependencies, deterministic when seeded).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self { Rng(seed | 1) }
    pub fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// uniform in [a,b)
    pub fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    /// ~N(0,1) via sum of 4 uniforms (same as JS RG)
    pub fn gauss(&mut self) -> f64 { ((0..4).map(|_| self.u()).sum::<f64>() - 2.0) * 1.732 }
    /// per-view noise factor (JS RN with default variance)
    pub fn noise(&mut self) -> f64 { (self.gauss() * 0.2 - 0.02).exp() }
}
