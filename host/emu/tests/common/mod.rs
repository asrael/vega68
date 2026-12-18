#![allow(dead_code)]

use vega68::System;

use std::path::Path;

pub const DONE: u8 = 0x04;
pub const MAX_FRAMES: usize = 1000;

pub fn assert_cart(fixture: &str, expected: &str) -> System {
    let mut sys = boot(fixture);

    wait_for_done(&mut sys, 0, expected);

    sys
}

pub fn bios() -> Vec<u8> {
    std::fs::read(xtask::build_bios().unwrap()).unwrap()
}

pub fn boot(fixture: &str) -> System {
    System::new(&bios(), &cart(fixture)).unwrap()
}

pub fn cart(fixture: &str) -> Vec<u8> {
    let dir = xtask::repo_root()
        .unwrap()
        .join("host/emu/tests/fixtures")
        .join(fixture);
    let v68 = xtask::build_cart(&dir, Path::new(env!("CARGO_TARGET_TMPDIR"))).unwrap();

    std::fs::read(v68).unwrap()
}

pub fn fnv1a64(frame: &[i16]) -> u64 {
    vega68::fnv1a64(frame.iter().flat_map(|s| s.to_le_bytes()))
}

pub fn run_until(sys: &mut System, from: usize, needle: &str) {
    let want = needle.as_bytes();

    for frame in 0..MAX_FRAMES {
        sys.run_frame();

        let seen = &sys.bus.debug_out[from..];

        if seen.windows(want.len()).any(|w| w == want) {
            return;
        }

        assert!(
            frame + 1 < MAX_FRAMES,
            "{needle:?} never appeared in {MAX_FRAMES} frames; output so far:\n{}",
            String::from_utf8_lossy(&sys.bus.debug_out)
        );
    }
}

pub fn wait_for_done(sys: &mut System, from: usize, expected: &str) {
    for frame in 0..MAX_FRAMES {
        sys.run_frame();

        if let Some(pos) = sys.bus.debug_out[from..].iter().position(|&b| b == DONE) {
            let cut = from + pos + 1;
            let mut want = expected.as_bytes().to_vec();
            want.push(DONE);

            assert_eq!(
                String::from_utf8_lossy(&sys.bus.debug_out[from..cut]),
                String::from_utf8_lossy(&want)
            );
            return;
        }

        assert!(
            frame + 1 < MAX_FRAMES,
            "{expected:?} did not finish in {MAX_FRAMES} frames; output so far:\n{}",
            String::from_utf8_lossy(&sys.bus.debug_out[from..])
        );
    }
}
