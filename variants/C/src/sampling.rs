use crate::vec3::Vec3;
use std::f64::consts::{FRAC_1_PI, PI};

/// Cosine-weighted direction in local frame (z = normal). pdf = cos(theta)/pi.
#[inline]
pub fn cosine_hemisphere(u1: f64, u2: f64) -> Vec3 {
    let r = u1.sqrt();
    let phi = 2.0 * PI * u2;
    Vec3::new(r * phi.cos(), r * phi.sin(), (1.0 - u1).max(0.0).sqrt())
}

#[inline]
pub fn cosine_pdf(cos_theta: f64) -> f64 { if cos_theta > 0.0 { cos_theta * FRAC_1_PI } else { 0.0 } }

/// Orthonormal basis around a unit normal (Duff et al. 2017, branchless).
pub struct Onb { pub t: Vec3, pub b: Vec3, pub n: Vec3 }
impl Onb {
    pub fn new(n: Vec3) -> Self {
        let sign = 1f64.copysign(n.z);
        let a = -1.0 / (sign + n.z);
        let bb = n.x * n.y * a;
        let t = Vec3::new(1.0 + sign * n.x * n.x * a, sign * bb, -sign * n.x);
        let b = Vec3::new(bb, sign + n.y * n.y * a, -n.y);
        Onb { t, b, n }
    }
    #[inline]
    pub fn local(&self, v: Vec3) -> Vec3 { self.t * v.x + self.b * v.y + self.n * v.z }
}
