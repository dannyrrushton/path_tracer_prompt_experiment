use pathtracer::geometry::{Quad, RotBox};
use pathtracer::rng::Pcg32;
use pathtracer::sampling::{cosine_hemisphere, cosine_pdf, Onb};
use pathtracer::vec3::{Ray, Vec3};

fn approx(a: f64, b: f64, eps: f64) -> bool { (a - b).abs() < eps }
fn vapprox(a: Vec3, b: Vec3, eps: f64) -> bool { (a - b).length() < eps }

#[test]
fn vec_basic_ops() {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(4.0, -5.0, 6.0);
    assert_eq!(a + b, Vec3::new(5.0, -3.0, 9.0));
    assert_eq!(a - b, Vec3::new(-3.0, 7.0, -3.0));
    assert_eq!(a * 2.0, Vec3::new(2.0, 4.0, 6.0));
    assert_eq!(a * b, Vec3::new(4.0, -10.0, 18.0));
    assert_eq!(a / 2.0, Vec3::new(0.5, 1.0, 1.5));
    assert_eq!(-a, Vec3::new(-1.0, -2.0, -3.0));
    assert!(approx(a.dot(b), 12.0, 1e-12));
    assert_eq!(a.cross(b), Vec3::new(27.0, 6.0, -13.0));
    assert!(approx(a.cross(b).dot(a), 0.0, 1e-12));
    assert!(approx(Vec3::new(3.0, 4.0, 0.0).length(), 5.0, 1e-12));
    assert!(approx(b.normalize().length(), 1.0, 1e-12));
    assert!(approx(a.max_component(), 3.0, 1e-12));
}

#[test]
fn quad_hit_and_miss() {
    // unit-ish quad in the plane y = 10, x in [0,4], z in [0,2]
    let q = Quad::new(Vec3::new(0.0, 10.0, 0.0), Vec3::new(4.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 2.0));
    assert!(approx(q.area, 8.0, 1e-12));
    let r = Ray::new(Vec3::new(1.0, 0.0, 1.0), Vec3::new(0.0, 1.0, 0.0));
    let h = q.intersect(&r, 1e-4, f64::INFINITY).expect("should hit");
    assert!(approx(h.0, 10.0, 1e-9));
    assert!(approx(h.1.y.abs(), 1.0, 1e-12));
    // outside the extent
    let r2 = Ray::new(Vec3::new(5.0, 0.0, 1.0), Vec3::new(0.0, 1.0, 0.0));
    assert!(q.intersect(&r2, 1e-4, f64::INFINITY).is_none());
    // parallel
    let r3 = Ray::new(Vec3::new(1.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    assert!(q.intersect(&r3, 1e-4, f64::INFINITY).is_none());
    // behind origin
    let r4 = Ray::new(Vec3::new(1.0, 20.0, 1.0), Vec3::new(0.0, 1.0, 0.0));
    assert!(q.intersect(&r4, 1e-4, f64::INFINITY).is_none());
    // tmax limits
    assert!(q.intersect(&r, 1e-4, 9.0).is_none());
    // oblique ray
    let r5 = Ray::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(2.0, 10.0, 1.0));
    let h5 = q.intersect(&r5, 1e-4, f64::INFINITY).unwrap();
    assert!(vapprox(r5.at(h5.0), Vec3::new(2.0, 10.0, 1.0), 1e-9));
}

#[test]
fn rotated_box_intersection() {
    // Box spans local [0,size], is rotated about y around its local origin, then translated (RTIOW convention).
    // unrotated box size (2,2,2) translated to (-1,0,-1): x,z in [-1,1], y in [0,2]
    let b = RotBox::new(Vec3::new(2.0, 2.0, 2.0), 0.0, Vec3::new(-1.0, 0.0, -1.0));
    let r = Ray::new(Vec3::new(-5.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    let (t, n) = b.intersect(&r, 1e-4, f64::INFINITY).unwrap();
    assert!(approx(t, 4.0, 1e-9));
    assert!(vapprox(n, Vec3::new(-1.0, 0.0, 0.0), 1e-9));
    assert!(b.intersect(&Ray::new(Vec3::new(-5.0, 3.0, 0.0), Vec3::new(1.0, 0.0, 0.0)), 1e-4, f64::INFINITY).is_none());

    // rotated 45 degrees about y: corner now points along x. Corner distance = sqrt(2)
    // local centre (1,1,1) rotates to (sqrt2, 1, 0), so translate by (10 - sqrt2, 0, 0) to centre at x = 10
    let b45 = RotBox::new(Vec3::new(2.0, 2.0, 2.0), 45.0, Vec3::new(10.0 - 2f64.sqrt(), 0.0, 0.0));
    let r = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    let (t, n) = b45.intersect(&r, 1e-4, f64::INFINITY).unwrap();
    assert!(approx(t, 10.0 - 2f64.sqrt(), 1e-9));
    assert!(approx(n.length(), 1.0, 1e-9));
    assert!(approx(n.y, 0.0, 1e-9));
    assert!(n.x < 0.0); // facing the ray
    // a ray that would hit the unrotated box at z=1.2 misses... but hits the rotated one at z=0.3? check miss case
    let miss = Ray::new(Vec3::new(0.0, 1.0, 1.5), Vec3::new(1.0, 0.0, 0.0));
    assert!(b45.intersect(&miss, 1e-4, f64::INFINITY).is_none());
    // and a ray at z=1.2 hits the unrotated box but the rotated corner extends to z=sqrt(2)
    let hit = Ray::new(Vec3::new(0.0, 1.0, 1.2), Vec3::new(1.0, 0.0, 0.0));
    let (t2, _) = b45.intersect(&hit, 1e-4, f64::INFINITY).unwrap();
    assert!(approx(t2, 10.0 - (2f64.sqrt() - 1.2), 1e-9));

    // rotation direction: +15 deg about y maps local +x axis to (cos15, 0, -sin15)
    let b15 = RotBox::new(Vec3::new(2.0, 2.0, 2.0), 15.0, Vec3::new(0.0, 0.0, 0.0));
    let p = b15.to_world_dir(Vec3::new(1.0, 0.0, 0.0));
    let th = 15f64.to_radians();
    assert!(vapprox(p, Vec3::new(th.cos(), 0.0, -th.sin()), 1e-12));
    // top face hit from above
    let (t3, n3) = b15.intersect(&Ray::new(Vec3::new(0.5, 5.0, 0.5), Vec3::new(0.0, -1.0, 0.0)), 1e-4, f64::INFINITY).unwrap();
    assert!(approx(t3, 3.0, 1e-9));
    assert!(vapprox(n3, Vec3::new(0.0, 1.0, 0.0), 1e-9));
}

#[test]
fn cosine_hemisphere_integral_converges_to_pi() {
    let mut rng = Pcg32::new(12345, 1);
    let n = Vec3::new(0.3, 0.8, -0.5).normalize();
    let onb = Onb::new(n);
    let count = 200_000;
    let mut sum = 0.0;
    for _ in 0..count {
        let local = cosine_hemisphere(rng.next_f64(), rng.next_f64());
        let d = onb.local(local);
        let c = d.dot(n);
        assert!(c >= 0.0, "sample below hemisphere");
        assert!(approx(d.length(), 1.0, 1e-9));
        let pdf = cosine_pdf(c);
        if pdf > 0.0 { sum += c / pdf; }
    }
    let est = sum / count as f64;
    assert!(approx(est, std::f64::consts::PI, 1e-6), "estimate {est}");

    // nontrivial integrand: integral of cos^2 over hemisphere = 2pi/3
    let mut sum2 = 0.0;
    for _ in 0..count {
        let local = cosine_hemisphere(rng.next_f64(), rng.next_f64());
        let c = local.z;
        if c > 0.0 { sum2 += c * c / cosine_pdf(c); }
    }
    let est2 = sum2 / count as f64;
    let exact = 2.0 * std::f64::consts::PI / 3.0;
    assert!((est2 - exact).abs() / exact < 0.01, "estimate {est2} vs {exact}");
}

#[test]
fn rng_uniform_range_and_mean() {
    let mut rng = Pcg32::new(7, 3);
    let mut s = 0.0;
    for _ in 0..100_000 { let x = rng.next_f64(); assert!((0.0..1.0).contains(&x)); s += x; }
    assert!(approx(s / 100_000.0, 0.5, 0.01));
}
