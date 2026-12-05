#![allow(dead_code)] // API items (pdf, area, to_local) kept for the documented contract
mod geometry;
mod material;
mod math;
mod render;

use std::time::Instant;

fn main() {
    let args = match render::parse_args(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}");
            eprintln!("usage: cornell_pathtracer [--width W] [--height H] [--spp N] [--out FILE.png] [--seed S]");
            std::process::exit(2);
        }
    };
    let scene = geometry::cornell_box();
    let cam = render::Camera::cornell(args.width as f64 / args.height as f64);
    let start = Instant::now();
    let pixels = render::render(&scene, &cam, args.width, args.height, args.spp, args.seed);
    if let Err(e) = render::write_png(&args.out, args.width, args.height, &pixels) {
        eprintln!("error writing {}: {e}", args.out);
        std::process::exit(1);
    }
    eprintln!(
        "rendered {}x{} @ {} spp in {:.2}s -> {}",
        args.width,
        args.height,
        args.spp,
        start.elapsed().as_secs_f64(),
        args.out
    );
}
