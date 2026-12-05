use crate::vec3::{Ray, Vec3};

/// Parallelogram q + s*u + t*v, s,t in [0,1].
#[derive(Clone, Debug)]
pub struct Quad { pub q: Vec3, pub u: Vec3, pub v: Vec3, pub n: Vec3, pub w: Vec3, pub d: f64, pub area: f64 }

impl Quad {
    pub fn new(q: Vec3, u: Vec3, v: Vec3) -> Self {
        let c = u.cross(v);
        let n = c.normalize();
        Quad { q, u, v, n, w: c / c.length_squared(), d: n.dot(q), area: c.length() }
    }
    /// Returns (t, geometric normal n) on hit.
    #[inline]
    pub fn intersect(&self, r: &Ray, tmin: f64, tmax: f64) -> Option<(f64, Vec3)> {
        let denom = self.n.dot(r.d);
        if denom.abs() < 1e-12 { return None; }
        let t = (self.d - self.n.dot(r.o)) / denom;
        if !(t > tmin && t < tmax) { return None; }
        let rel = r.at(t) - self.q;
        let a = self.w.dot(rel.cross(self.v));
        let b = self.w.dot(self.u.cross(rel));
        if !(0.0..=1.0).contains(&a) || !(0.0..=1.0).contains(&b) { return None; }
        Some((t, self.n))
    }
    #[inline]
    pub fn sample(&self, u1: f64, u2: f64) -> Vec3 { self.q + self.u * u1 + self.v * u2 }
}

/// Box spanning local [0,size], rotated by `deg` about +y (around the local origin), then translated.
/// Rotation (object->world): x' = c x + s z, z' = -s x + c z.
#[derive(Clone, Debug)]
pub struct RotBox { pub size: Vec3, pub cos: f64, pub sin: f64, pub offset: Vec3 }

impl RotBox {
    pub fn new(size: Vec3, deg: f64, offset: Vec3) -> Self {
        let th = deg.to_radians();
        RotBox { size, cos: th.cos(), sin: th.sin(), offset }
    }
    #[inline]
    pub fn to_world_dir(&self, v: Vec3) -> Vec3 {
        Vec3::new(self.cos * v.x + self.sin * v.z, v.y, -self.sin * v.x + self.cos * v.z)
    }
    #[inline]
    pub fn to_local_dir(&self, v: Vec3) -> Vec3 {
        Vec3::new(self.cos * v.x - self.sin * v.z, v.y, self.sin * v.x + self.cos * v.z)
    }
    /// Returns (t, outward geometric normal in world space).
    pub fn intersect(&self, r: &Ray, tmin: f64, tmax: f64) -> Option<(f64, Vec3)> {
        let o = self.to_local_dir(r.o - self.offset);
        let d = self.to_local_dir(r.d);
        let (oa, da, sa) = ([o.x, o.y, o.z], [d.x, d.y, d.z], [self.size.x, self.size.y, self.size.z]);
        let (mut t0, mut t1) = (f64::NEG_INFINITY, f64::INFINITY);
        let (mut ax0, mut ax1) = (0usize, 0usize);
        let (mut s0, mut s1) = (0.0f64, 0.0f64);
        for i in 0..3 {
            if da[i].abs() < 1e-15 {
                if oa[i] < 0.0 || oa[i] > sa[i] { return None; }
                continue;
            }
            let inv = 1.0 / da[i];
            let mut ta = (0.0 - oa[i]) * inv;
            let mut tb = (sa[i] - oa[i]) * inv;
            // entering face normal sign: -1 if entering through the 0 plane
            let (mut sn_a, mut sn_b) = (-1.0, 1.0);
            if ta > tb { std::mem::swap(&mut ta, &mut tb); std::mem::swap(&mut sn_a, &mut sn_b); }
            if ta > t0 { t0 = ta; ax0 = i; s0 = sn_a; }
            if tb < t1 { t1 = tb; ax1 = i; s1 = sn_b; }
            if t0 > t1 { return None; }
        }
        let (t, ax, s) = if t0 > tmin { (t0, ax0, s0) } else if t1 > tmin { (t1, ax1, s1) } else { return None };
        if t >= tmax { return None; }
        let mut n = [0.0; 3];
        n[ax] = s;
        Some((t, self.to_world_dir(Vec3::new(n[0], n[1], n[2]))))
    }
}
