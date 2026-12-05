use crate::geometry::{Quad, RotBox};
use crate::vec3::{Ray, Vec3};

pub enum Shape { Quad(Quad), Box(RotBox) }
pub struct Object { pub shape: Shape, pub albedo: Vec3, pub emission: Vec3 }
pub struct Hit { pub t: f64, pub n: Vec3, pub obj: usize }

pub struct Scene { pub objects: Vec<Object>, pub light: Quad, pub light_idx: usize, pub light_emission: Vec3 }

impl Scene {
    pub fn cornell() -> Self {
        let white = Vec3::new(0.73, 0.73, 0.73);
        let red = Vec3::new(0.65, 0.05, 0.05);
        let green = Vec3::new(0.12, 0.45, 0.15);
        let le = Vec3::splat(15.0);
        let v = Vec3::new;
        let quad = |q, u, w, a| Object { shape: Shape::Quad(Quad::new(q, u, w)), albedo: a, emission: Vec3::ZERO };
        let mut objects = vec![
            quad(v(555.0, 0.0, 0.0), v(0.0, 555.0, 0.0), v(0.0, 0.0, 555.0), red),   // left wall x=555
            quad(v(0.0, 0.0, 0.0), v(0.0, 555.0, 0.0), v(0.0, 0.0, 555.0), green),   // right wall x=0
            quad(v(0.0, 0.0, 0.0), v(555.0, 0.0, 0.0), v(0.0, 0.0, 555.0), white),   // floor
            quad(v(0.0, 555.0, 0.0), v(555.0, 0.0, 0.0), v(0.0, 0.0, 555.0), white), // ceiling
            quad(v(0.0, 0.0, 555.0), v(555.0, 0.0, 0.0), v(0.0, 555.0, 0.0), white), // back wall
            Object { shape: Shape::Box(RotBox::new(v(165.0, 330.0, 165.0), 15.0, v(265.0, 0.0, 295.0))), albedo: white, emission: Vec3::ZERO },
            Object { shape: Shape::Box(RotBox::new(v(165.0, 165.0, 165.0), -18.0, v(130.0, 0.0, 65.0))), albedo: white, emission: Vec3::ZERO },
        ];
        // light: u along x, v along z so u x v = (130,0,0)x(0,0,105) = -y (faces down)
        let light = Quad::new(v(213.0, 554.0, 227.0), v(130.0, 0.0, 0.0), v(0.0, 0.0, 105.0));
        assert!(light.n.y < 0.0, "light must face down");
        objects.push(Object { shape: Shape::Quad(light.clone()), albedo: Vec3::ZERO, emission: le });
        let light_idx = objects.len() - 1;
        Scene { objects, light, light_idx, light_emission: le }
    }

    pub fn intersect(&self, r: &Ray, tmin: f64, mut tmax: f64) -> Option<Hit> {
        let mut best = None;
        for (i, o) in self.objects.iter().enumerate() {
            let h = match &o.shape { Shape::Quad(q) => q.intersect(r, tmin, tmax), Shape::Box(b) => b.intersect(r, tmin, tmax) };
            if let Some((t, n)) = h { tmax = t; best = Some(Hit { t, n, obj: i }); }
        }
        best
    }

    pub fn occluded(&self, r: &Ray, tmin: f64, tmax: f64) -> bool {
        self.objects.iter().enumerate().any(|(i, o)| i != self.light_idx && match &o.shape {
            Shape::Quad(q) => q.intersect(r, tmin, tmax).is_some(),
            Shape::Box(b) => b.intersect(r, tmin, tmax).is_some(),
        })
    }
}
