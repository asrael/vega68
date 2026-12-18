mod common;

use std::path::Path;

use vega68::System;
use vega68::system::LINE_CYCLES;
use vega68::vdp;

#[test]
#[ignore = "measurement, not a check: cargo test -p vega68 --test calibrate -- --ignored --nocapture"]
fn instructions_per_line_on_the_demo_and_sound_carts() {
    let Some(bios) = common::build_bios() else {
        return;
    };
    let root = xtask::repo_root().unwrap();
    let tmp = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let demo = xtask::build_cart(&root.join("carts/demo"), tmp).unwrap();
    let sound = xtask::build_cart(&root.join("host/emu/tests/fixtures/sound"), tmp).unwrap();

    for (name, path, frames) in [("demo", demo, 600), ("sound", sound, 120)] {
        let mut sys = System::new(&bios, &std::fs::read(path).unwrap()).unwrap();

        for _ in 0..frames {
            sys.run_frame();
        }

        let cpu = &sys.cpu;

        if cpu.full_retired == 0 {
            let per_frame = cpu.retired / frames as u64;

            println!("{name}: {per_frame} instructions/frame, never awake for a whole line");
            continue;
        }

        let cpi = cpu.full_cycles as f64 / cpu.full_retired as f64;
        let per_line = LINE_CYCLES as f64 / cpi;
        let lines = (frames * vdp::LO.lines) as f64;
        let awake = 100.0 * cpu.retired as f64 / per_line / lines;

        println!(
            "{name}: {per_line:.0} instructions/line, {cpi:.2} cycles/instruction, \
             awake {awake:.1}% of the frame"
        );
    }
}
