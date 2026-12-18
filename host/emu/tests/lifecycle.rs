mod common;

use common::{assert_cart, bios, boot, cart, run_until, wait_for_done};
use vega68::System;
use vega68::bus::{
    BIOS_PARTITION, CART_BASE, PAD_A, PAD_DOWN, PAD_L, PAD_LEFT, PAD_RIGHT, PAD_START, PAD_UP,
    RAM_BASE, STACK_TOP, VRAM_BASE,
};

fn settle(sys: &mut System) {
    for _ in 0..4 {
        sys.run_frame();
    }
}

#[test]
fn reset_restarts_the_cart_window_and_restores_the_machine() {
    let sys = assert_cart("reset", "boot\nboot\nboot\nok\n");

    assert_eq!(
        sys.bus.reset_reason, 1,
        "the warm-boot flag did not survive the crt0 re-entry"
    );

    assert_eq!(
        sys.bus.read_u32(RAM_BASE),
        0,
        "reset left the cart's vblank hook installed"
    );
    assert_eq!(
        sys.bus.read_u32(RAM_BASE + 4),
        0,
        "reset left the cart's line hook installed"
    );
    assert_eq!(
        sys.bus.irq_enable, 0,
        "reset left an interrupt source enabled"
    );
    assert_eq!(sys.bus.mode_next, 0, "reset left the screen in hi-res");
}

#[test]
fn every_boot_starts_the_cart_from_its_initial_data() {
    assert_cart("startup", "fresh\nfresh\n");
}

#[test]
fn reload_preserves_cart_noinit_and_reports_the_reload_reason() {
    let file = cart("reload");
    let mut sys = System::new(&bios(), &file).unwrap();

    wait_for_done(&mut sys, 0, "cold\n");

    sys.reload(&file).unwrap();
    assert_eq!(
        sys.bus.reset_reason, 2,
        "reset_reason is not V68_RESET_RELOAD after reload"
    );

    let mark = sys.bus.debug_out.len();
    wait_for_done(&mut sys, mark, "reload ok\n");
}

#[test]
fn every_baked_vector_slot_is_filled() {
    let bios = bios();
    let vector = |n: usize| u32::from_be_bytes(bios[n * 4..n * 4 + 4].try_into().unwrap());
    let (fault, stub, line, vblank) = (vector(2), vector(25), vector(28), vector(30));

    assert_eq!(vector(0), STACK_TOP, "the stack does not start at the top");

    for n in 1..32 {
        let v = vector(n);

        assert!(
            v >= 0x400 && (v as usize) < bios.len() && v % 2 == 0,
            "vector {n} ({v:#x}) does not point at rom code"
        );
    }

    assert!(
        (2..25).all(|n| vector(n) == fault),
        "vectors 2..=24 do not share one fault handler"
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
fn a_wild_write_lands_in_the_fault_monitor() {
    let image = cart("wild");
    let mut sys = System::new(&bios(), &image).unwrap();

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
        (CART_BASE..CART_BASE + image.len() as u32).contains(&field("pc=")),
        "the dump does not point into the cart:\n{out}"
    );
    assert!(!sys.cpu.halted, "the monitor is not running");
}

#[test]
fn the_monitor_browses_memory_and_resets_on_start() {
    let mut sys = boot("monitor");

    run_until(&mut sys, 0, "boom");

    let press = |sys: &mut System, pad: u16| {
        let mark = sys.bus.debug_out.len();

        sys.bus.pads[0] = pad;
        sys.run_frame();
        sys.bus.pads[0] = 0;
        sys.run_frame();

        String::from_utf8_lossy(&sys.bus.debug_out[mark..]).into_owned()
    };
    let row = |address: u32| format!("\n{address:08x}:");

    assert_eq!(press(&mut sys, 0), "", "the monitor spoke unprompted");
    assert!(
        press(&mut sys, PAD_DOWN).starts_with(&row(RAM_BASE + 16)),
        "down did not scroll the window"
    );
    assert!(
        press(&mut sys, PAD_UP).starts_with(&row(RAM_BASE)),
        "up did not scroll back"
    );
    assert!(
        press(&mut sys, PAD_L).starts_with(&row(RAM_BASE + BIOS_PARTITION)),
        "L did not jump to cart ram"
    );
    assert!(
        press(&mut sys, PAD_L).starts_with(&row(VRAM_BASE)),
        "L twice did not reach the vram preset"
    );
    assert_eq!(
        press(&mut sys, PAD_LEFT),
        format!("{}{}", row(VRAM_BASE - 256), " --".repeat(16)),
        "the row below vram, where nothing is mapped"
    );

    let out = press(&mut sys, PAD_RIGHT);

    assert!(
        out.starts_with(&row(VRAM_BASE)) && !out.contains('-'),
        "back in vram the monitor did not read real bytes:\n{out}"
    );

    let page = press(&mut sys, PAD_A);

    assert_eq!(page.lines().count(), 17, "A did not dump a page:\n{page}");
    assert!(
        page.starts_with(&row(VRAM_BASE)) && page.contains(&row(VRAM_BASE + 240)),
        "the page does not run from the cursor:\n{page}"
    );

    let mark = sys.bus.debug_out.len();

    sys.bus.pads[0] = PAD_START;
    sys.run_frame();
    sys.bus.pads[0] = 0;
    run_until(&mut sys, mark, "boom\n");

    let resets = String::from_utf8_lossy(&sys.bus.debug_out[mark..])
        .matches("boom\n")
        .count();

    assert_eq!(resets, 1, "holding start reset the machine repeatedly");
}

#[test]
fn the_monitor_freezes_a_cart_that_returns() {
    let mut sys = boot("terminal");

    run_until(&mut sys, 0, "cart returned");

    settle(&mut sys);

    assert_eq!(
        String::from_utf8_lossy(&sys.bus.debug_out),
        "\u{4}vega68: cart returned\n"
    );
}
