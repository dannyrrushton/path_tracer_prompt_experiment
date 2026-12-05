//! Geometry: quads, rotated boxes, the Cornell scene, and area-light sampling.
//! OWNER: geometer. Signatures are fixed by INTERFACES.md; implement the `todo!()` bodies.

use crate::material::Material;
use crate::math::{Ray, Rng, Vec3};

/// Index into `Scene::materials`.
pub type MaterialId = usize;

/// Result of a successful ray/surface intersection.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    /// Ray parameter, t_min < t < t_max.
    pub t: f64,
    /// World-space hit point (= ray.at(t)).
    pub p: Vec3,
    /// Unit shading normal, ALWAYS flipped to face the incoming ray (n.dot(ray.dir) <= 0).
    pub n: Vec3,
    /// true if the ray hit the side the geometric (outward) normal points to.
    pub front_face: bool,
    pub mat: MaterialId,
}

/// Parallelogram: points q + a*u + b*v, a,b in [0,1].
/// Geometric (outward/front) normal = normalize(u x v).
#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub q: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    /// Unit geometric normal, normalize(u.cross(v)).
    pub normal: Vec3,
    pub area: f64,
    pub mat: MaterialId,
    /// Plane offset: normal.dot(p) == d for points on the plane.
    d: f64,
    /// (u x v) / |u x v|^2, used to compute planar coordinates.
    w: Vec3,
}

impl Quad {
    pub fn new(q: Vec3, u: Vec3, v: Vec3, mat: MaterialId) -> Quad {
        let n = u.cross(v);
        let len2 = n.length_squared();
        let area = len2.sqrt();
        let normal = n / area;
        Quad { q, u, v, normal, area, mat, d: normal.dot(q), w: n / len2 }
    }
    /// Closest hit with t in (t_min, t_max), or None. Two-sided.
    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        let denom = self.normal.dot(ray.dir);
        if denom.abs() < 1e-12 {
            return None;
        }
        let t = (self.d - self.normal.dot(ray.origin)) / denom;
        if !(t > t_min && t < t_max) {
            return None;
        }
        let p = ray.at(t);
        let h = p - self.q;
        let a = self.w.dot(h.cross(self.v));
        let b = self.w.dot(self.u.cross(h));
        if !(0.0..=1.0).contains(&a) || !(0.0..=1.0).contains(&b) {
            return None;
        }
        let front_face = denom < 0.0;
        let n = if front_face { self.normal } else { -self.normal };
        Some(Hit { t, p, n, front_face, mat: self.mat })
    }
}

/// Axis-aligned box [0,size] rotated by `rot_y_deg` about +y (via Vec3::rotate_y),
/// then translated by `offset`. Six quads with outward normals.
#[derive(Clone, Debug)]
pub struct RotatedBox {
    pub sides: [Quad; 6],
}

impl RotatedBox {
    pub fn new(size: Vec3, rot_y_deg: f64, offset: Vec3, mat: MaterialId) -> RotatedBox {
        let dx = Vec3::new(size.x, 0.0, 0.0);
        let dy = Vec3::new(0.0, size.y, 0.0);
        let dz = Vec3::new(0.0, 0.0, size.z);
        let o = Vec3::ZERO;
        // (q, u, v) in local box space; u x v points outward for each face.
        let faces = [
            (o, dy, dx),  // z = 0,      -z
            (dz, dx, dy), // z = size.z, +z
            (o, dz, dy),  // x = 0,      -x
            (dx, dy, dz), // x = size.x, +x
            (o, dx, dz),  // y = 0,      -y
            (dy, dz, dx), // y = size.y, +y
        ];
        let sides = faces.map(|(q, u, v)| {
            Quad::new(
                q.rotate_y(rot_y_deg) + offset,
                u.rotate_y(rot_y_deg),
                v.rotate_y(rot_y_deg),
                mat,
            )
        });
        RotatedBox { sides }
    }
    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        let mut closest = t_max;
        let mut best = None;
        for s in &self.sides {
            if let Some(h) = s.hit(ray, t_min, closest) {
                closest = h.t;
                best = Some(h);
            }
        }
        best
    }
}

#[derive(Clone, Debug)]
pub enum Object {
    Quad(Quad),
    Box(RotatedBox),
}

impl Object {
    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        match self {
            Object::Quad(q) => q.hit(ray, t_min, t_max),
            Object::Box(b) => b.hit(ray, t_min, t_max),
        }
    }
}

/// A point sampled uniformly (by area) on the area light.
#[derive(Clone, Copy, Debug)]
pub struct LightSample {
    pub p: Vec3,
    /// Unit emitting normal of the light (points down, (0,-1,0), for the Cornell light).
    pub n: Vec3,
    /// Area-measure pdf = 1 / light area.
    pub pdf_area: f64,
    /// Radiance emitted from the front face toward the hemisphere around `n`.
    pub emission: Vec3,
}

/// One-sided rectangular emitter. `quad` is the same quad that is also in `Scene::objects`
/// (so camera/BSDF rays can hit it); its geometric normal is the emitting direction.
#[derive(Clone, Copy, Debug)]
pub struct AreaLight {
    pub quad: Quad,
    pub emission: Vec3,
}

impl AreaLight {
    pub fn sample(&self, rng: &mut Rng) -> LightSample {
        let a = rng.next_f64();
        let b = rng.next_f64();
        let q = &self.quad;
        LightSample {
            p: q.q + q.u * a + q.v * b,
            n: q.normal,
            pdf_area: 1.0 / q.area,
            emission: self.emission,
        }
    }
    pub fn area(&self) -> f64 {
        self.quad.area
    }
}

pub struct Scene {
    pub objects: Vec<Object>,
    pub materials: Vec<Material>,
    pub light: AreaLight,
}

impl Scene {
    /// Closest hit over all objects in (t_min, t_max).
    pub fn hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<Hit> {
        let mut closest = t_max;
        let mut best = None;
        for o in &self.objects {
            if let Some(h) = o.hit(ray, t_min, closest) {
                closest = h.t;
                best = Some(h);
            }
        }
        best
    }
    /// true if anything is hit in (t_min, t_max). Used for shadow rays.
    pub fn occluded(&self, ray: &Ray, t_min: f64, t_max: f64) -> bool {
        self.objects.iter().any(|o| o.hit(ray, t_min, t_max).is_some())
    }
    #[inline]
    pub fn material(&self, id: MaterialId) -> &Material {
        &self.materials[id]
    }
}

/// Classic Cornell box per spec.md (light quad included in `objects` and in `light`).
pub fn cornell_box() -> Scene {
    let materials = vec![
        Material::lambertian(Vec3::new(0.73, 0.73, 0.73)), // 0 white
        Material::lambertian(Vec3::new(0.65, 0.05, 0.05)), // 1 red
        Material::lambertian(Vec3::new(0.12, 0.45, 0.15)), // 2 green
        Material::emissive(Vec3::ZERO, Vec3::splat(15.0)),  // 3 light
    ];
    let (white, red, green, light_mat) = (0, 1, 2, 3);
    let s = 555.0;
    let x = Vec3::new(s, 0.0, 0.0);
    let y = Vec3::new(0.0, s, 0.0);
    let z = Vec3::new(0.0, 0.0, s);
    let o = Vec3::ZERO;

    let light_quad = Quad::new(
        Vec3::new(213.0, 554.0, 227.0),
        Vec3::new(130.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 105.0),
        light_mat,
    );

    let objects = vec![
        Object::Quad(Quad::new(x, y, z, red)),  // left wall x=555
        Object::Quad(Quad::new(o, y, z, green)), // right wall x=0
        Object::Quad(Quad::new(o, x, z, white)), // floor y=0
        Object::Quad(Quad::new(y, x, z, white)), // ceiling y=555
        Object::Quad(Quad::new(z, x, y, white)), // back wall z=555
        Object::Quad(light_quad),
        Object::Box(RotatedBox::new(
            Vec3::new(165.0, 330.0, 165.0),
            15.0,
            Vec3::new(265.0, 0.0, 295.0),
            white,
        )),
        Object::Box(RotatedBox::new(
            Vec3::new(165.0, 165.0, 165.0),
            -18.0,
            Vec3::new(130.0, 0.0, 65.0),
            white,
        )),
    ];

    Scene {
        objects,
        materials,
        light: AreaLight { quad: light_quad, emission: Vec3::splat(15.0) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quad_hit_both_sides() {
        let q = Quad::new(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0);
        assert!((q.normal.z - 1.0).abs() < 1e-12);
        let h = q
            .hit(&Ray::new(Vec3::new(0.5, 0.5, 5.0), Vec3::new(0.0, 0.0, -1.0)), 1e-3, 1e9)
            .unwrap();
        assert!(h.front_face && (h.t - 5.0).abs() < 1e-9 && h.n.z > 0.0);
        let h = q
            .hit(&Ray::new(Vec3::new(0.5, 0.5, -5.0), Vec3::new(0.0, 0.0, 1.0)), 1e-3, 1e9)
            .unwrap();
        assert!(!h.front_face && h.n.z < 0.0);
        assert!(q
            .hit(&Ray::new(Vec3::new(1.5, 0.5, 5.0), Vec3::new(0.0, 0.0, -1.0)), 1e-3, 1e9)
            .is_none());
    }

    #[test]
    fn box_normals_outward() {
        let b = RotatedBox::new(Vec3::new(165.0, 330.0, 165.0), 15.0, Vec3::new(265.0, 0.0, 295.0), 0);
        let c = Vec3::new(265.0, 0.0, 295.0) + Vec3::new(82.5, 165.0, 82.5).rotate_y(15.0);
        for s in &b.sides {
            let center = s.q + s.u * 0.5 + s.v * 0.5;
            assert!(s.normal.dot(center - c) > 0.0);
            // ray from outside toward center hits front face
            let h = b.hit(&Ray::new(center + s.normal * 1000.0, -s.normal), 1e-3, 1e9).unwrap();
            assert!(h.front_face && (h.p - center).length() < 1e-6);
        }
    }

    #[test]
    fn cornell_light() {
        let sc = cornell_box();
        assert!((sc.light.quad.normal.y + 1.0).abs() < 1e-12);
        assert!((sc.light.area() - 130.0 * 105.0).abs() < 1e-9);
        let mut rng = Rng::new(1, 2);
        for _ in 0..100 {
            let ls = sc.light.sample(&mut rng);
            assert!(ls.p.x >= 213.0 && ls.p.x <= 343.0 && ls.p.z >= 227.0 && ls.p.z <= 332.0);
            assert!((ls.p.y - 554.0).abs() < 1e-9);
        }
        // camera ray straight up from the floor center under the light hits light front face
        let h = sc
            .hit(&Ray::new(Vec3::new(278.0, 1.0, 280.0), Vec3::new(0.0, 1.0, 0.0)), 1e-3, 1e9)
            .unwrap();
        assert_eq!(h.mat, 3);
        assert!(h.front_face);
    }
}
