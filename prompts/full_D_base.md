You are one agent in a multi-agent program. Here is the whole program for context; you execute ONLY the role named at the bottom.

# program cornell_pathtracer
> Agents are threads. `spawn` starts a delegate with a role; `join` blocks the main agent until all named delegates return.

## include
- spec.md        <!-- same scene/renderer spec as variant B -->
- contract.md

## role architect
owns: Cargo.toml, src/main.rs, src/math.rs, INTERFACES.md
task: Create the crate. Write math.rs fully (Vec3, Ray, Onb, rng). Define every cross-module type and fn signature
      as stubs (`todo!()`) in src/geometry.rs, src/material.rs, src/render.rs so `cargo check` passes.
      Document the contracts in INTERFACES.md. Do not implement the stubs.

## await architect

## spawn geometry  as role geometer
owns: src/geometry.rs
task: Quad and rotated box intersection, the Cornell scene builder, light-sampling (point + pdf on the area light).

## spawn materials as role shader
owns: src/material.rs
task: Lambertian BSDF: eval, cosine-weighted sample, pdf. Emission.

## spawn renderer as role integrator
owns: src/render.rs
task: Camera, path-tracing integrator with NEE + Russian roulette, rayon parallel loop, PNG output, CLI wiring.

rules for spawned roles: edit only owned files; code against INTERFACES.md; if a contract is wrong, note it in
your reply instead of editing another role's file; `cargo check` must pass for your file.

## join geometry, materials, renderer

## role tester
owns: everything
task: `cargo build --release`, run unit tests, render at 32 spp, inspect the PNG against the spec's expected result,
      fix integration bugs. Report.

--- included spec.md ---
## Scene and renderer spec
Renderer: unidirectional Monte Carlo path tracer.
- Lambertian diffuse surfaces only; cosine-weighted hemisphere sampling.
- Next-event estimation: at each diffuse hit, sample a point on the area light explicitly (shadow ray), combine with BSDF sampling so light is not double counted (either MIS or "emission only counted on camera rays / after specular" convention).
- Russian roulette after depth 3; hard cap depth 50.
- Parallelize across rows/tiles with rayon. Fast, seedable per-pixel RNG (e.g. PCG or xorshift), no global locks.
- Output: average samples in linear space, clamp, gamma 2.2 (or sRGB), write 8-bit PNG.
Scene (classic Cornell box, units in mm, box spans 0..555 on every axis, y is up, open side faces -z):
- Floor y=0, ceiling y=555, back wall z=555: white (0.73, 0.73, 0.73).
- Left wall x=555: red (0.65, 0.05, 0.05). Right wall x=0: green (0.12, 0.45, 0.15).
- Area light: quad on the ceiling from x=213..343, z=227..332, y=554, facing down, emission (15, 15, 15).
- Tall box: 165 x 330 x 165, white, rotated +15 degrees about y, translated to (265, 0, 295).
- Short box: 165 x 165 x 165, white, rotated -18 degrees about y, translated to (130, 0, 65).
- Camera: position (278, 278, -800), looking at (278, 278, 0), up (0,1,0), vertical FOV 40 degrees.
Expected result: red wall on the image left, green on the right, soft shadows, color bleeding onto the boxes, no fireflies at 64 spp beyond normal noise, no NaNs/black pixels.

--- included contract.md ---
## Harness contract (identical for every variant)
- Work only inside the directory `/home/user/pt-exp/D`. Create a Rust (edition 2021) cargo project there; it must build with `cargo build --release`. Any crates.io crates are allowed.
- The binary must accept `--width W --height H --spp N --out FILE.png` (defaults 512, 512, 64, out.png) and write a PNG.
- While testing, never render above 64 spp at 512x512 (the machine has 4 cores shared with other jobs).
- You can look at a rendered PNG with the Read tool.
- Do not spawn subagents.
- When finished, reply with: what you built, the final command you ran, and any known issues. Keep it under 150 words.
