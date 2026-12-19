mod common;

use common::{boot, cart, run_until};
use vega68::System;
use vega68::bus::{RAM_BASE, RAM_SIZE};
use vega68::cart::HEADER_LEN;

fn settle(sys: &mut System) {
    for _ in 0..4 {
        sys.run_frame();
    }
}

#[test]
fn reload_restarts_from_the_initial_data_and_keeps_noinit() {
    let file = cart("reload");
    let mut sys = System::new(&file).unwrap();

    run_until(&mut sys, 0, "fresh\ncold\n");

    sys.reload(&file).unwrap();

    let mark = sys.bus.debug_out.len();

    run_until(&mut sys, mark, "fresh\nkept\n");
}

#[test]
fn every_vector_slot_of_a_cart_is_filled() {
    let image = cart("terminal");
    let vector = |n: usize| u32::from_be_bytes(image[n * 4..n * 4 + 4].try_into().unwrap());
    let (fault, stub, line, vblank) = (vector(2), vector(25), vector(28), vector(30));

    assert_eq!(
        vector(0),
        RAM_BASE + RAM_SIZE,
        "the stack does not start at the top of ram"
    );

    for n in 1..256 {
        let v = vector(n) as usize;

        assert!(
            (HEADER_LEN..image.len()).contains(&v) && v % 2 == 0,
            "vector {n} ({v:#x}) does not point at cart code"
        );
    }

    assert!(
        (2..25).chain(32..256).all(|n| vector(n) == fault),
        "the exception and trap vectors do not share one fault handler"
    );
    assert!(
        [25, 26, 27, 29, 31].iter().all(|&n| vector(n) == stub),
        "the spare autovectors do not share one stub"
    );

    let mut handlers = [fault, stub, line, vblank];

    handlers.sort();
    assert!(
        handlers.windows(2).all(|w| w[0] != w[1]),
        "the fault, spare, line and vblank vectors are not four handlers: {handlers:x?}"
    );
}

#[test]
fn a_wild_write_reports_the_fault_and_exits() {
    let image = cart("wild");
    let mut sys = System::new(&image).unwrap();

    run_until(&mut sys, 0, "fault");

    settle(&mut sys);

    let out = String::from_utf8_lossy(&sys.bus.debug_out).into_owned();
    let field = |name: &str| {
        let at = out
            .find(name)
            .unwrap_or_else(|| panic!("no {name} in:\n{out}"))
            + name.len();

        u32::from_str_radix(&out[at..at + 8], 16).unwrap()
    };

    assert!(out.starts_with("pre\n"), "output:\n{out}");
    assert!(
        !out.contains("post"),
        "execution resumed past the fault:\n{out}"
    );
    assert_eq!(field("fv=") & 0xFFF, 0x008, "not a bus error:\n{out}");
    assert!(
        (HEADER_LEN..image.len()).contains(&(field("pc=") as usize)),
        "the dump does not point into the cart:\n{out}"
    );
    assert_eq!(sys.bus.exit, Some(1), "a fault did not exit with 1");
}

#[test]
fn returning_from_main_exits_with_its_value_and_stops_the_cart() {
    let mut sys = boot("terminal");

    sys.run_frame();
    settle(&mut sys);

    assert_eq!(sys.bus.exit, Some(7));
    assert_eq!(
        String::from_utf8_lossy(&sys.bus.debug_out),
        "",
        "the cart's vblank hook ran after it exited"
    );
}
