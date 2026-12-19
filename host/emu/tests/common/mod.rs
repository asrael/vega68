#![allow(dead_code)]

use vega68::System;

use std::path::Path;

pub const MAX_FRAMES: usize = 1000;

pub fn assert_cart(fixture: &str, expected: &str) -> System {
    let mut sys = boot(fixture);

    run_until(&mut sys, 0, expected);

    assert_eq!(String::from_utf8_lossy(&sys.bus.debug_out), expected);

    sys
}

pub fn boot(fixture: &str) -> System {
    System::new(&cart(fixture)).unwrap()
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
    let found = |sys: &System| {
        sys.bus.debug_out[from..]
            .windows(needle.len())
            .any(|w| w == needle.as_bytes())
    };

    for _ in 0..MAX_FRAMES {
        sys.run_frame();

        if found(sys) || sys.bus.exit.is_some() {
            break;
        }
    }

    assert!(
        found(sys),
        "{needle:?} never appeared; output so far:\n{}",
        String::from_utf8_lossy(&sys.bus.debug_out[from..])
    );
}
