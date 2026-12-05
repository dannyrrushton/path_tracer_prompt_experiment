/// PCG32 (XSH-RR variant). Small, fast, seedable; one instance per pixel.
#[derive(Clone)]
pub struct Pcg32 { state: u64, inc: u64 }

impl Pcg32 {
    pub fn new(seed: u64, stream: u64) -> Self {
        let mut r = Pcg32 { state: 0, inc: (stream << 1) | 1 };
        r.next_u32();
        r.state = r.state.wrapping_add(seed);
        r.next_u32();
        r
    }
    /// Seed from pixel coordinates and a global seed (hashed so neighbouring pixels decorrelate).
    pub fn for_pixel(x: u32, y: u32, seed: u64) -> Self {
        let h = splitmix64(((y as u64) << 32 | x as u64) ^ splitmix64(seed));
        Pcg32::new(h, splitmix64(h))
    }
    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(6364136223846793005).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }
    /// Uniform in [0, 1).
    #[inline]
    pub fn next_f64(&mut self) -> f64 { self.next_u32() as f64 * (1.0 / 4294967296.0) }
}

fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}
