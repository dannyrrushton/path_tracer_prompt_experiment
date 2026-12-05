//! Camera, path-tracing integrator (NEE + RR), parallel render loop, PNG output, CLI parsing.
//! OWNER: integrator. Signatures are fixed by INTERFACES.md; implement the `todo!()` bodies.

use crate::geometry::Scene;
use crate::math::{Ray, Rng, Vec3, EPS};
use rayon::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Args {
    pub width: u32,
    pub height: u32,
    pub spp: u32,
    pub out: String,
    pub seed: u64,
}

impl Default for Args {
    fn default() -> Args {
        Args { width: 512, height: 512, spp: 64, out: "out.png".to_string(), seed: 0 }
    }
}

/// Parse `--width W --height H --spp N --out FILE.png [--seed S]` from an iterator of
/// arguments EXCLUDING the program name. Unknown/malformed args -> Err(message).
pub fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<Args, String> {
    let mut a = Args::default();
    let mut it = args.into_iter();
    while let Some(flag) = it.next() {
        let mut val = || it.next().ok_or_else(|| format!("missing value for {flag}"));
        fn num<T: std::str::FromStr>(flag: &str, v: String) -> Result<T, String> {
            v.parse::<T>().map_err(|_| format!("invalid value for {flag}: {v}"))
        }
        match flag.as_str() {
            "--width" => a.width = num(&flag, val()?)?,
            "--height" => a.height = num(&flag, val()?)?,
            "--spp" => a.spp = num(&flag, val()?)?,
            "--seed" => a.seed = num(&flag, val()?)?,
            "--out" => a.out = val()?,
            _ => return Err(format!("unknown argument: {flag}")),
        }
    }
    if a.width == 0 || a.height == 0 || a.spp == 0 {
        return Err("width, height and spp must be > 0".to_string());
    }
    Ok(a)
}

/// Pinhole camera. Basis: w = normalize(lookfrom - lookat), u = normalize(vup x w), v = w x u.
/// With the Cornell camera, u = (-1,0,0): image-right is world -x, so the red wall (x=555)
/// appears on the left.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub origin: Vec3,
    pub lower_left: Vec3,
    pub horizontal: Vec3,
    pub vertical: Vec3,
}

impl Camera {
    pub fn new(lookfrom: Vec3, lookat: Vec3, vup: Vec3, vfov_deg: f64, aspect: f64) -> Camera {
        let h = (vfov_deg.to_radians() / 2.0).tan();
        let vh = 2.0 * h;
        let vw = aspect * vh;
        let w = (lookfrom - lookat).normalize();
        let u = vup.cross(w).normalize();
        let v = w.cross(u);
        let horizontal = u * vw;
        let vertical = v * vh;
        let lower_left = lookfrom - horizontal / 2.0 - vertical / 2.0 - w;
        Camera { origin: lookfrom, lower_left, horizontal, vertical }
    }
    /// The spec's Cornell camera: (278,278,-800) -> (278,278,0), up +y, vfov 40.
    pub fn cornell(aspect: f64) -> Camera {
        Camera::new(
            Vec3::new(278.0, 278.0, -800.0),
            Vec3::new(278.0, 278.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            40.0,
            aspect,
        )
    }
    /// s in [0,1] left->right, t in [0,1] BOTTOM->top. Returns unit-direction ray.
    pub fn get_ray(&self, s: f64, t: f64) -> Ray {
        let d = self.lower_left + self.horizontal * s + self.vertical * t - self.origin;
        Ray::new(self.origin, d.normalize())
    }
}

pub const MAX_DEPTH: u32 = 50;
pub const RR_START_DEPTH: u32 = 3;

/// Estimate incoming radiance along a camera ray (linear RGB, may exceed 1).
/// Must never return NaN/inf (sanitize to ZERO).
pub fn radiance(scene: &Scene, ray: Ray, rng: &mut Rng) -> Vec3 {
    let mut l = Vec3::ZERO;
    let mut beta = Vec3::ONE;
    let mut ray = ray;
    let mut depth: u32 = 0;
    while depth < MAX_DEPTH {
        let t_min = if depth == 0 { 0.0 } else { EPS };
        let hit = match scene.hit(&ray, t_min, f64::INFINITY) {
            Some(h) => h,
            None => break,
        };
        let mat = scene.material(hit.mat);
        if depth == 0 {
            l += beta * mat.emitted(hit.front_face);
        }
        let wo = -ray.dir;
        let n = hit.n;

        // Next-event estimation toward the area light.
        let ls = scene.light.sample(rng);
        let d = ls.p - hit.p;
        let dist2 = d.length_squared();
        if dist2 > 0.0 && ls.pdf_area > 0.0 {
            let dist = dist2.sqrt();
            let wi = d / dist;
            let cos_l = ls.n.dot(-wi);
            let cos_s = n.dot(wi);
            if cos_l > 0.0 && cos_s > 0.0 {
                let shadow = Ray::new(hit.p, wi);
                if !scene.occluded(&shadow, EPS, dist - EPS) {
                    let f = mat.eval(n, wo, wi);
                    l += beta * f * ls.emission * (cos_s * cos_l / (dist2 * ls.pdf_area));
                }
            }
        }

        // BSDF sampling for the next bounce.
        let bs = match mat.sample(n, wo, rng) {
            Some(b) => b,
            None => break,
        };
        let cos = n.dot(bs.wi).abs();
        beta = beta * bs.f * (cos / bs.pdf);
        if !beta.is_finite() || beta.is_zero() {
            break;
        }
        depth += 1;
        if depth >= RR_START_DEPTH {
            let p = beta.max_component().clamp(0.05, 0.95);
            if rng.next_f64() >= p {
                break;
            }
            beta = beta / p;
        }
        ray = Ray::new(hit.p, bs.wi);
    }
    if l.is_finite() {
        l
    } else {
        Vec3::ZERO
    }
}

/// Render the image. Returns `width*height` linear-RGB averages, row-major, row 0 = TOP.
/// Parallel over rows with rayon; one Rng per pixel via Rng::for_pixel(seed, x, y, width).
pub fn render(scene: &Scene, cam: &Camera, width: u32, height: u32, spp: u32, seed: u64) -> Vec<Vec3> {
    let mut pixels = vec![Vec3::ZERO; width as usize * height as usize];
    let inv_spp = 1.0 / spp.max(1) as f64;
    pixels
        .par_chunks_mut(width as usize)
        .enumerate()
        .for_each(|(y, row)| {
            let y = y as u32;
            for (x, px) in row.iter_mut().enumerate() {
                let x = x as u32;
                let mut rng = Rng::for_pixel(seed, x, y, width);
                let mut sum = Vec3::ZERO;
                for _ in 0..spp {
                    let s = (x as f64 + rng.next_f64()) / width as f64;
                    let t = 1.0 - (y as f64 + rng.next_f64()) / height as f64;
                    let c = radiance(scene, cam.get_ray(s, t), &mut rng);
                    if c.is_finite() {
                        sum += c;
                    }
                }
                *px = sum * inv_spp;
            }
        });
    pixels
}

/// Clamp to [0,1], gamma-encode (sRGB or 1/2.2), write 8-bit RGB PNG.
pub fn write_png(path: &str, width: u32, height: u32, pixels: &[Vec3]) -> std::io::Result<()> {
    let mut data = Vec::with_capacity(pixels.len() * 3);
    for p in pixels {
        for i in 0..3 {
            let c = p[i];
            let c = if c.is_finite() { c.clamp(0.0, 1.0) } else { 0.0 };
            data.push((c.powf(1.0 / 2.2) * 255.0 + 0.5).min(255.0) as u8);
        }
    }
    let file = std::fs::File::create(path)?;
    let w = std::io::BufWriter::new(file);
    let mut enc = png::Encoder::new(w, width, height);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(std::io::Error::other)?;
    writer.write_image_data(&data).map_err(std::io::Error::other)?;
    writer.finish().map_err(std::io::Error::other)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_defaults_and_flags() {
        assert_eq!(parse_args(Vec::<String>::new()).unwrap(), Args::default());
        let a = parse_args(
            ["--width", "64", "--height", "32", "--spp", "4", "--out", "x.png", "--seed", "7"]
                .iter()
                .map(|s| s.to_string()),
        )
        .unwrap();
        assert_eq!((a.width, a.height, a.spp, a.out.as_str(), a.seed), (64, 32, 4, "x.png", 7));
        assert!(parse_args(["--bogus".to_string()]).is_err());
        assert!(parse_args(["--width".to_string()]).is_err());
    }

    #[test]
    fn camera_orientation() {
        let cam = Camera::cornell(1.0);
        let c = cam.get_ray(0.5, 0.5);
        assert!((c.dir - Vec3::new(0.0, 0.0, 1.0)).length() < 1e-9);
        // Image left looks toward +x (red wall), top looks toward +y.
        assert!(cam.get_ray(0.0, 0.5).dir.x > 0.0);
        assert!(cam.get_ray(0.5, 1.0).dir.y > 0.0);
    }
}

