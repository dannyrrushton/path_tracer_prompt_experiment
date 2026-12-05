//! Path tracer for the classic Cornell box (original measured geometry).
//! Diffuse surfaces, next-event estimation with MIS against BSDF sampling,
//! Russian roulette, multithreaded via std::thread.

use std::f64::consts::PI;
use std::ops::{Add, Mul, Neg, Sub};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy, Debug, Default)]
struct V3 {
    x: f64,
    y: f64,
    z: f64,
}
fn v(x: f64, y: f64, z: f64) -> V3 {
    V3 { x, y, z }
}
impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f64> for V3 {
    type Output = V3;
    fn mul(self, s: f64) -> V3 {
        v(self.x * s, self.y * s, self.z * s)
    }
}
impl Mul for V3 {
    type Output = V3;
    fn mul(self, o: V3) -> V3 {
        v(self.x * o.x, self.y * o.y, self.z * o.z)
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        v(-self.x, -self.y, -self.z)
    }
}
impl V3 {
    fn dot(self, o: V3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    fn cross(self, o: V3) -> V3 {
        v(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    fn norm(self) -> V3 {
        self * (1.0 / self.len())
    }
    fn max_c(self) -> f64 {
        self.x.max(self.y).max(self.z)
    }
}

// ---------- RNG (PCG32) ----------
struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self {
        let mut r = Rng(seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407));
        r.next_u32();
        r
    }
    fn next_u32(&mut self) -> u32 {
        let old = self.0;
        self.0 = old.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let xs = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xs.rotate_right(rot)
    }
    fn f(&mut self) -> f64 {
        self.next_u32() as f64 * (1.0 / 4294967296.0)
    }
}

// ---------- Scene ----------
#[derive(Clone, Copy)]
struct Mat {
    albedo: V3,
    emit: V3,
}

struct Tri {
    p0: V3,
    e1: V3,
    e2: V3,
    n: V3, // geometric unit normal
    mat: usize,
}

struct Light {
    p0: V3,
    e1: V3,
    e2: V3,
    n: V3,
    area: f64,
    emit: V3,
}

struct Scene {
    tris: Vec<Tri>,
    mats: Vec<Mat>,
    light: Light,
}

struct Hit {
    t: f64,
    tri: usize,
}

impl Scene {
    fn intersect(&self, o: V3, d: V3, tmax: f64) -> Option<Hit> {
        let mut best: Option<Hit> = None;
        let mut tbest = tmax;
        for (i, tr) in self.tris.iter().enumerate() {
            // Möller–Trumbore
            let p = d.cross(tr.e2);
            let det = tr.e1.dot(p);
            if det.abs() < 1e-12 {
                continue;
            }
            let inv = 1.0 / det;
            let s = o - tr.p0;
            let u = s.dot(p) * inv;
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let q = s.cross(tr.e1);
            let w = d.dot(q) * inv;
            if w < 0.0 || u + w > 1.0 {
                continue;
            }
            let t = tr.e2.dot(q) * inv;
            if t > 1e-4 && t < tbest {
                tbest = t;
                best = Some(Hit { t, tri: i });
            }
        }
        best
    }

    fn occluded(&self, o: V3, d: V3, tmax: f64) -> bool {
        self.intersect(o, d, tmax).is_some()
    }
}

fn add_quad(tris: &mut Vec<Tri>, q: [[f64; 3]; 4], mat: usize) {
    let p: Vec<V3> = q.iter().map(|a| v(a[0], a[1], a[2])).collect();
    for (a, b, c) in [(0, 1, 2), (0, 2, 3)] {
        let e1 = p[b] - p[a];
        let e2 = p[c] - p[a];
        tris.push(Tri { p0: p[a], e1, e2, n: e1.cross(e2).norm(), mat });
    }
}

fn cornell() -> Scene {
    // Spectral data approximated in RGB (as in common PBRT/Mitsuba ports).
    let white = Mat { albedo: v(0.725, 0.71, 0.68), emit: V3::default() };
    let red = Mat { albedo: v(0.63, 0.065, 0.05), emit: V3::default() };
    let green = Mat { albedo: v(0.14, 0.45, 0.091), emit: V3::default() };
    let light_emit = v(17.0, 12.0, 4.0);
    let lightm = Mat { albedo: v(0.78, 0.78, 0.78), emit: light_emit };
    let mats = vec![white, red, green, lightm];
    let (w, r, g, l) = (0, 1, 2, 3);

    let mut t = Vec::new();
    // Floor
    add_quad(&mut t, [[552.8, 0.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 559.2], [549.6, 0.0, 559.2]], w);
    // Ceiling
    add_quad(&mut t, [[556.0, 548.8, 0.0], [556.0, 548.8, 559.2], [0.0, 548.8, 559.2], [0.0, 548.8, 0.0]], w);
    // Back wall
    add_quad(&mut t, [[549.6, 0.0, 559.2], [0.0, 0.0, 559.2], [0.0, 548.8, 559.2], [556.0, 548.8, 559.2]], w);
    // Right wall (green)
    add_quad(&mut t, [[0.0, 0.0, 559.2], [0.0, 0.0, 0.0], [0.0, 548.8, 0.0], [0.0, 548.8, 559.2]], g);
    // Left wall (red)
    add_quad(&mut t, [[552.8, 0.0, 0.0], [549.6, 0.0, 559.2], [556.0, 548.8, 559.2], [556.0, 548.8, 0.0]], r);
    // Short block
    for q in [
        [[130.0, 165.0, 65.0], [82.0, 165.0, 225.0], [240.0, 165.0, 272.0], [290.0, 165.0, 114.0]],
        [[290.0, 0.0, 114.0], [290.0, 165.0, 114.0], [240.0, 165.0, 272.0], [240.0, 0.0, 272.0]],
        [[130.0, 0.0, 65.0], [130.0, 165.0, 65.0], [290.0, 165.0, 114.0], [290.0, 0.0, 114.0]],
        [[82.0, 0.0, 225.0], [82.0, 165.0, 225.0], [130.0, 165.0, 65.0], [130.0, 0.0, 65.0]],
        [[240.0, 0.0, 272.0], [240.0, 165.0, 272.0], [82.0, 165.0, 225.0], [82.0, 0.0, 225.0]],
    ] {
        add_quad(&mut t, q, w);
    }
    // Tall block
    for q in [
        [[423.0, 330.0, 247.0], [265.0, 330.0, 296.0], [314.0, 330.0, 456.0], [472.0, 330.0, 406.0]],
        [[423.0, 0.0, 247.0], [423.0, 330.0, 247.0], [472.0, 330.0, 406.0], [472.0, 0.0, 406.0]],
        [[472.0, 0.0, 406.0], [472.0, 330.0, 406.0], [314.0, 330.0, 456.0], [314.0, 0.0, 456.0]],
        [[314.0, 0.0, 456.0], [314.0, 330.0, 456.0], [265.0, 330.0, 296.0], [265.0, 0.0, 296.0]],
        [[265.0, 0.0, 296.0], [265.0, 330.0, 296.0], [423.0, 330.0, 247.0], [423.0, 0.0, 247.0]],
    ] {
        add_quad(&mut t, q, w);
    }
    // Light, slightly below the ceiling, facing down.
    let ly = 548.7;
    let lq = [[343.0, ly, 227.0], [343.0, ly, 332.0], [213.0, ly, 332.0], [213.0, ly, 227.0]];
    add_quad(&mut t, lq, l);
    let p0 = v(343.0, ly, 227.0);
    let e1 = v(343.0, ly, 332.0) - p0;
    let e2 = v(213.0, ly, 227.0) - p0;
    let c = e1.cross(e2);
    let mut n = c.norm();
    if n.y > 0.0 {
        n = -n;
    }
    let light = Light { p0, e1, e2, n, area: c.len(), emit: light_emit };
    Scene { tris: t, mats, light }
}

// ---------- Integrator ----------
fn onb(n: V3) -> (V3, V3) {
    // Duff et al. 2017 branchless ONB
    let s = if n.z >= 0.0 { 1.0 } else { -1.0 };
    let a = -1.0 / (s + n.z);
    let b = n.x * n.y * a;
    (v(1.0 + s * n.x * n.x * a, s * b, -s * n.x), v(b, s + n.y * n.y * a, -n.y))
}

fn cosine_sample(n: V3, rng: &mut Rng) -> V3 {
    let r1 = rng.f();
    let r2 = rng.f();
    let r = r1.sqrt();
    let phi = 2.0 * PI * r2;
    let (t, b) = onb(n);
    (t * (r * phi.cos()) + b * (r * phi.sin()) + n * (1.0 - r1).max(0.0).sqrt()).norm()
}

/// Light emitted from the light surface toward direction -d (one-sided, downward).
fn light_le(scene: &Scene, d: V3) -> V3 {
    if d.dot(scene.light.n) < 0.0 {
        scene.light.emit
    } else {
        V3::default()
    }
}

fn radiance(scene: &Scene, mut o: V3, mut d: V3, rng: &mut Rng) -> V3 {
    let mut l = V3::default();
    let mut thr = v(1.0, 1.0, 1.0);
    let mut prev_bsdf_pdf = 0.0; // solid-angle pdf of the bounce that created this ray
    let mut specular = true; // camera ray: count emission fully
    let lt = &scene.light;

    for depth in 0..64 {
        let hit = match scene.intersect(o, d, f64::INFINITY) {
            Some(h) => h,
            None => break,
        };
        let tri = &scene.tris[hit.tri];
        let m = scene.mats[tri.mat];
        let p = o + d * hit.t;

        // Emission with MIS weight against light sampling.
        if m.emit.max_c() > 0.0 {
            let le = light_le(scene, d);
            if specular {
                l = l + thr * le;
            } else {
                let cos_l = (-d).dot(lt.n).max(0.0);
                if cos_l > 0.0 {
                    let pdf_light = hit.t * hit.t / (cos_l * lt.area);
                    let w = prev_bsdf_pdf * prev_bsdf_pdf
                        / (prev_bsdf_pdf * prev_bsdf_pdf + pdf_light * pdf_light);
                    l = l + thr * le * w;
                }
            }
        }

        let mut n = tri.n;
        if n.dot(d) > 0.0 {
            n = -n;
        }
        let f = m.albedo * (1.0 / PI);

        // Next-event estimation (area light sampling).
        {
            let (u1, u2) = (rng.f(), rng.f());
            let lp = lt.p0 + lt.e1 * u1 + lt.e2 * u2;
            let to = lp - p;
            let dist2 = to.dot(to);
            let dist = dist2.sqrt();
            let wi = to * (1.0 / dist);
            let cos_s = n.dot(wi);
            let cos_l = (-wi).dot(lt.n);
            if cos_s > 0.0 && cos_l > 0.0 && !scene.occluded(p, wi, dist - 1e-3) {
                let pdf_light = dist2 / (cos_l * lt.area);
                let pdf_bsdf = cos_s / PI;
                let w = pdf_light * pdf_light / (pdf_light * pdf_light + pdf_bsdf * pdf_bsdf);
                l = l + thr * f * lt.emit * (cos_s * w / pdf_light);
            }
        }

        // BSDF sampling (cosine-weighted Lambertian): f*cos/pdf = albedo.
        let wi = cosine_sample(n, rng);
        prev_bsdf_pdf = n.dot(wi).max(1e-12) / PI;
        thr = thr * m.albedo;
        specular = false;

        // Russian roulette
        if depth >= 3 {
            let q = thr.max_c().min(0.95);
            if rng.f() >= q {
                break;
            }
            thr = thr * (1.0 / q);
        }
        o = p;
        d = wi;
    }
    l
}

// ---------- Output ----------
fn to_srgb8(c: f64) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.0031308 { 12.92 * c } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0 + 0.5).floor().clamp(0.0, 255.0) as u8
}

struct Args {
    width: usize,
    height: usize,
    spp: usize,
    out: String,
}

fn parse_args() -> Args {
    let mut a = Args { width: 512, height: 512, spp: 64, out: "out.png".into() };
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        let mut val = || it.next().unwrap_or_else(|| die(&format!("missing value for {k}")));
        match k.as_str() {
            "--width" => a.width = val().parse().unwrap_or_else(|_| die("bad --width")),
            "--height" => a.height = val().parse().unwrap_or_else(|_| die("bad --height")),
            "--spp" => a.spp = val().parse().unwrap_or_else(|_| die("bad --spp")),
            "--out" => a.out = val(),
            "-h" | "--help" => {
                println!("usage: cornell [--width W] [--height H] [--spp N] [--out FILE.png]");
                std::process::exit(0);
            }
            other => die(&format!("unknown argument: {other}")),
        }
    }
    if a.width == 0 || a.height == 0 || a.spp == 0 {
        die("width, height and spp must be > 0");
    }
    a
}

fn die(msg: &str) -> ! {
    eprintln!("error: {msg}");
    std::process::exit(2);
}

fn main() {
    let args = parse_args();
    let (w, h, spp) = (args.width, args.height, args.spp);
    let scene = cornell();

    // Original Cornell camera: 35mm focal length, 25mm film, at (278,273,-800) looking +z.
    let cam_pos = v(278.0, 273.0, -800.0);
    let forward = v(0.0, 0.0, 1.0);
    let up = v(0.0, 1.0, 0.0);
    let right = v(-1.0, 0.0, 0.0); // +x (red wall) appears on the left
    let half = 0.0125 / 0.035; // tan(fov/2) for the vertical/square dimension
    let aspect = w as f64 / h as f64;
    let (half_w, half_h) = if aspect >= 1.0 { (half * aspect, half) } else { (half, half / aspect) };

    let mut img = vec![0f32; w * h * 3];
    let next_row = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let start = std::time::Instant::now();

    let rows: Vec<(usize, Vec<f32>)> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..threads)
            .map(|_| {
                let scene = &scene;
                let next_row = &next_row;
                s.spawn(move || {
                    let mut out = Vec::new();
                    loop {
                        let y = next_row.fetch_add(1, Ordering::Relaxed);
                        if y >= h {
                            break;
                        }
                        let mut row = vec![0f32; w * 3];
                        for x in 0..w {
                            let mut rng = Rng::new((y * w + x) as u64 * 0x9E3779B97F4A7C15 + 12345);
                            let mut acc = V3::default();
                            for _ in 0..spp {
                                let sx = ((x as f64 + rng.f()) / w as f64) * 2.0 - 1.0;
                                let sy = 1.0 - ((y as f64 + rng.f()) / h as f64) * 2.0;
                                let d = (forward + right * (sx * half_w) + up * (sy * half_h)).norm();
                                let c = radiance(scene, cam_pos, d, &mut rng);
                                // Guard against NaN/inf fireflies poisoning the pixel.
                                if c.x.is_finite() && c.y.is_finite() && c.z.is_finite() {
                                    acc = acc + c;
                                }
                            }
                            let c = acc * (1.0 / spp as f64);
                            row[x * 3] = c.x as f32;
                            row[x * 3 + 1] = c.y as f32;
                            row[x * 3 + 2] = c.z as f32;
                        }
                        out.push((y, row));
                    }
                    out
                })
            })
            .collect();
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    for (y, row) in rows {
        img[y * w * 3..(y + 1) * w * 3].copy_from_slice(&row);
    }
    eprintln!("rendered {w}x{h} @ {spp} spp in {:.2?} on {threads} threads", start.elapsed());

    let bytes: Vec<u8> = img.iter().map(|&c| to_srgb8(c as f64)).collect();
    let file = std::fs::File::create(&args.out).unwrap_or_else(|e| die(&format!("{}: {e}", args.out)));
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    let mut wr = enc.write_header().unwrap_or_else(|e| die(&format!("png: {e}")));
    wr.write_image_data(&bytes).unwrap_or_else(|e| die(&format!("png: {e}")));
    eprintln!("wrote {}", args.out);
}
