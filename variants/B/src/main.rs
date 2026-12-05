use rayon::prelude::*;
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default)]
struct V3 { x: f64, y: f64, z: f64 }
fn v(x: f64, y: f64, z: f64) -> V3 { V3 { x, y, z } }
impl Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { v(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { v(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul<f64> for V3 { type Output = V3; fn mul(self, s: f64) -> V3 { v(self.x * s, self.y * s, self.z * s) } }
impl Mul for V3 { type Output = V3; fn mul(self, o: V3) -> V3 { v(self.x * o.x, self.y * o.y, self.z * o.z) } }
impl Neg for V3 { type Output = V3; fn neg(self) -> V3 { v(-self.x, -self.y, -self.z) } }
impl V3 {
    fn dot(self, o: V3) -> f64 { self.x * o.x + self.y * o.y + self.z * o.z }
    fn cross(self, o: V3) -> V3 { v(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
    fn len(self) -> f64 { self.dot(self).sqrt() }
    fn norm(self) -> V3 { self * (1.0 / self.len()) }
    fn max_c(self) -> f64 { self.x.max(self.y).max(self.z) }
}

/// PCG32 random number generator.
struct Pcg { state: u64, inc: u64 }
impl Pcg {
    fn new(seed: u64, stream: u64) -> Self {
        let mut r = Pcg { state: 0, inc: (stream << 1) | 1 };
        r.next_u32();
        r.state = r.state.wrapping_add(seed);
        r.next_u32();
        r
    }
    fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(6364136223846793005).wrapping_add(self.inc);
        let xs = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xs.rotate_right(rot)
    }
    fn f(&mut self) -> f64 { (self.next_u32() >> 8) as f64 * (1.0 / 16777216.0) }
}

/// Parallelogram: points o + a*u + b*v for a,b in [0,1].
struct Quad { o: V3, u: V3, v: V3, n: V3, albedo: V3, emit: V3 }
impl Quad {
    fn new(o: V3, u: V3, v: V3, albedo: V3, emit: V3) -> Self {
        Quad { o, u, v, n: u.cross(v).norm(), albedo, emit }
    }
    fn hit(&self, ro: V3, rd: V3, tmax: f64) -> Option<f64> {
        let denom = self.n.dot(rd);
        if denom.abs() < 1e-12 { return None; }
        let t = self.n.dot(self.o - ro) / denom;
        if t < 1e-6 || t >= tmax { return None; }
        let p = ro + rd * t - self.o;
        // Solve p = a*u + b*v via the plane's dual basis.
        let w = self.u.cross(self.v);
        let ww = w.dot(w);
        let a = p.cross(self.v).dot(w) / ww;
        let b = self.u.cross(p).dot(w) / ww;
        if (0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b) { Some(t) } else { None }
    }
}

struct Scene { quads: Vec<Quad>, light: usize }
impl Scene {
    fn intersect(&self, ro: V3, rd: V3, tmax: f64) -> Option<(f64, usize)> {
        let mut best = None;
        let mut tm = tmax;
        for (i, q) in self.quads.iter().enumerate() {
            if let Some(t) = q.hit(ro, rd, tm) { tm = t; best = Some((t, i)); }
        }
        best
    }
}

fn add_box(quads: &mut Vec<Quad>, size: V3, angle_deg: f64, pos: V3, albedo: V3) {
    let (s, c) = angle_deg.to_radians().sin_cos();
    let tf = |p: V3| v(c * p.x + s * p.z, p.y, -s * p.x + c * p.z) + pos;
    let (sx, sy, sz) = (size.x, size.y, size.z);
    // Each face: origin, edge u, edge v (local coords); normal direction irrelevant (flipped at shading).
    let faces = [
        (v(0., 0., 0.), v(sx, 0., 0.), v(0., sy, 0.)),
        (v(0., 0., sz), v(sx, 0., 0.), v(0., sy, 0.)),
        (v(0., 0., 0.), v(0., 0., sz), v(0., sy, 0.)),
        (v(sx, 0., 0.), v(0., 0., sz), v(0., sy, 0.)),
        (v(0., 0., 0.), v(sx, 0., 0.), v(0., 0., sz)),
        (v(0., sy, 0.), v(sx, 0., 0.), v(0., 0., sz)),
    ];
    for (o, u, w) in faces {
        let p0 = tf(o);
        quads.push(Quad::new(p0, tf(o + u) - p0, tf(o + w) - p0, albedo, V3::default()));
    }
}

fn build_scene() -> Scene {
    let white = v(0.73, 0.73, 0.73);
    let red = v(0.65, 0.05, 0.05);
    let green = v(0.12, 0.45, 0.15);
    let z = V3::default();
    let mut q = Vec::new();
    q.push(Quad::new(v(0., 0., 0.), v(0., 0., 555.), v(555., 0., 0.), white, z)); // floor
    q.push(Quad::new(v(0., 555., 0.), v(555., 0., 0.), v(0., 0., 555.), white, z)); // ceiling
    q.push(Quad::new(v(0., 0., 555.), v(0., 555., 0.), v(555., 0., 0.), white, z)); // back
    q.push(Quad::new(v(555., 0., 0.), v(0., 0., 555.), v(0., 555., 0.), red, z)); // left (x=555)
    q.push(Quad::new(v(0., 0., 0.), v(0., 555., 0.), v(0., 0., 555.), green, z)); // right (x=0)
    // Light: u x v must point down (-y).
    let light = q.len();
    q.push(Quad::new(v(213., 554., 227.), v(130., 0., 0.), v(0., 0., 105.), z, v(15., 15., 15.)));
    assert!(q[light].n.y < 0.0);
    add_box(&mut q, v(165., 330., 165.), 15.0, v(265., 0., 295.), white);
    add_box(&mut q, v(165., 165., 165.), -18.0, v(130., 0., 65.), white);
    Scene { quads: q, light }
}

fn onb(n: V3) -> (V3, V3) {
    // Duff et al. branchless ONB.
    let sign = 1f64.copysign(n.z);
    let a = -1.0 / (sign + n.z);
    let b = n.x * n.y * a;
    (v(1.0 + sign * n.x * n.x * a, sign * b, -sign * n.x), v(b, sign + n.y * n.y * a, -n.y))
}

fn radiance(scene: &Scene, mut ro: V3, mut rd: V3, rng: &mut Pcg) -> V3 {
    let mut l = V3::default();
    let mut tp = v(1., 1., 1.);
    let light = &scene.quads[scene.light];
    let light_area = light.u.cross(light.v).len();
    for depth in 0..50 {
        let Some((t, idx)) = scene.intersect(ro, rd, f64::INFINITY) else { break };
        let q = &scene.quads[idx];
        let p = ro + rd * t;
        // Emission counted only on camera rays; NEE handles direct light afterwards.
        if idx == scene.light {
            if depth == 0 && rd.dot(q.n) < 0.0 { l = l + tp * q.emit; }
            break;
        }
        let n = if q.n.dot(rd) < 0.0 { q.n } else { -q.n };
        let p_off = p + n * 1e-3;
        let brdf = q.albedo * std::f64::consts::FRAC_1_PI;

        // Next-event estimation: sample a point on the light.
        let lp = light.o + light.u * rng.f() + light.v * rng.f();
        let d = lp - p_off;
        let dist2 = d.dot(d);
        let dist = dist2.sqrt();
        let wi = d * (1.0 / dist);
        let cos_s = n.dot(wi);
        let cos_l = -light.n.dot(wi);
        if cos_s > 0.0 && cos_l > 0.0 {
            let occluded = scene.intersect(p_off, wi, dist * (1.0 - 1e-4)).is_some();
            if !occluded {
                l = l + tp * brdf * light.emit * (cos_s * cos_l * light_area / dist2);
            }
        }

        // Cosine-weighted hemisphere sample: throughput *= albedo.
        let (r1, r2) = (rng.f(), rng.f());
        let phi = 2.0 * std::f64::consts::PI * r1;
        let r = r2.sqrt();
        let (t1, t2) = onb(n);
        rd = (t1 * (r * phi.cos()) + t2 * (r * phi.sin()) + n * (1.0 - r2).max(0.0).sqrt()).norm();
        ro = p_off;
        tp = tp * q.albedo;

        if depth >= 3 {
            let pc = tp.max_c().min(0.95);
            if rng.f() >= pc { break; }
            tp = tp * (1.0 / pc);
        }
    }
    l
}

fn main() {
    let (mut w, mut h, mut spp, mut out, mut seed) = (512usize, 512usize, 64usize, String::from("out.png"), 0u64);
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        let val = args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--width" => w = val.parse().expect("bad width"),
            "--height" => h = val.parse().expect("bad height"),
            "--spp" => spp = val.parse().expect("bad spp"),
            "--out" => out = val,
            "--seed" => seed = val.parse().expect("bad seed"),
            other => { eprintln!("unknown arg {other}"); std::process::exit(2); }
        }
        i += 2;
    }

    let scene = build_scene();
    let eye = v(278., 278., -800.);
    let fwd = (v(278., 278., 0.) - eye).norm();
    let right = fwd.cross(v(0., 1., 0.)).norm(); // points -x so x=555 (red) lands on image left
    let up = right.cross(fwd);
    let half_h = (40f64.to_radians() * 0.5).tan();
    let half_w = half_h * w as f64 / h as f64;

    let mut img = vec![0u8; w * h * 3];
    img.par_chunks_mut(w * 3).enumerate().for_each(|(y, row)| {
        for x in 0..w {
            let mut rng = Pcg::new(seed ^ ((y * w + x) as u64).wrapping_mul(0x9E3779B97F4A7C15), (y * w + x) as u64);
            let mut acc = V3::default();
            for _ in 0..spp {
                let sx = (2.0 * (x as f64 + rng.f()) / w as f64 - 1.0) * half_w;
                let sy = (1.0 - 2.0 * (y as f64 + rng.f()) / h as f64) * half_h;
                let rd = (fwd + right * sx + up * sy).norm();
                let c = radiance(&scene, eye, rd, &mut rng);
                if c.x.is_finite() && c.y.is_finite() && c.z.is_finite() { acc = acc + c; }
            }
            let c = acc * (1.0 / spp as f64);
            for (k, ch) in [c.x, c.y, c.z].into_iter().enumerate() {
                let g = ch.clamp(0.0, 1.0).powf(1.0 / 2.2);
                row[x * 3 + k] = (g * 255.0 + 0.5) as u8;
            }
        }
    });

    let file = std::fs::File::create(&out).expect("cannot create output");
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&img).unwrap();
}
