Build the renderer described in the spec below using this process, in order:
1. PLAN: write DESIGN.md (max 40 lines): modules, key types, the math for each sampling routine and its pdf.
2. TEST FIRST: write unit tests for vector math, ray-quad intersection, ray-box (rotated) intersection, and the cosine-hemisphere sampler (check that the estimator of the integral of cos over the hemisphere converges to pi).
3. IMPLEMENT until `cargo test` passes.
4. VERIFY: render at 32 spp, open the PNG, compare it against the expected result in the spec, and fix anything wrong. Repeat at most 3 times.
