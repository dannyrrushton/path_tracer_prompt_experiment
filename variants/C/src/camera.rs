use crate::vec3::{Ray, Vec3};

pub struct Camera { origin: Vec3, lower_left: Vec3, horiz: Vec3, vert: Vec3 }

impl Camera {
    pub fn new(eye: Vec3, at: Vec3, up: Vec3, vfov_deg: f64, aspect: f64) -> Self {
        let h = (vfov_deg.to_radians() / 2.0).tan();
        let (vh, vw) = (2.0 * h, 2.0 * h * aspect);
        let w = (eye - at).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);
        let horiz = u * vw;
        let vert = v * vh;
        Camera { origin: eye, lower_left: eye - horiz / 2.0 - vert / 2.0 - w, horiz, vert }
    }
    /// s in [0,1] left->right, t in [0,1] bottom->top.
    pub fn ray(&self, s: f64, t: f64) -> Ray {
        Ray::new(self.origin, (self.lower_left + self.horiz * s + self.vert * t - self.origin).normalize())
    }
}
