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
