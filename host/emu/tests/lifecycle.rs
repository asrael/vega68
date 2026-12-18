mod common;

use common::{assert_cart, build, build_bios, run_until, wait_for_done};
use vega68::bus::{CART_BASE, PAD_DOWN, PAD_L, PAD_LEFT, PAD_RIGHT, PAD_START, RAM_BASE};
use vega68::{System, cart};

#[test]
fn reset_restarts_the_cart_window_and_restores_the_machine() {
    let Some(sys) = assert_cart("reset", "boot\nboot\nboot\nok\n") else {
        return;
    };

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
    let Some(_) = assert_cart("startup", "fresh\nfresh\n") else {
        return;
    };
}

#[test]
fn reload_preserves_cart_noinit_and_reports_the_reload_reason() {
    let Some((bios, file)) = build("reload") else {
        return;
    };

    let mut sys = System::new(&bios, &file).unwrap();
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
    let Some(bios) = build_bios() else {
        return;
    };

    let vector = |n: usize| u32::from_be_bytes(bios[n * 4..n * 4 + 4].try_into().unwrap());
    let (fault, stub, line, vblank) = (vector(2), vector(25), vector(28), vector(30));

    for n in 2..32 {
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
fn a_cart_cannot_take_over_a_vector() {
    let Some(bios) = build_bios() else {
        return;
    };

    #[rustfmt::skip]
    let code = [
        0x23, 0xFC, 0x12, 0x34, 0x56, 0x78, 0x00, 0x00, 0x00, 0x78,
        0x4E, 0x75,
    ];
    let mut image = cart::MAGIC.to_vec();

    for word in [cart::VERSION, CART_BASE + cart::HEADER_LEN as u32, 0] {
        image.extend_from_slice(&word.to_be_bytes());
    }

    image.extend_from_slice(&code);

    let mut sys = System::new(&bios, &image).unwrap();

    run_until(&mut sys, 0, "fault");

    assert_eq!(sys.bus.mem[..bios.len()], bios[..], "the rom changed");
    assert!(
        !String::from_utf8_lossy(&sys.bus.debug_out).contains("cart returned"),
        "the write to the vblank vector went through and the cart ran on"
    );
}

#[test]
fn a_wild_write_lands_in_the_fault_monitor() {
    let Some((bios, image)) = build("wild") else {
        return;
    };

    let mut sys = System::new(&bios, &image).unwrap();

    run_until(&mut sys, 0, "fault");

    for _ in 0..4 {
        sys.run_frame();
    }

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
fn the_monitor_shows_unmapped_memory_as_dashes() {
    let Some((bios, image)) = build("monitor") else {
        return;
    };

    let mut sys = System::new(&bios, &image).unwrap();

    run_until(&mut sys, 0, "boom");

    let press = |sys: &mut System, pad: u16| {
        let mark = sys.bus.debug_out.len();

        sys.bus.pads[0] = pad;
        sys.run_frame();
        sys.bus.pads[0] = 0;
        sys.run_frame();

        String::from_utf8_lossy(&sys.bus.debug_out[mark..]).into_owned()
    };

    press(&mut sys, PAD_L);
    assert!(
        press(&mut sys, PAD_L).contains("\n03000000:"),
        "L twice did not reach the vram preset"
    );

    assert_eq!(
        press(&mut sys, PAD_LEFT),
        format!("\n02ffff00:{}", " --".repeat(16)),
        "the row below vram, where nothing is mapped"
    );

    let out = press(&mut sys, PAD_RIGHT);

    assert!(
        out.starts_with("\n03000000: ") && !out.contains('-'),
        "back in vram the monitor did not read real bytes:\n{out}"
    );
}

#[test]
fn a_cart_can_drop_into_the_monitor() {
    let Some((bios, image)) = build("monitor") else {
        return;
    };

    let mut sys = System::new(&bios, &image).unwrap();

    run_until(&mut sys, 0, "boom");

    for _ in 0..4 {
        sys.run_frame();
    }

    assert_eq!(String::from_utf8_lossy(&sys.bus.debug_out), "boom\n");
}

#[test]
fn an_illegal_instruction_reaches_the_baked_fault_vector() {
    let Some((bios, image)) = build("fault") else {
        return;
    };

    let mut sys = System::new(&bios, &image).unwrap();

    run_until(&mut sys, 0, "fault");

    let out = String::from_utf8_lossy(&sys.bus.debug_out).into_owned();

    assert!(out.starts_with("pre\n"), "output:\n{out}");
    assert!(out.contains("pc="), "no frame dump:\n{out}");
    assert!(
        !out.contains("post"),
        "execution resumed past the fault:\n{out}"
    );

    let mark = sys.bus.debug_out.len();

    for _ in 0..4 {
        sys.run_frame();
    }

    assert!(
        !sys.bus.debug_out[mark..].contains(&b'!'),
        "the cart's vblank handler kept running through the post-mortem"
    );
}

#[test]
fn the_monitor_freezes_a_cart_that_returns() {
    let Some((bios, image)) = build("terminal") else {
        return;
    };

    let mut sys = System::new(&bios, &image).unwrap();

    run_until(&mut sys, 0, "cart returned");

    for _ in 0..4 {
        sys.run_frame();
    }

    assert_eq!(
        String::from_utf8_lossy(&sys.bus.debug_out),
        "\u{4}vega68: cart returned\n"
    );
}

#[test]
fn the_monitor_answers_the_pad_and_resets_on_start() {
    let Some((bios, image)) = build("fault") else {
        return;
    };

    let mut sys = System::new(&bios, &image).unwrap();

    run_until(&mut sys, 0, "fault");

    let tail = |sys: &mut System, pad: u16| {
        let mark = sys.bus.debug_out.len();

        sys.bus.pads[0] = pad;
        sys.run_frame();
        sys.bus.pads[0] = 0;
        sys.run_frame();

        String::from_utf8_lossy(&sys.bus.debug_out[mark..]).into_owned()
    };

    assert!(
        tail(&mut sys, PAD_DOWN).contains("\n02000010:"),
        "down did not scroll the window"
    );
    assert!(
        tail(&mut sys, PAD_L).contains("\n02020000:"),
        "L did not jump to the next preset"
    );

    let mark = sys.bus.debug_out.len();

    sys.bus.pads[0] = PAD_START;
    sys.run_frame();
    sys.bus.pads[0] = 0;
    run_until(&mut sys, mark, "pre\n");

    let resets = String::from_utf8_lossy(&sys.bus.debug_out[mark..])
        .matches("pre\n")
        .count();

    assert_eq!(resets, 1, "holding start reset the machine repeatedly");
}
