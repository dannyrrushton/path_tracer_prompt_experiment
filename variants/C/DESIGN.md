# Path tracer design
## Modules
- `vec3.rs`: `Vec3 {x,y,z: f64}` with ops (+,-,*,/, dot, cross, normalize, mul elementwise), `Ray {o, d}`.
- `rng.rs`: `Pcg32` (PCG-XSH-RR), seeded per pixel from hash(x, y, seed); `next_f64()` in [0,1).
- `geometry.rs`: `Quad {q, u, v, n, area}` (point q + s*u + t*v, s,t in [0,1]); `RotBox {half, center, cos, sin}`
  (axis-aligned box in local space, rotated about y by theta and translated). `Hit {t, p, n, mat}`.
- `sampling.rs`: cosine hemisphere sampler, orthonormal basis.
- `scene.rs`: Cornell box construction, `Scene::intersect(ray, tmax)`, light quad.
- `camera.rs`: pinhole camera from (eye, look_at, up, vfov, aspect).
- `render.rs`: radiance estimator, rayon over rows, PNG output. `main.rs`: CLI parsing.
## Intersection math
- Quad: n = normalize(u x v). t = dot(n, q - o) / dot(n, d) (reject |denom|<eps, t<=tmin).
  p = o + t d; w = (u x v)/|u x v|^2; alpha = dot(w, (p-q) x v), beta = dot(w, u x (p-q)); hit iff both in [0,1].
- Rotated box: transform ray to local frame (translate by -center, rotate by -theta about y), slab test against
  [-half, half]; normal = axis of the entry (or exit if inside) slab with sign; rotate normal back by +theta.
  Rotation about y by theta: x' = cos x + sin z, z' = -sin x + cos z.
## Sampling
- Cosine hemisphere: r = sqrt(u1), phi = 2 pi u2, local (r cos phi, r sin phi, sqrt(1-u1)).
  pdf(w) = cos(theta)/pi. Lambertian f = albedo/pi, so f*cos/pdf = albedo (throughput *= albedo).
  Check: E[cos/pdf] = E[pi] = pi = integral of cos over hemisphere.
- Light sampling: uniform on quad, p = q + u1 u + u2 v, pdf_area = 1/A. Solid-angle pdf = d^2 / (|cos_l| A).
  Direct = f * Le * cos_s * cos_l / d^2 * A (if unoccluded and cos_l>0, i.e. light faces the point).
## Integrator (NEE, no double counting)
- Emission added only on camera rays (depth 0) -- the "count emission only on camera/specular rays" convention;
  every diffuse vertex adds NEE, BSDF-sampled rays that hit the light contribute 0 emission.
- Light is one-sided (emits toward -y). Russian roulette after depth 3: q = clamp(max(throughput),0.05,0.95);
  continue with prob q, throughput /= q. Hard cap 50 bounces.
- Rays offset by eps * n (n flipped to face the incoming ray) to avoid self-intersection.
## Variance
- First diffuse vertex: light and BSDF uniforms come from jittered sqrt(N)^2 strata (shuffled independently).
## Output
- Per pixel: average N jittered samples (linear), drop NaN/inf samples, clamp to [0,1], gamma 1/2.2, 8-bit RGB PNG
  via `image` crate. Rows parallelised with rayon `par_chunks_mut`; each pixel owns its RNG (no locks).
