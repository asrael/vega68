mod common;

use common::{MAX_FRAMES, assert_cart, boot, fnv1a64, run_until};
use vega68::bus::{self, PAD_A, PAD_B, VRAM_BASE};
use vega68::{System, vdp};

#[test]
fn devkit_headers_agree_with_the_emulator() {
    let want = [
        ("V68_VRAM", bus::VRAM_BASE),
        ("V68_TILES", bus::VRAM_BASE),
        ("V68_TILEMAPS", vdp::TILEMAPS as u32),
        ("V68_SPRITES", vdp::SPRITES as u32),
        ("V68_SCROLL", vdp::SCROLL as u32),
        ("V68_SCROLL_HI_LINES", vdp::HI.line_h as u32),
        ("V68_PALETTE", bus::PALETTE_BASE),
        ("V68_TILES_HI", bus::HI_TILES_BASE),
        ("__data_start", bus::RAM_BASE),
        ("V68_VDP_STATUS", bus::VDP_STATUS),
        ("V68_IRQ_ENABLE", bus::IRQ_ENABLE),
        ("V68_IRQ_ACK", bus::IRQ_ACK),
        ("V68_LINE_COMPARE", bus::LINE_COMPARE),
        ("V68_BRIGHTNESS", bus::BRIGHTNESS),
        ("V68_LINE_INTERVAL", bus::LINE_INTERVAL),
        ("V68_SCREEN_MODE", bus::SCREEN_MODE),
        ("V68_PAD_1", bus::PAD_1),
        ("V68_PAD_2", bus::PAD_2),
        ("V68_MOUSE_X", bus::MOUSE_X),
        ("V68_MOUSE_Y", bus::MOUSE_Y),
        ("V68_MOUSE_BTN", bus::MOUSE_BTN),
        ("V68_DEBUG_PUTC", bus::DEBUG_PUTC),
        ("V68_EXIT", bus::EXIT),
        ("V68_AUDIO_CH(0)", bus::AUDIO_BASE),
        ("V68_AUDIO_KEYON", bus::AUDIO_GLOBAL),
        ("V68_VBLANK", 0x8000),
        ("V68_LINE_MASK", 0x01FF),
        ("V68_VRAM_SIZE", bus::VRAM_SIZE),
        ("V68_PALETTE_SIZE", bus::PALETTE_SIZE / 4),
        ("V68_BRIGHTNESS_LEVELS", u8::MAX as u32 + 1),
        ("V68_TILEMAP_COLS", vdp::TILEMAP_COLS as u32),
        ("V68_TILEMAP_ROWS", vdp::TILEMAP_ROWS as u32),
        (
            "V68_TILEMAP_CELLS",
            (vdp::TILEMAP_COLS * vdp::TILEMAP_ROWS) as u32,
        ),
        ("V68_TILEMAP_PLANES", vdp::TILEMAP_PLANES as u32),
        ("V68_SPRITE_COUNT", vdp::SPRITE_COUNT as u32),
        ("sizeof(V68_Sprite)", vdp::SPRITE_STRIDE as u32),
        ("sizeof(V68_Tilemap)", vdp::TILEMAP_STRIDE as u32),
        ("V68_HFLIP", 0x1000),
        ("V68_VFLIP", 0x2000),
        ("V68_HI", 0x4000),
        ("V68_PAD_UP", bus::PAD_UP as u32),
        ("V68_PAD_DOWN", bus::PAD_DOWN as u32),
        ("V68_PAD_LEFT", bus::PAD_LEFT as u32),
        ("V68_PAD_RIGHT", bus::PAD_RIGHT as u32),
        ("V68_PAD_A", bus::PAD_A as u32),
        ("V68_PAD_B", bus::PAD_B as u32),
        ("V68_PAD_X", bus::PAD_X as u32),
        ("V68_PAD_Y", bus::PAD_Y as u32),
        ("V68_PAD_START", bus::PAD_START as u32),
        ("V68_PAD_SELECT", bus::PAD_SELECT as u32),
        ("V68_PAD_L", bus::PAD_L as u32),
        ("V68_PAD_R", bus::PAD_R as u32),
        ("V68_MOUSE_L", bus::MOUSE_L as u32),
        ("V68_MOUSE_R", bus::MOUSE_R as u32),
    ];

    assert_cart(
        "abi",
        &want
            .iter()
            .map(|(name, value)| format!("{name} {value:08x}\n"))
            .collect::<String>(),
    );
}

#[test]
fn sound_devkit_plays_a_song_and_every_frame_matches_the_golden() {
    let mut sys = boot("sound");
    let mut heard = Vec::new();

    for frame in 0.. {
        if sys.bus.exit.is_some() {
            break;
        }

        assert!(frame < MAX_FRAMES, "the song never finished");

        sys.run_frame();
        heard.extend_from_slice(&sys.bus.apu.frame);
    }

    let peak = heard.iter().map(|&s| s.abs()).max().unwrap();

    assert_eq!(sys.bus.debug_out, b"ok\n");
    assert_eq!(sys.bus.exit, Some(0));
    assert!(peak > 300, "the song is inaudible (peak {peak})");
    assert_eq!(
        fnv1a64(&heard),
        0xf007_0e4c_55c8_da09,
        "the performance drifted from the golden"
    );
}

#[test]
fn sound_parser_accepts_the_grammar_and_rejects_bad_tokens_with_diagnostics() {
    assert_cart(
        "sound_parse",
        "parse ok\n\
         sound: s0 t0 bar0: bad token 'x9'\n\
         sound: s0 t0 bar0: bad token '-'\n\
         sound: s0 t0 bar0: bad token 'c1'\n\
         sound: s0 t0 bar0: bad token '~'\n\
         sound: s0 t0 bar0: empty group\n\
         sound: s0 t0 bar0: empty group\n\
         sound: bad channel\n\
         sound: bad patch\n\
         sound: s0 t0 bar0: bad token 'a2@0'\n\
         sound: s0 t0 bar0: bad token '[c3 d3'\n\
         sound: s0: uneven tracks\n\
         sound: bad loop section\n\
         sound: s0 t0 bar0: bad token '[c3]@0'\n\
         sound: s0 t0 bar0: bad token 'a2'\n\
         sound: s0 t0 bar10: bad token 'x9'\n\
         rejects ok\n",
    );
}

#[test]
fn sound_patches_devkit_keys_all_twelve_presets_audible_and_distinct() {
    let mut sys = boot("sound_patches");

    run_until(&mut sys, 0, "ok\n");
    let out = String::from_utf8_lossy(&sys.bus.debug_out).into_owned();
    let cut = out.find("ok\n").expect("run_until guarantees this") + "ok\n".len();

    let lines: Vec<&str> = out[..cut].lines().collect();
    assert_eq!(
        lines.len(),
        13,
        "expected 12 preset lines + ok, got:\n{out}"
    );
    assert_eq!(lines[12], "ok", "transcript did not end in ok:\n{out}");

    let mut fingerprints = Vec::new();
    for (i, line) in lines[..12].iter().enumerate() {
        assert!(line.ends_with(" on"), "preset {i} never keyed on: {line:?}");

        let want_prefix = format!("p{i} ");
        assert!(
            line.starts_with(&want_prefix),
            "preset {i} line out of order: {line:?}"
        );

        let bytes: Vec<u8> = line[want_prefix.len()..]
            .trim_end_matches(" on")
            .split(' ')
            .map(|tok| u8::from_str_radix(tok, 16).unwrap_or_else(|e| panic!("{tok:?}: {e}")))
            .collect();
        assert_eq!(bytes.len(), 5, "preset {i} tuple malformed: {line:?}");

        fingerprints.push(bytes);
    }

    for i in 0..fingerprints.len() {
        for j in (i + 1)..fingerprints.len() {
            assert_ne!(
                fingerprints[i], fingerprints[j],
                "presets {i} and {j} share a DT/MUL/algorithm fingerprint: {:?}",
                fingerprints[i]
            );
        }
    }
}

fn frame(sys: &System) -> impl Fn(usize, usize) -> u32 + use<> {
    let mut out = vec![0u32; vdp::HI.w * vdp::HI.h];
    let w = sys.mode().w;

    sys.render(&mut out);

    move |x, y| out[y * w + x]
}

fn press(sys: &mut System, pad: u16) {
    sys.bus.pads[0] = pad;

    for _ in 0..4 {
        sys.run_frame();
    }
}

#[test]
fn gfx_devkit_draws_at_both_resolutions_and_follows_the_pad_and_pointer() {
    const RED: u32 = 0x00FF_0000;
    const GREEN: u32 = 0x0000_FF00;
    const BLUE: u32 = 0x0000_00FF;
    const YELLOW: u32 = 0x00FF_FF00;
    const WHITE: u32 = 0x00FF_FFFF;

    let mut sys = assert_cart("gfx", "ok\n");

    sys.run_frame();
    assert_eq!(sys.mode().w, 640, "v68_mode did not reach the next frame");

    let at = frame(&sys);

    assert_eq!(at(0, 0), RED);
    assert_eq!(at(639, 359), GREEN, "canvas does not reach the corner");

    for i in 0..32 {
        assert_eq!(at(4 + i, 4 + i), BLUE, "diagonal broke at step {i}");
    }

    for (x, y) in [(200, 100), (229, 119), (215, 110)] {
        assert_eq!(at(x, y), YELLOW);
    }

    assert_ne!(at(230, 100), YELLOW, "fill bled right");
    assert_ne!(at(200, 120), YELLOW, "fill bled down");

    assert_eq!(at(347, 247), WHITE, "a 40 px sprite did not round up to 48");
    assert_ne!(at(348, 247), WHITE);
    assert_ne!(at(347, 248), WHITE, "a 40 px sprite grew past 48 rows");

    sys.bus.mouse = [100, 20];
    press(&mut sys, PAD_A);
    assert_eq!(sys.mode().w, 320, "A did not switch to lo-res exactly once");

    let at = frame(&sys);

    assert_eq!(at(0, 0), RED, "plot at (0,0) never reached the frame");
    assert_eq!(at(319, 179), GREEN, "canvas does not reach the corner");
    assert_eq!(at(1, 0), 0, "an unplotted pixel lost the backdrop");

    for i in 0..32 {
        assert_eq!(
            at(4 + i, 4 + i),
            BLUE,
            "diagonal broke crossing a cell boundary at step {i}"
        );
    }

    for (x, y) in [(200, 100), (229, 100), (200, 119), (229, 119), (215, 110)] {
        assert_eq!(at(x, y), YELLOW, "fill missed ({x},{y}) inside its rect");
    }

    for (x, y) in [(199, 100), (230, 100), (200, 99), (200, 120)] {
        assert_eq!(at(x, y), 0, "fill bled to ({x},{y}) outside its rect");
    }

    assert_eq!(at(100, 20), GREEN, "the pointer sprite is not at the mouse");
    assert_eq!(at(107, 27), GREEN);
    assert_ne!(at(108, 20), GREEN, "a size 0 sprite is more than one tile");

    press(&mut sys, PAD_B);

    let at = frame(&sys);

    assert_eq!(at(0, 2), BLUE, "v68_scroll did not move the plane by (4,2)");
    assert_ne!(at(100, 20), GREEN, "an off sprite still drew");
}

#[test]
fn text_draws_the_font_scaled_and_itoa_formats_every_i32() {
    const RED: u32 = 0x00FF_0000;
    const GREEN: u32 = 0x0000_FF00;

    let mut sys = assert_cart("text", "0 12345 -2147483648\n");

    sys.run_frame();

    let at = frame(&sys);
    let row = |x: usize, y: usize, color: u32| {
        (0..8).fold(0u8, |bits, i| bits << 1 | (at(x + i, y) == color) as u8)
    };

    for (y, want) in [0x3C, 0x66, 0x66, 0x7E, 0x66, 0x66, 0x66, 0x00]
        .into_iter()
        .enumerate()
    {
        assert_eq!(row(8, 8 + y, RED), want, "row {y} of A");
        assert_eq!(row(16, 8 + y, RED), 0, "an unprintable byte drew");
    }

    assert_eq!(row(8, 16, RED), 0x66, "a newline did not return to x");
    assert_eq!(row(8, 19, RED), 0x7E, "row 3 of H");

    for (x, y) in [(103, 59), (120, 61), (127, 62), (147, 64)] {
        assert_eq!(at(x, y), GREEN, "scaled text missed ({x},{y})");
    }

    for (x, y) in [
        (102, 59),
        (121, 59),
        (103, 58),
        (103, 62),
        (126, 62),
        (148, 62),
    ] {
        assert_eq!(at(x, y), 0, "scaled text bled to ({x},{y})");
    }
}

#[test]
fn memory_functions_work_called_by_hand_and_by_the_compiler() {
    assert_cart(
        "mem",
        "memset ok\nmemcpy ok\nmemmove ok\nmemcmp ok\nstruct ok\nzero ok\n",
    );
}

#[test]
fn math_helpers_divide_64_by_32_and_trace_a_parabolic_sine() {
    assert_cart("math", "divs ok\nfsin ok\nfcos ok\nrange ok\nrand ok\n");
}

#[test]
fn irq_devkit_installs_both_hooks_and_reports_the_measured_cadence() {
    let sys = assert_cart("irq", "ok\n");

    assert_eq!(sys.bus.mem[VRAM_BASE as usize + 4], 70, "fire count");
    assert_eq!(sys.bus.mem[VRAM_BASE as usize + 5], 40, "first line seen");
    assert_eq!(sys.bus.mem[VRAM_BASE as usize + 6], 178, "last line seen");
    assert_eq!(sys.bus.mem[VRAM_BASE as usize + 7], 3, "vblank hook calls");
}

#[test]
fn waiting_for_vblank_stops_the_cpu() {
    let mut sys = assert_cart("idle", "ok\n");

    sys.run_frame();

    let before = sys.cpu.retired;

    for _ in 0..10 {
        sys.run_frame();
    }

    let per_frame = (sys.cpu.retired - before) / 10;

    assert!(per_frame > 0, "the cart stopped answering vblank");
    assert!(
        per_frame < 100,
        "an idle cart retired {per_frame} instructions a frame; v68_vsync is spinning"
    );
}
