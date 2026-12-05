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
