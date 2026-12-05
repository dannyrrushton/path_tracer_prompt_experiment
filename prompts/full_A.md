Write a path tracer in Rust that renders the Cornell box.

## Harness contract (identical for every variant)
- Work only inside the directory `/home/user/pt-exp/A`. Create a Rust (edition 2021) cargo project there; it must build with `cargo build --release`. Any crates.io crates are allowed.
- The binary must accept `--width W --height H --spp N --out FILE.png` (defaults 512, 512, 64, out.png) and write a PNG.
- While testing, never render above 64 spp at 512x512 (the machine has 4 cores shared with other jobs).
- You can look at a rendered PNG with the Read tool.
- Do not spawn subagents.
- When finished, reply with: what you built, the final command you ran, and any known issues. Keep it under 150 words.
