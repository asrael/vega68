use crate::bus::{Bus, CART_BASE};
use crate::cart::{self, CartError};
use crate::cpu::Cpu;
use crate::vdp;

pub const LINE_CYCLES: i32 = 9_033;

const RESET_RELOAD: u16 = 2;

pub struct System {
    pub bus: Bus,
    pub cpu: Cpu,
    cycles: i32,
    frame: Vec<u32>,
}

impl System {
    pub fn new(bios: &[u8], cart: &[u8]) -> Result<System, CartError> {
        cart::parse(cart)?;

        let mut bus = Bus::new(bios.to_vec());
        let mut cpu = Cpu::new();

        bus.mem[CART_BASE as usize..CART_BASE as usize + cart.len()].copy_from_slice(cart);
        cpu.reset(&mut bus);

        Ok(System {
            bus,
            cpu,
            cycles: 0,
            frame: vec![0; vdp::HI.w * vdp::HI.h],
        })
    }

    pub fn mode(&self) -> &'static vdp::Mode {
        self.bus.mode()
    }

    pub fn reload(&mut self, cart: &[u8]) -> Result<(), CartError> {
        cart::parse(cart)?;

        self.bus.mem[CART_BASE as usize..CART_BASE as usize + cart.len()].copy_from_slice(cart);

        self.bus.apu.reset();
        self.bus.irq_enable = 0;
        self.bus.irq_pending = 0;
        self.bus.line_compare = 0;
        self.bus.line_interval = 0;
        self.bus.brightness = 255;
        self.bus.mode = 0;
        self.bus.mode_next = 0;
        self.bus.reset_reason = RESET_RELOAD;

        self.cpu.reset(&mut self.bus);

        Ok(())
    }

    pub fn render(&self, out: &mut [u32]) {
        let n = self.mode().w * self.mode().h;

        out[..n].copy_from_slice(&self.frame[..n]);
    }

    pub fn run_frame(&mut self) {
        self.bus.mode = self.bus.mode_next;

        let mode = self.bus.mode();
        let h = mode.h as u32;

        for line in 0..mode.lines {
            self.bus.line = line;

            if line == h && self.bus.irq_enable & 1 != 0 {
                self.bus.irq_pending |= 1;
            }

            if line_irq_fires(self.bus.line_compare, self.bus.line_interval, line, h)
                && self.bus.irq_enable & 2 != 0
            {
                self.bus.irq_pending |= 2;
            }

            let level = match self.bus.irq_pending {
                p if p & 1 != 0 => 6,
                p if p & 2 != 0 => 4,
                _ => 0,
            };
            self.cpu.set_irq(level);

            self.cycles += line_cycles(self.bus.mode, line);

            if self.cycles > 0 {
                let used = self.cpu.run(&mut self.bus, self.cycles as u32);
                self.cycles -= used as i32;
            }

            self.run_line(line);
        }

        debug_assert_eq!(self.bus.apu.frame.len(), 1600);
    }

    fn run_line(&mut self, line: u32) {
        let mode = self.bus.mode();
        let Bus { apu, mem, .. } = &mut self.bus;
        apu.run_line(mem, line, mode.samples);

        if line < mode.h as u32 {
            vdp::render_line(
                &self.bus.mem,
                mode,
                self.bus.brightness,
                line as usize,
                &mut self.frame,
            );
        }
    }
}

pub fn line_cycles(mode: u8, line: u32) -> i32 {
    (LINE_CYCLES + (mode as u32 & !line & 1) as i32) >> mode
}

fn line_irq_fires(compare: u16, interval: u16, line: u32, visible: u32) -> bool {
    let compare = compare as u32;

    match interval {
        0 => line == compare,
        n => {
            let n = n as u32;
            line >= compare && line < visible && (line - compare).is_multiple_of(n)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::{DEBUG_PUTC, IRQ_ACK, IRQ_ENABLE, RAM_BASE, RAM_SIZE, STACK_TOP};
    use crate::cart::{HEADER_LEN, test_bios, test_cart};

    const BOOT: usize = 0x100;
    const CART_RAM: u32 = STACK_TOP;
    const ENTRY: u32 = CART_BASE + HEADER_LEN as u32;
    const HANDLER: usize = 0x110;
    const VOID: u32 = 0x0080_0000;

    fn abs(opcode: &[u8], address: u32) -> Vec<u8> {
        [opcode, &address.to_be_bytes()].concat()
    }

    fn bios_with_handler(vector: usize, handler: &[u8]) -> Vec<u8> {
        let mut bios = vec![0u8; 0x200];

        bios[0..4].copy_from_slice(&STACK_TOP.to_be_bytes());
        bios[4..8].copy_from_slice(&(BOOT as u32).to_be_bytes());
        bios[vector * 4..vector * 4 + 4].copy_from_slice(&(HANDLER as u32).to_be_bytes());
        bios[BOOT..BOOT + 2].copy_from_slice(&[0x4e, 0xf9]); // jmp cart entry
        bios[BOOT + 2..BOOT + 6].copy_from_slice(&ENTRY.to_be_bytes());
        bios[HANDLER..HANDLER + handler.len()].copy_from_slice(handler);

        bios
    }

    fn shout() -> Vec<u8> {
        [
            abs(&[0x33, 0xfc, 0x00, 0x21], DEBUG_PUTC), // move.w #'!', DEBUG_PUTC
            vec![0x60, 0xfe],                           // bra.s .
        ]
        .concat()
    }

    #[test]
    fn boots_bios_vectors() {
        let mut m = System::new(&test_bios(), &test_cart(&[0x60, 0xfe])).unwrap();

        m.run_frame();

        assert_eq!(m.bus.brightness, 0x7F);
    }

    #[test]
    fn surfaced_traps_vector_through_the_table() {
        for (opcode, vector) in [
            ([0x4a, 0xfc], 4usize), // illegal
            ([0x4e, 0x40], 32),     // trap #0
            ([0xa0, 0x00], 10),     // A-line
            ([0xf2, 0x00], 11),     // F-line: fmove on a core with no FPU
        ] {
            let bios = bios_with_handler(vector, &shout());
            let cart = test_cart(&[opcode[0], opcode[1], 0x60, 0xfe]);
            let mut m = System::new(&bios, &cart).unwrap();

            m.run_frame();

            assert_eq!(
                m.bus.debug_out, b"!",
                "vector {vector} was never taken; the opcode ran as a no-op"
            );
        }
    }

    #[test]
    fn a_bad_access_takes_the_bus_error_vector_at_the_faulting_instruction() {
        let handler = [abs(&[0x23, 0xef, 0x00, 0x02], CART_RAM), shout()].concat();

        for (what, opcode, target, pc) in [
            ("write to nothing", [0x33, 0xc0], VOID, ENTRY),
            ("read of nothing", [0x30, 0x39], VOID, ENTRY),
            ("write to a bios vector", [0x23, 0xc0], 0x78, ENTRY),
            ("write to cart rom", [0x33, 0xc0], CART_BASE, ENTRY),
            (
                "write past the end of ram",
                [0x33, 0xc0],
                RAM_BASE + RAM_SIZE,
                ENTRY,
            ),
            ("jump into nothing", [0x4e, 0xf9], VOID, VOID),
        ] {
            let code = [abs(&opcode, target), vec![0x60, 0xfe]].concat();
            let mut m = System::new(&bios_with_handler(2, &handler), &test_cart(&code)).unwrap();
            let before = m.bus.mem[..0x200].to_vec();

            m.run_frame();

            assert_eq!(m.bus.debug_out, b"!", "{what} did not raise a bus error");
            assert_eq!(
                m.bus.read_u32(CART_RAM),
                pc,
                "{what}: the frame does not point at the faulting instruction"
            );
            assert_eq!(
                m.bus.mem[..0x200],
                before[..],
                "{what} changed the bios rom"
            );
            assert!(!m.cpu.halted, "{what} halted the cpu");
        }
    }

    #[test]
    fn a_bus_error_with_nowhere_to_stack_its_frame_halts_the_cpu() {
        let code = [
            abs(&[0x2e, 0x7c], VOID),
            abs(&[0x33, 0xc0], VOID),
            vec![0x60, 0xfe],
        ]
        .concat();
        let handler = [abs(&[0x33, 0xfc, 0x00, 0x21], DEBUG_PUTC), vec![0x60, 0xf6]].concat();
        let mut m = System::new(&bios_with_handler(2, &handler), &test_cart(&code)).unwrap();

        m.run_frame();

        assert!(m.cpu.halted, "a double bus fault left the cpu running");
        assert!(
            m.bus.debug_out.len() <= 1,
            "the handler ran on past the one instruction musashi had already vectored to"
        );

        let retired = m.cpu.retired;

        m.run_frame();
        assert_eq!(m.cpu.retired, retired, "a halted cpu kept executing");

        m.reload(&test_cart(&[0x60, 0xfe])).unwrap();
        m.run_frame();

        assert!(!m.cpu.halted, "reset did not clear the halt");
        assert!(m.cpu.retired > retired, "the cpu did not run after reset");
    }

    #[test]
    fn stop_sleeps_until_the_next_interrupt_and_retires_nothing_meanwhile() {
        let code = [
            abs(&[0x33, 0xfc, 0x00, 0x01], IRQ_ENABLE),
            vec![0x4e, 0x72, 0x20, 0x00],
            abs(&[0x33, 0xfc, 0x00, 0x21], DEBUG_PUTC),
            vec![0x60, 0xf2],
        ]
        .concat();
        let handler = [abs(&[0x33, 0xfc, 0x00, 0x01], IRQ_ACK), vec![0x4e, 0x73]].concat();
        let mut m = System::new(&bios_with_handler(30, &handler), &test_cart(&code)).unwrap();

        for _ in 0..3 {
            m.run_frame();
        }

        assert_eq!(m.bus.debug_out, b"!!!", "one wake per vblank");
        assert_eq!(
            m.cpu.full_retired, 0,
            "a line cut short by stop counted as one that ran to its end"
        );
        assert!(
            m.cpu.retired < 32,
            "a stopped cpu retired {} instructions in three frames",
            m.cpu.retired
        );
    }

    #[test]
    fn only_lines_the_cpu_ran_start_to_finish_count_as_full() {
        let budget = (vdp::LO.lines as i32 * LINE_CYCLES) as u64;
        let mut busy = System::new(&test_bios(), &test_cart(&[0x52, 0x80, 0x60, 0xfc])).unwrap();

        busy.run_frame();

        assert_eq!(busy.cpu.full_retired, busy.cpu.retired);
        assert!(
            (budget..budget + 64).contains(&busy.cpu.full_cycles),
            "{} cycles counted for a frame of {budget}",
            busy.cpu.full_cycles
        );

        for (what, code) in [
            ("bra.s .", vec![0x60, 0xfe]),
            ("jmp to itself", abs(&[0x4e, 0xf9], ENTRY)),
        ] {
            let mut idle = System::new(&test_bios(), &test_cart(&code)).unwrap();

            idle.run_frame();

            assert_eq!(
                idle.cpu.full_retired, 0,
                "musashi skips {what} to the end of the line, but it counted as running"
            );
        }
    }

    #[test]
    fn line_irq_fires_matches_the_worked_table() {
        let cases: [(u16, u16, u32, u32, u32); 11] = [
            (185, 0, 1, 180, 200),
            (40, 0, 1, 180, 200),
            (40, 2, 70, 180, 200),
            (41, 2, 70, 180, 200),
            (0, 1, 180, 180, 200),
            (170, 5, 2, 180, 200),
            (185, 2, 0, 180, 200),
            (370, 0, 1, 360, 400),
            (0, 1, 360, 360, 400),
            (350, 5, 2, 360, 400),
            (358, 1, 2, 360, 400),
        ];

        for (compare, interval, want, visible, lines) in cases {
            let count = (0..lines)
                .filter(|&line| line_irq_fires(compare, interval, line, visible))
                .count();

            assert_eq!(
                count as u32, want,
                "compare={compare} interval={interval} visible={visible}"
            );
        }
    }

    #[test]
    fn vblank_sets_pending_only_when_enabled() {
        for (irq_enable, want_pending) in [(1u16, true), (0u16, false)] {
            let mut m = System::new(&test_bios(), &test_cart(&[0x60, 0xfe])).unwrap();
            m.bus.irq_enable = irq_enable;

            m.run_frame();

            assert_eq!(
                m.bus.irq_pending & 1 != 0,
                want_pending,
                "vblank pending bit wrong for irq_enable={irq_enable:#x}"
            );
        }
    }

    #[test]
    fn cart_payload_lands_at_window() {
        let code = b"\x60\xfe\0\0";
        let m = System::new(&test_bios(), &test_cart(code)).unwrap();

        assert_eq!(
            &m.bus.mem[CART_BASE as usize + HEADER_LEN..][..code.len()],
            code
        );
    }

    #[test]
    fn reload_replaces_cart_bytes_and_sets_the_reload_reason() {
        let mut m = System::new(&test_bios(), &test_cart(&[0x60, 0xfe])).unwrap();
        let new_cart = test_cart(&[0x4e, 0x71, 0x60, 0xfe]);

        m.reload(&new_cart).unwrap();

        assert_eq!(
            m.bus.reset_reason, 2,
            "reset_reason is not V68_RESET_RELOAD"
        );
        assert_eq!(
            &m.bus.mem[CART_BASE as usize..CART_BASE as usize + new_cart.len()],
            &new_cart[..],
            "cart window was not replaced with the new image"
        );
    }

    #[test]
    fn reload_preserves_ram_across_the_reset() {
        let mut m = System::new(&test_bios(), &test_cart(&[0x60, 0xfe])).unwrap();
        let noinit_addr = crate::bus::RAM_BASE as usize + crate::bus::BIOS_PARTITION as usize;

        m.bus.mem[noinit_addr] = 0xAB;

        m.reload(&test_cart(&[0x60, 0xfe])).unwrap();

        assert_eq!(
            m.bus.mem[noinit_addr], 0xAB,
            "reload touched RAM outside the cart window"
        );
    }

    #[test]
    fn reload_resets_device_registers_to_bus_new_values() {
        let mut m = System::new(&test_bios(), &test_cart(&[0x60, 0xfe])).unwrap();

        m.bus.irq_enable = 0b11;
        m.bus.irq_pending = 0b11;
        m.bus.line_compare = 123;
        m.bus.line_interval = 5;
        m.bus.brightness = 10;
        m.bus.mode = 1;
        m.bus.mode_next = 1;
        m.bus.write_u8(crate::bus::AUDIO_BASE, 0xFF);

        m.reload(&test_cart(&[0x60, 0xfe])).unwrap();

        assert_eq!(m.bus.irq_enable, 0, "irq_enable not reset");
        assert_eq!(m.bus.irq_pending, 0, "irq_pending not reset");
        assert_eq!(m.bus.line_compare, 0, "line_compare not reset");
        assert_eq!(m.bus.line_interval, 0, "line_interval not reset");
        assert_eq!(m.bus.brightness, 255, "brightness not reset");
        assert_eq!(m.bus.mode, 0, "mode not reset");
        assert_eq!(m.bus.mode_next, 0, "mode_next not reset");
        assert_eq!(
            m.bus.read_u8(crate::bus::AUDIO_BASE),
            0,
            "apu register not reset"
        );
    }

    #[test]
    fn run_frame_produces_a_full_audio_frame() {
        let mut m = System::new(&test_bios(), &test_cart(&[0x60, 0xfe])).unwrap();

        m.run_frame();
        assert_eq!(m.bus.apu.frame.len(), 1600);
    }

    #[test]
    fn hi_res_frames_run_400_lines_with_vblank_at_line_360() {
        #[rustfmt::skip]
        let code = [
            0x30, 0x39, 0xFF, 0x00, 0x00, 0x00, // loop: move.w VDP_STATUS, d0
            0x6A, 0xF8,                         //       bpl.s  loop
            0x33, 0xC0, 0x02, 0x02, 0x00, 0x00, //       move.w d0, CART_RAM
            0x60, 0xFE,                         //       bra.s  .
        ];
        let mut m = System::new(&test_bios(), &test_cart(&code)).unwrap();
        m.bus.write_u16(crate::bus::SCREEN_MODE, 1);

        m.run_frame();

        let ram = crate::bus::RAM_BASE as usize + crate::bus::BIOS_PARTITION as usize;
        assert_eq!(
            &m.bus.mem[ram..ram + 2],
            &(0x8000u16 | 360).to_be_bytes(),
            "first vblank status was not line 360"
        );
        assert_eq!(m.bus.line, 399);
        assert_eq!(m.bus.apu.frame.len(), 1600);
        assert_eq!(m.bus.read_u16(crate::bus::SCREEN_MODE), 1);
    }

    #[test]
    fn hi_res_raises_the_vblank_irq_at_line_360() {
        #[rustfmt::skip]
        let code = [
            0x30, 0x39, 0xFF, 0x00, 0x00, 0x08, // loop: move.w IRQ_ACK, d0
            0x02, 0x40, 0x00, 0x01,             //       andi.w #1, d0
            0x67, 0xF4,                         //       beq.s  loop
            0x30, 0x39, 0xFF, 0x00, 0x00, 0x00, //       move.w VDP_STATUS, d0
            0x33, 0xC0, 0x02, 0x02, 0x00, 0x00, //       move.w d0, CART_RAM
            0x60, 0xFE,                         //       bra.s  .
        ];
        let mut m = System::new(&test_bios(), &test_cart(&code)).unwrap();
        m.bus.write_u16(crate::bus::SCREEN_MODE, 1);
        m.bus.write_u16(crate::bus::IRQ_ENABLE, 1);

        m.run_frame();

        let ram = crate::bus::RAM_BASE as usize + crate::bus::BIOS_PARTITION as usize;
        assert_eq!(
            &m.bus.mem[ram..ram + 2],
            &(0x8000u16 | 360).to_be_bytes(),
            "vblank irq was not pending from line 360"
        );
    }

    #[test]
    fn a_mode_switch_lands_whole_frames_in_each_mode() {
        let mut m = System::new(&test_bios(), &test_cart(&[0x60, 0xfe])).unwrap();

        m.bus.write_u16(crate::bus::SCREEN_MODE, 1);
        m.run_frame();
        assert_eq!(m.mode().w, 640, "the frame after the write was not hi-res");
        assert_eq!(m.bus.line, 399);

        m.bus.write_u16(crate::bus::SCREEN_MODE, 0);
        assert_eq!(
            m.bus.read_u16(crate::bus::SCREEN_MODE),
            1,
            "write showed mid-frame"
        );
        m.run_frame();
        assert_eq!(m.mode().w, 320, "the frame after the write was not lo-res");
        assert_eq!(m.bus.line, 199);
    }

    #[test]
    fn a_mid_frame_mode_write_waits_for_the_next_frame() {
        #[rustfmt::skip]
        let code = [
            0x30, 0x39, 0xFF, 0x00, 0x00, 0x00, // wait: move.w VDP_STATUS, d0
            0x0C, 0x40, 0x00, 0x5A,             //       cmpi.w #90, d0
            0x65, 0xF4,                         //       bcs.s  wait
            0x33, 0xFC, 0x00, 0x01,             //       move.w #1, SCREEN_MODE
            0xFF, 0x00, 0x00, 0x18,
            0x30, 0x39, 0xFF, 0x00, 0x00, 0x00, // loop: move.w VDP_STATUS, d0
            0x6A, 0xF8,                         //       bpl.s  loop
            0x33, 0xC0, 0x02, 0x02, 0x00, 0x00, //       move.w d0, CART_RAM
            0x60, 0xFE,                         //       bra.s  .
        ];
        let mut m = System::new(&test_bios(), &test_cart(&code)).unwrap();

        m.run_frame();

        let ram = crate::bus::RAM_BASE as usize + crate::bus::BIOS_PARTITION as usize;
        assert_eq!(
            &m.bus.mem[ram..ram + 2],
            &(0x8000u16 | 180).to_be_bytes(),
            "the write moved this frame's vblank"
        );
        assert_eq!(m.bus.line, 199);
        assert_eq!(m.bus.apu.frame.len(), 1600);
        assert_eq!(m.mode().w, 320, "the write switched the frame in progress");

        m.run_frame();
        assert_eq!(m.mode().w, 640, "the frame after the write was not hi-res");
        assert_eq!(m.bus.line, 399);
    }

    #[test]
    fn line_cycles_give_both_modes_the_same_frame_budget() {
        for mode in [0u8, 1] {
            let lines = vdp::MODES[mode as usize].lines;
            assert_eq!(
                (0..lines).map(|l| line_cycles(mode, l)).sum::<i32>(),
                1_806_600,
                "mode {mode}"
            );
        }
        assert_eq!(
            (line_cycles(0, 7), line_cycles(1, 0), line_cycles(1, 1)),
            (9_033, 4_517, 4_516)
        );
    }

    #[test]
    fn a_cart_write_to_the_apu_is_heard_the_same_frame() {
        #[rustfmt::skip]
        let code = [
            0x33, 0xFC, 0x00, 0xFE, 0xFF, 0x00, 0x06, 0x00, // move.w #0xFE, V68_AUDIO_CH(8)
            0x42, 0x39, 0xFF, 0x00, 0x06, 0x02,             // clr.b  V68_AUDIO_CH(8)+2
            0x60, 0xFE,                                     // bra.s  .
        ];

        let mut m = System::new(&test_bios(), &test_cart(&code)).unwrap();
        m.run_frame();

        assert!(
            m.bus.apu.frame.iter().any(|&s| s != 0),
            "square never reached the mix"
        );
    }

    #[test]
    fn a_mid_frame_brightness_write_lands_on_its_own_line() {
        #[rustfmt::skip]
        let code = [
            0x30, 0x39, 0xFF, 0x00, 0x00, 0x00, // loop: move.w VDP_STATUS, d0
            0x02, 0x40, 0x00, 0xFF,             //       andi.w #LINE_MASK, d0
            0x33, 0xC0, 0xFF, 0x00, 0x00, 0x10, //       move.w d0, BRIGHTNESS
            0x60, 0xEE,                         //       bra.s  loop
        ];
        let mut m = System::new(&test_bios(), &test_cart(&code)).unwrap();
        let pal = crate::bus::PALETTE_BASE as usize;

        m.bus.mem[pal..pal + 4].copy_from_slice(&0x00FF_FFFFu32.to_be_bytes());

        m.run_frame();
        m.run_frame();

        let mut out = vec![0u32; vdp::LO.w * vdp::LO.h];
        m.render(&mut out);

        for (y, want) in [(0usize, 0u32), (100, 0x0064_6464), (179, 0x00B3_B3B3)] {
            assert_eq!(
                out[y * vdp::LO.w],
                want,
                "line {y} was not composed with that line's brightness"
            );
        }
    }

    #[test]
    fn reload_rejects_a_malformed_image_and_leaves_the_machine_untouched() {
        let mut m = System::new(&test_bios(), &test_cart(&[0x60, 0xfe])).unwrap();
        let noinit_addr = crate::bus::RAM_BASE as usize + crate::bus::BIOS_PARTITION as usize;

        m.bus.reset_reason = 1;
        m.bus.mem[noinit_addr] = 0xCD;
        let cart_before =
            m.bus.mem[CART_BASE as usize..CART_BASE as usize + HEADER_LEN + 2].to_vec();

        let mut bad = test_cart(&[0x60, 0xfe]);
        bad[0] = b'X';

        let err = m.reload(&bad).unwrap_err();

        assert_eq!(err, CartError::BadMagic);
        assert_eq!(
            m.bus.reset_reason, 1,
            "reset_reason changed on a rejected image"
        );
        assert_eq!(
            m.bus.mem[noinit_addr], 0xCD,
            "RAM changed on a rejected image"
        );
        assert_eq!(
            m.bus.mem[CART_BASE as usize..CART_BASE as usize + HEADER_LEN + 2],
            cart_before[..],
            "cart window changed on a rejected image"
        );
    }
}
