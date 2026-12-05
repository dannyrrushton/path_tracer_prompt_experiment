use crate::camera::Camera;
use crate::rng::Pcg32;
use crate::sampling::{cosine_hemisphere, Onb};
use crate::scene::Scene;
use crate::vec3::{Ray, Vec3};
use rayon::prelude::*;
use std::f64::consts::FRAC_1_PI;

const EPS: f64 = 1e-3;
const MAX_DEPTH: u32 = 50;

/// Path tracer with next-event estimation. Emission is counted only on camera rays;
/// all later light arrives via explicit light sampling, so nothing is double counted.
/// `first`: optional stratified uniforms for the first diffuse vertex ([light u1,u2, bsdf u1,u2]).
pub fn radiance(scene: &Scene, mut ray: Ray, rng: &mut Pcg32, first: Option<[f64; 4]>) -> Vec3 {
    let mut l = Vec3::ZERO;
    let mut beta = Vec3::splat(1.0);
    for depth in 0..MAX_DEPTH {
        let Some(hit) = scene.intersect(&ray, EPS, f64::INFINITY) else { break };
        let obj = &scene.objects[hit.obj];
        let front = hit.n.dot(ray.d) < 0.0;
        if hit.obj == scene.light_idx {
            if depth == 0 && front { l += beta * obj.emission; }
            break;
        }
        let n = if front { hit.n } else { -hit.n };
        let p = ray.at(hit.t);
        let f = obj.albedo * FRAC_1_PI;

        // Next-event estimation: sample a point on the light uniformly by area.
        let u = match (depth, first) {
            (0, Some(u)) => u,
            _ => [rng.next_f64(), rng.next_f64(), rng.next_f64(), rng.next_f64()],
        };
        let lp = scene.light.sample(u[0], u[1]);
        let to_l = lp - p;
        let d2 = to_l.length_squared();
        let dist = d2.sqrt();
        let wi = to_l / dist;
        let cos_s = n.dot(wi);
        let cos_l = -scene.light.n.dot(wi);
        if cos_s > 0.0 && cos_l > 0.0 && !scene.occluded(&Ray::new(p, wi), EPS, dist - EPS) {
            l += beta * f * scene.light_emission * (cos_s * cos_l * scene.light.area / d2);
        }

        // BSDF sampling: cosine-weighted, f*cos/pdf = albedo.
        let onb = Onb::new(n);
        let d = onb.local(cosine_hemisphere(u[2], u[3])).normalize();
        beta *= obj.albedo;
        ray = Ray::new(p, d);

        if depth >= 3 {
            let q = beta.max_component().clamp(0.05, 0.95);
            if rng.next_f64() >= q { break; }
            beta = beta / q;
        }
    }
    l
}

pub fn render(scene: &Scene, cam: &Camera, w: u32, h: u32, spp: u32, seed: u64) -> Vec<u8> {
    let mut buf = vec![0u8; (w * h * 3) as usize];
    buf.par_chunks_mut((w * 3) as usize).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let mut rng = Pcg32::for_pixel(x, y as u32, seed);
            // Jittered m x m strata for first-bounce light/BSDF samples, independently shuffled so the
            // two are not correlated. Samples beyond m*m use plain random numbers.
            let m = (spp as f64).sqrt() as u32;
            let mut perm_l: Vec<u32> = (0..m * m).collect();
            let mut perm_b: Vec<u32> = (0..m * m).collect();
            shuffle(&mut perm_l, &mut rng);
            shuffle(&mut perm_b, &mut rng);
            let mut sum = Vec3::ZERO;
            for i in 0..spp {
                let s = (x as f64 + rng.next_f64()) / w as f64;
                let t = 1.0 - (y as f64 + rng.next_f64()) / h as f64;
                let first = (i < m * m).then(|| {
                    let (a, b) = (perm_l[i as usize], perm_b[i as usize]);
                    let st = |k: u32, r: &mut Pcg32| ((k % m) as f64 + r.next_f64()) / m as f64;
                    let st2 = |k: u32, r: &mut Pcg32| ((k / m) as f64 + r.next_f64()) / m as f64;
                    [st(a, &mut rng), st2(a, &mut rng), st(b, &mut rng), st2(b, &mut rng)]
                });
                let c = radiance(scene, cam.ray(s, t), &mut rng, first);
                if c.is_finite() { sum += c; }
            }
            let c = sum / spp as f64;
            let enc = |v: f64| (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0 + 0.5) as u8;
            let i = (x * 3) as usize;
            row[i] = enc(c.x);
            row[i + 1] = enc(c.y);
            row[i + 2] = enc(c.z);
        }
    });
    buf
}

fn shuffle(v: &mut [u32], rng: &mut Pcg32) {
    for i in (1..v.len()).rev() {
        let j = (rng.next_u32() as usize) % (i + 1);
        v.swap(i, j);
    }
}
