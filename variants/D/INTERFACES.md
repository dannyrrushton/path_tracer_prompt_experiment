# INTERFACES — cornell_pathtracer

Crate: binary `cornell_pathtracer`, edition 2021, deps `rayon = "1.12"`, `png = "0.18"`.
Modules (all declared in `main.rs`): `math` (architect, done), `geometry` (geometer),
`material` (shader), `render` (integrator). Signatures in the stub files are FIXED; do not
change them. You may add private helpers/fields and `#[cfg(test)]` tests in your own file.
Remove the `#![allow(unused_variables, dead_code)]` line from your file if you want.

## Global conventions
- `f64` everywhere. Units mm. y up. Right-handed. `math::EPS = 1e-3` is the t_min for
  secondary/shadow rays.
- All directions passed between modules are UNIT vectors.
- `wo` = direction toward the previous vertex (i.e. `-ray.dir`), `wi` = direction toward the
  next vertex / light. Both point AWAY from the surface.
- `Hit::n` is the unit normal flipped to face the incoming ray (`n.dot(ray.dir) <= 0`);
  `Hit::front_face` = ray hit the side the geometric normal (u x v) points to.
- Colors are linear RGB `Vec3`; component-wise product is `a * b` (or `a.mul_elem(b)`).
- RNG: `math::Rng` (PCG32). `next_f64()` in [0,1). Never share an Rng between threads.

## math.rs (implemented)
`Vec3 {x,y,z}` + ops (`+ - neg`, `Vec3*Vec3` elementwise, `*f64`, `f64*Vec3`, `/f64`, `[i]`),
`dot, cross, length, length_squared, normalize, mul_elem, max_component, min_elem, max_elem,
is_finite, is_zero, rotate_y(deg)`, consts `ZERO, ONE`, `splat`.
`rotate_y(deg)`: x' = c*x + s*z, z' = -s*x + c*z (so +90 maps +x to -z). Use this for box rotation.
`Ray {origin, dir}`, `Ray::new`, `at(t)`.
`Onb::from_w(n)` (n unit) -> `{u,v,w=n}`; `to_world(local)`, `to_local(world)`; local z = normal.
`Rng::new(seed, stream)`, `Rng::for_pixel(seed, x, y, width)`, `next_u32`, `next_f64`.
`PI`, `INV_PI`, `EPS`.

## geometry.rs (geometer)
- `type MaterialId = usize` (index into `Scene::materials`).
- `Hit { t, p, n, front_face, mat }` — see conventions.
- `Quad::new(q, u, v, mat)`: parallelogram `q + a u + b v`, a,b in [0,1]; `normal = normalize(u x v)`,
  `area = |u x v|`. `Quad::hit(ray, t_min, t_max)`: two-sided, None if parallel or outside.
- `RotatedBox::new(size, rot_y_deg, offset, mat)`: box [0,size] rotated by `rotate_y(rot_y_deg)`
  about the origin, THEN translated by `offset`. 6 quads with OUTWARD normals. `hit` = closest side.
- `Object::{Quad, Box}`, `Object::hit`.
- `AreaLight { quad, emission }`; `sample(rng) -> LightSample { p, n, pdf_area = 1/area, emission }`
  uniform by area; `n` is the light's geometric normal = emitting side (Cornell: (0,-1,0)).
  `area()`.
- `Scene { objects, materials, light }`; `hit(ray, t_min, t_max)` closest;
  `occluded(ray, t_min, t_max)` any-hit (shadow rays); `material(id)`.
- `cornell_box()`: exactly spec.md. Required facts:
  - walls: floor y=0, ceiling y=555, back z=555 white (0.73); left x=555 red (0.65,0.05,0.05);
    right x=0 green (0.12,0.45,0.15). No front wall (open toward -z).
  - light quad: x 213..343, z 227..332, y=554, built so `u x v` points -y
    (e.g. `q=(213,554,227), u=(130,0,0), v=(0,0,105)`), material emissive (15,15,15).
    The SAME quad is pushed into `objects` and stored in `light`.
  - tall box size (165,330,165), rot +15, offset (265,0,295); short box (165,165,165), rot -18,
    offset (130,0,65); both white.
  - Wall orientation does not matter for shading (normals are flipped toward the ray), but the
    light's orientation does.

## material.rs (shader)
- `Material { albedo, emission }`; `lambertian(albedo)` (emission ZERO), `emissive(albedo, emission)`.
- `eval(n, wo, wi)` = `albedo * INV_PI` if `n.dot(wi) > 0` else ZERO. (Cosine NOT included.)
- `sample(n, wo, rng) -> Option<BsdfSample { wi, f, pdf }>`: cosine-weighted hemisphere about `n`
  (use `Onb::from_w(n)`), `pdf = cos/pi`, `f = albedo/pi`. Return None if `pdf <= 1e-12`.
- `pdf(n, wo, wi)` = `max(0, n.wi) / pi`.
- `emitted(front_face)` = `emission` if front_face else ZERO. `is_emissive()` = emission non-zero.
- Throughput update the integrator will use: `beta *= f * |n.wi| / pdf` (== albedo for Lambertian).

## render.rs (integrator)
- `Args { width, height, spp, out, seed }`, `Default` = 512, 512, 64, "out.png", 0.
  `parse_args(iter_without_program_name) -> Result<Args, String>` for `--width --height --spp --out [--seed]`.
- `Camera::new(lookfrom, lookat, vup, vfov_deg, aspect)`, `Camera::cornell(aspect)`,
  `get_ray(s, t)`: s left->right, t BOTTOM->top, unit dir. Basis `w = norm(from-at)`,
  `u = norm(vup x w)`, `v = w x u` => u = (-1,0,0): red wall on the image LEFT.
- `radiance(scene, ray, rng) -> Vec3`: NEE + BSDF sampling. Light-counting convention (chosen,
  no MIS): add `material.emitted(front_face)` ONLY when depth == 0 (camera ray) — all later
  emission comes from NEE. NEE: `ls = scene.light.sample(rng)`; `d = ls.p - hit.p`; `wi = d/|d|`;
  `cos_l = ls.n.dot(-wi)`, require `cos_l > 0` and `hit.n.dot(wi) > 0`; shadow ray
  `scene.occluded(Ray(hit.p, wi), EPS, |d| - EPS)`; contribution
  `beta * f * cos_s * ls.emission * cos_l / (|d|^2 * ls.pdf_area)`. If a path hits an emitter
  at depth > 0, its emission is ignored (it was already counted by NEE); keep bouncing off it
  as a diffuse surface (albedo) or terminate — either is fine.
  Russian roulette after depth `RR_START_DEPTH` (3): `p = clamp(beta.max_component(), 0.05, 0.95)`.
  Hard cap `MAX_DEPTH` (50). Sanitize non-finite results to ZERO.
- `render(scene, cam, w, h, spp, seed) -> Vec<Vec3>` row-major, row 0 = TOP (so pixel row y uses
  `t = 1 - (y + jitter)/h`). rayon over rows; `Rng::for_pixel(seed, x, y, w)`.
- `write_png(path, w, h, pixels)`: clamp [0,1], gamma 1/2.2 (or sRGB), 8-bit RGB via `png` crate.

## main.rs (architect, done)
parse_args -> cornell_box() -> Camera::cornell(w/h) -> render -> write_png; prints timing to stderr.
