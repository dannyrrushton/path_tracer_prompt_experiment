use pathtracer::{camera::Camera, render::render, scene::Scene, vec3::Vec3};

fn main() {
    let (mut w, mut h, mut spp, mut out, mut seed) = (512u32, 512u32, 64u32, String::from("out.png"), 1u64);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let val = |i: usize| args.get(i + 1).unwrap_or_else(|| { eprintln!("missing value for {}", args[i]); std::process::exit(2) }).clone();
        let num = |i: usize| -> u64 { val(i).parse().unwrap_or_else(|_| { eprintln!("bad number for {}", args[i]); std::process::exit(2) }) };
        match args[i].as_str() {
            "--width" => w = num(i) as u32,
            "--height" => h = num(i) as u32,
            "--spp" => spp = num(i) as u32,
            "--out" => out = val(i),
            "--seed" => seed = num(i),
            other => { eprintln!("unknown argument {other}\nusage: pathtracer [--width W] [--height H] [--spp N] [--out FILE.png] [--seed S]"); std::process::exit(2) }
        }
        i += 2;
    }
    if w == 0 || h == 0 || spp == 0 { eprintln!("width, height, spp must be > 0"); std::process::exit(2); }
    let scene = Scene::cornell();
    let cam = Camera::new(Vec3::new(278.0, 278.0, -800.0), Vec3::new(278.0, 278.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 40.0, w as f64 / h as f64);
    let t0 = std::time::Instant::now();
    let buf = render(&scene, &cam, w, h, spp, seed);
    image::save_buffer(&out, &buf, w, h, image::ColorType::Rgb8).expect("failed to write PNG");
    eprintln!("rendered {w}x{h} @ {spp} spp in {:.2}s -> {out}", t0.elapsed().as_secs_f64());
}
