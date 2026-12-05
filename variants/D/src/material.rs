//! Materials: Lambertian BSDF + emission.
//! OWNER: shader. Signatures are fixed by INTERFACES.md.

use crate::math::{Onb, Rng, Vec3, INV_PI, PI};

/// Lambertian reflector with optional emission. Every surface in the scene is one of these.
#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub albedo: Vec3,
    /// Radiance emitted from the FRONT face only (Vec3::ZERO for non-emitters).
    pub emission: Vec3,
}

/// Result of importance-sampling the BSDF.
#[derive(Clone, Copy, Debug)]
pub struct BsdfSample {
    /// Unit incident direction (toward the next vertex), world space, same hemisphere as n.
    pub wi: Vec3,
    /// BSDF value f(wo, wi) = albedo / pi.
    pub f: Vec3,
    /// Solid-angle pdf = cos(theta_i) / pi. Always > 0 for returned samples.
    pub pdf: f64,
}

impl Material {
    pub fn lambertian(albedo: Vec3) -> Material {
        Material { albedo, emission: Vec3::ZERO }
    }
    /// Emitter; the light in the Cornell scene uses albedo 0.78 (or any) + emission (15,15,15).
    pub fn emissive(albedo: Vec3, emission: Vec3) -> Material {
        Material { albedo, emission }
    }
    /// f(wo, wi). `n` is the hit normal (faces wo). Returns ZERO if wi is below the surface.
    pub fn eval(&self, n: Vec3, _wo: Vec3, wi: Vec3) -> Vec3 {
        if n.dot(wi) > 0.0 {
            self.albedo * INV_PI
        } else {
            Vec3::ZERO
        }
    }
    /// Cosine-weighted hemisphere sample around n. None only on degenerate input
    /// (e.g. pdf would be 0).
    pub fn sample(&self, n: Vec3, _wo: Vec3, rng: &mut Rng) -> Option<BsdfSample> {
        // Malley's method: uniform disk sample projected to the hemisphere.
        let r1 = rng.next_f64();
        let r2 = rng.next_f64();
        let phi = 2.0 * PI * r1;
        let r = r2.sqrt();
        let z = (1.0 - r2).max(0.0).sqrt();
        let local = Vec3::new(r * phi.cos(), r * phi.sin(), z);
        let wi = Onb::from_w(n).to_world(local).normalize();
        let cos = n.dot(wi);
        let pdf = cos.max(0.0) * INV_PI;
        if !(pdf > 1e-12) || !wi.is_finite() {
            return None;
        }
        Some(BsdfSample { wi, f: self.albedo * INV_PI, pdf })
    }
    /// Solid-angle pdf of `sample` producing wi: max(0, n.wi) / pi.
    pub fn pdf(&self, n: Vec3, _wo: Vec3, wi: Vec3) -> f64 {
        n.dot(wi).max(0.0) * INV_PI
    }
    /// Emitted radiance toward the viewer. `front_face` comes from Hit::front_face.
    /// Returns `emission` if front_face, else ZERO.
    pub fn emitted(&self, front_face: bool) -> Vec3 {
        if front_face {
            self.emission
        } else {
            Vec3::ZERO
        }
    }
    pub fn is_emissive(&self) -> bool {
        !self.emission.is_zero()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lambertian_basics() {
        let m = Material::lambertian(Vec3::splat(0.5));
        assert!(!m.is_emissive());
        let n = Vec3::new(0.0, 1.0, 0.0);
        assert!(m.eval(n, n, -n).is_zero());
        assert!((m.eval(n, n, n).x - 0.5 / PI).abs() < 1e-12);
        assert!((m.pdf(n, n, n) - INV_PI).abs() < 1e-12);
        assert_eq!(m.pdf(n, n, -n), 0.0);
        let e = Material::emissive(Vec3::ONE, Vec3::splat(15.0));
        assert!(e.is_emissive());
        assert!(e.emitted(false).is_zero());
        assert_eq!(e.emitted(true).x, 15.0);
    }

    #[test]
    fn sample_consistent_and_cosine_weighted() {
        let m = Material::lambertian(Vec3::splat(0.73));
        let n = Vec3::new(0.3, -0.8, 0.5).normalize();
        let mut rng = Rng::new(7, 1);
        let count = 100_000;
        let mut mean_cos = 0.0;
        for _ in 0..count {
            let s = m.sample(n, n, &mut rng).expect("sample");
            assert!((s.wi.length() - 1.0).abs() < 1e-9);
            let c = n.dot(s.wi);
            assert!(c > 0.0);
            assert!((s.pdf - m.pdf(n, n, s.wi)).abs() < 1e-9);
            // throughput == albedo
            let beta = s.f * c / s.pdf;
            assert!((beta.x - 0.73).abs() < 1e-9);
            mean_cos += c;
        }
        mean_cos /= count as f64;
        // E[cos] under cos/pi pdf = 2/3
        assert!((mean_cos - 2.0 / 3.0).abs() < 0.01, "{mean_cos}");
    }
}
