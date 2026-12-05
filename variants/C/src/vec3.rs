use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Vec3 { pub x: f64, pub y: f64, pub z: f64 }

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };
    #[inline] pub const fn new(x: f64, y: f64, z: f64) -> Self { Vec3 { x, y, z } }
    #[inline] pub fn splat(v: f64) -> Self { Vec3::new(v, v, v) }
    #[inline] pub fn dot(self, o: Vec3) -> f64 { self.x * o.x + self.y * o.y + self.z * o.z }
    #[inline] pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    #[inline] pub fn length_squared(self) -> f64 { self.dot(self) }
    #[inline] pub fn length(self) -> f64 { self.length_squared().sqrt() }
    #[inline] pub fn normalize(self) -> Vec3 { self / self.length() }
    #[inline] pub fn max_component(self) -> f64 { self.x.max(self.y).max(self.z) }
    #[inline] pub fn is_finite(self) -> bool { self.x.is_finite() && self.y.is_finite() && self.z.is_finite() }
}

impl Add for Vec3 { type Output = Vec3; #[inline] fn add(self, o: Vec3) -> Vec3 { Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl AddAssign for Vec3 { #[inline] fn add_assign(&mut self, o: Vec3) { *self = *self + o; } }
impl Sub for Vec3 { type Output = Vec3; #[inline] fn sub(self, o: Vec3) -> Vec3 { Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul<f64> for Vec3 { type Output = Vec3; #[inline] fn mul(self, s: f64) -> Vec3 { Vec3::new(self.x * s, self.y * s, self.z * s) } }
impl Mul<Vec3> for f64 { type Output = Vec3; #[inline] fn mul(self, v: Vec3) -> Vec3 { v * self } }
impl Mul for Vec3 { type Output = Vec3; #[inline] fn mul(self, o: Vec3) -> Vec3 { Vec3::new(self.x * o.x, self.y * o.y, self.z * o.z) } }
impl MulAssign for Vec3 { #[inline] fn mul_assign(&mut self, o: Vec3) { *self = *self * o; } }
impl MulAssign<f64> for Vec3 { #[inline] fn mul_assign(&mut self, s: f64) { *self = *self * s; } }
impl Div<f64> for Vec3 { type Output = Vec3; #[inline] fn div(self, s: f64) -> Vec3 { self * (1.0 / s) } }
impl Neg for Vec3 { type Output = Vec3; #[inline] fn neg(self) -> Vec3 { Vec3::new(-self.x, -self.y, -self.z) } }

#[derive(Clone, Copy, Debug)]
pub struct Ray { pub o: Vec3, pub d: Vec3 }
impl Ray {
    #[inline] pub fn new(o: Vec3, d: Vec3) -> Self { Ray { o, d } }
    #[inline] pub fn at(&self, t: f64) -> Vec3 { self.o + self.d * t }
}
