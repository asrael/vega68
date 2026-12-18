use crate::apu::Apu;
use crate::vdp;

pub const BIOS_SIZE: u32 = 0x0010_0000;
pub const CART_BASE: u32 = 0x0100_0000;
pub const CART_SIZE: u32 = 0x0100_0000;
pub const RAM_BASE: u32 = 0x0200_0000;
pub const RAM_SIZE: u32 = 0x0040_0000;
pub const BIOS_PARTITION: u32 = 0x0002_0000;
pub const STACK_TOP: u32 = RAM_BASE + BIOS_PARTITION;
pub const VRAM_BASE: u32 = 0x0300_0000;
pub const VRAM_SIZE: u32 = 0x0008_0000;
pub const PALETTE_BASE: u32 = 0x0308_0000;
pub const PALETTE_SIZE: u32 = 0x0000_0400;
pub const HI_TILES_BASE: u32 = 0x0310_0000;
pub const HI_TILES_SIZE: u32 = 0x0010_0000;
pub const MEM_END: u32 = HI_TILES_BASE + HI_TILES_SIZE;
pub const MMIO_BASE: u32 = 0xFF00_0000;
pub const MMIO_SIZE: u32 = 0x0000_1000;
pub const AUDIO_BASE: u32 = 0xFF00_0400;
pub const AUDIO_END: u32 = 0xFF00_0900;
pub const AUDIO_GLOBAL: u32 = 0xFF00_0800;

pub const VDP_STATUS: u32 = 0xFF00_0000;
pub const IRQ_ENABLE: u32 = 0xFF00_0004;
pub const IRQ_ACK: u32 = 0xFF00_0008;
pub const LINE_COMPARE: u32 = 0xFF00_000C;
pub const BRIGHTNESS: u32 = 0xFF00_0010;
pub const LINE_INTERVAL: u32 = 0xFF00_0014;
pub const SCREEN_MODE: u32 = 0xFF00_0018;
pub const MOUSE_BTN: u32 = 0xFF00_0110;
pub const MOUSE_X: u32 = 0xFF00_0108;
pub const MOUSE_Y: u32 = 0xFF00_010C;
pub const PAD_1: u32 = 0xFF00_0100;
pub const PAD_2: u32 = 0xFF00_0104;
pub const DEBUG_PUTC: u32 = 0xFF00_0200;
pub const RESET_REASON: u32 = 0xFF00_0300;

pub const MOUSE_L: u16 = 0x0001;
pub const MOUSE_R: u16 = 0x0002;

pub const PAD_UP: u16 = 0x0001;
pub const PAD_DOWN: u16 = 0x0002;
pub const PAD_LEFT: u16 = 0x0004;
pub const PAD_RIGHT: u16 = 0x0008;
pub const PAD_A: u16 = 0x0010;
pub const PAD_B: u16 = 0x0020;
pub const PAD_X: u16 = 0x0040;
pub const PAD_Y: u16 = 0x0080;
pub const PAD_START: u16 = 0x0100;
pub const PAD_SELECT: u16 = 0x0200;
pub const PAD_L: u16 = 0x0400;
pub const PAD_R: u16 = 0x0800;

const DEBUG_OUT_CAP: usize = 64 * 1024;

fn printable(b: u8) -> bool {
    b == b'\n' || (0x20..=0x7E).contains(&b)
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Access {
    None,
    Read,
    Write,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BusError;

pub struct Bus {
    pub apu: Apu,
    pub brightness: u8,
    pub debug_out: Vec<u8>,
    flat: bool,
    pub irq_enable: u16,
    pub irq_pending: u16,
    pub line: u32,
    pub line_compare: u16,
    pub line_interval: u16,
    pub mem: Vec<u8>,
    pub mode: u8,
    pub mode_next: u8,
    pub mouse: [u16; 2],
    pub mouse_btn: u16,
    pub pads: [u16; 2],
    pub reset_reason: u16,
}

impl Bus {
    pub fn new(bios: Vec<u8>) -> Self {
        assert!(bios.len() as u32 <= BIOS_SIZE, "BIOS image exceeds window");

        let mut mem = vec![0u8; MEM_END as usize];
        mem[..bios.len()].copy_from_slice(&bios);

        Self {
            apu: Apu::new(),
            brightness: 255,
            debug_out: Vec::new(),
            flat: false,
            irq_enable: 0,
            irq_pending: 0,
            line: 0,
            line_compare: 0,
            line_interval: 0,
            mem,
            mode: 0,
            mode_next: 0,
            mouse: [0; 2],
            mouse_btn: 0,
            pads: [0; 2],
            reset_reason: 0,
        }
    }

    pub fn flat(image: Vec<u8>) -> Self {
        Self {
            flat: true,
            ..Self::new(image)
        }
    }

    pub fn mode(&self) -> &'static vdp::Mode {
        &vdp::MODES[self.mode as usize]
    }

    pub fn read_u8(&self, a: u32) -> u8 {
        self.read(a, 1).unwrap_or(0) as u8
    }

    pub fn read_u16(&self, a: u32) -> u16 {
        self.read(a, 2).unwrap_or(0) as u16
    }

    pub fn read_u32(&self, a: u32) -> u32 {
        self.read(a, 4).unwrap_or(0)
    }

    pub fn write_u8(&mut self, a: u32, v: u8) {
        let _ = self.write(a, v as u32, 1);
    }

    pub fn write_u16(&mut self, a: u32, v: u16) {
        let _ = self.write(a, v as u32, 2);
    }

    pub fn write_u32(&mut self, a: u32, v: u32) {
        let _ = self.write(a, v, 4);
    }

    #[inline(always)]
    fn access(&self, a: u32) -> Access {
        let within = |base: u32, size: u32| a.wrapping_sub(base) < size;

        if self.flat || within(RAM_BASE, RAM_SIZE) {
            Access::Write
        } else if within(CART_BASE, CART_SIZE) || within(0, BIOS_SIZE) {
            Access::Read
        } else if within(VRAM_BASE, VRAM_SIZE)
            || within(PALETTE_BASE, PALETTE_SIZE)
            || within(HI_TILES_BASE, HI_TILES_SIZE)
            || within(MMIO_BASE, MMIO_SIZE)
        {
            Access::Write
        } else {
            Access::None
        }
    }

    #[inline(always)]
    fn check(&self, address: u32, bytes: usize, need: Access) -> Result<(), BusError> {
        let last = address.wrapping_add(bytes as u32 - 1);

        if self.access(address) >= need && self.access(last) >= need {
            Ok(())
        } else {
            Err(BusError)
        }
    }

    fn mmio_reg(&self, slot: u32) -> u16 {
        match slot {
            VDP_STATUS => (((self.line >= self.mode().h as u32) as u16) << 15) | self.line as u16,
            IRQ_ENABLE => self.irq_enable,
            IRQ_ACK => self.irq_pending,
            LINE_COMPARE => self.line_compare,
            BRIGHTNESS => self.brightness as u16,
            LINE_INTERVAL => self.line_interval,
            SCREEN_MODE => self.mode as u16,
            MOUSE_BTN => self.mouse_btn,
            MOUSE_X => self.mouse[0],
            MOUSE_Y => self.mouse[1],
            PAD_1 => self.pads[0],
            PAD_2 => self.pads[1],
            RESET_REASON => self.reset_reason,
            _ => 0,
        }
    }

    pub fn read(&self, address: u32, bytes: usize) -> Result<u32, BusError> {
        self.check(address, bytes, Access::Read)?;

        let mut v = 0u32;

        for i in 0..bytes {
            let a = address.wrapping_add(i as u32);
            let b = if (AUDIO_BASE..AUDIO_END).contains(&a) {
                self.apu.read(a - AUDIO_BASE)
            } else if a >= MMIO_BASE {
                *self
                    .mmio_reg(a & !3)
                    .to_be_bytes()
                    .get((a & 3) as usize)
                    .unwrap_or(&0)
            } else {
                *self.mem.get(a as usize).unwrap_or(&0)
            };
            v = (v << 8) | b as u32;
        }

        Ok(v)
    }

    pub fn write(&mut self, address: u32, value: u32, bytes: usize) -> Result<(), BusError> {
        self.check(address, bytes, Access::Write)?;

        for i in 0..bytes {
            let a = address.wrapping_add(i as u32);

            if (AUDIO_BASE..AUDIO_END).contains(&a) {
                self.apu
                    .write(a - AUDIO_BASE, (value >> (8 * (bytes - 1 - i))) as u8);
            }
        }

        if (AUDIO_BASE..AUDIO_END).contains(&address) {
            return Ok(());
        }

        if address >= MMIO_BASE {
            match address & !3 {
                IRQ_ENABLE => self.irq_enable = value as u16 & 0b11,
                IRQ_ACK => self.irq_pending &= !(value as u16),
                LINE_COMPARE => self.line_compare = value as u16,
                BRIGHTNESS => self.brightness = value as u8,
                LINE_INTERVAL => self.line_interval = value as u16,
                SCREEN_MODE => self.mode_next = value as u8 & 1,
                DEBUG_PUTC => {
                    let b = value as u8;

                    if self.debug_out.len() < DEBUG_OUT_CAP {
                        self.debug_out.push(b);
                    }

                    if printable(b) {
                        eprint!("{}", b as char);
                    }
                }
                RESET_REASON => self.reset_reason = value as u16,
                _ => {}
            }

            return Ok(());
        }

        for i in 0..bytes {
            let a = address.wrapping_add(i as u32) as usize;

            if let Some(b) = self.mem.get_mut(a) {
                *b = (value >> (8 * (bytes - 1 - i))) as u8;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bus() -> Bus {
        Bus::new(vec![0; 8])
    }

    #[test]
    fn status_reflects_line_and_vblank() {
        let mut b = bus();

        b.line = 42;
        assert_eq!(b.read_u16(VDP_STATUS), 42);

        b.line = 185;
        assert_eq!(b.read_u16(VDP_STATUS), 0x8000 | 185);
    }

    #[test]
    fn screen_mode_write_waits_for_the_next_frame() {
        let mut b = bus();

        b.write_u16(SCREEN_MODE, 3);

        assert_eq!(
            b.read_u16(SCREEN_MODE),
            0,
            "a write showed before the frame boundary"
        );
        assert_eq!(b.mode_next, 1, "only bit 0 is the mode");
    }

    #[test]
    fn pads_and_brightness_read_back() {
        let mut b = bus();

        b.pads = [0x0123, 0x0800];

        assert_eq!(b.read_u16(PAD_1), 0x0123);
        assert_eq!(b.read_u16(PAD_2), 0x0800);

        b.write_u16(BRIGHTNESS, 0x77);

        assert_eq!(b.read_u16(BRIGHTNESS), 0x77);
    }

    #[test]
    fn irq_enable_and_line_regs_read_back() {
        let mut b = bus();

        b.write_u16(IRQ_ENABLE, 0b11);
        assert_eq!(b.read_u16(IRQ_ENABLE), 0b11, "IRQ_ENABLE did not read back");

        b.write_u16(IRQ_ENABLE, 0xFF);
        assert_eq!(
            b.read_u16(IRQ_ENABLE),
            0b11,
            "IRQ_ENABLE did not mask writes to its two live bits"
        );

        b.write_u16(LINE_COMPARE, 0x1234);
        assert_eq!(
            b.read_u16(LINE_COMPARE),
            0x1234,
            "LINE_COMPARE did not read back"
        );

        b.write_u16(LINE_INTERVAL, 0x0005);
        assert_eq!(
            b.read_u16(LINE_INTERVAL),
            0x0005,
            "LINE_INTERVAL did not read back"
        );
    }

    #[test]
    fn only_printable_bytes_reach_the_host_terminal() {
        for b in [b'\n', 0x20, b'A', 0x7E] {
            assert!(printable(b), "{b:#04x} should reach the terminal");
        }

        for b in [0x00, 0x04, 0x07, 0x08, 0x1B, b'\r', 0x7F, 0x9B, 0xFF] {
            assert!(!printable(b), "{b:#04x} must not reach the terminal");
        }
    }

    #[test]
    fn debug_putc_is_captured() {
        let mut b = bus();

        for c in b"hi!" {
            b.write_u16(DEBUG_PUTC, *c as u16);
        }

        assert_eq!(b.debug_out, b"hi!");
    }

    #[test]
    fn debug_out_stops_at_cap() {
        let mut b = bus();

        for _ in 0..DEBUG_OUT_CAP + 10 {
            b.write_u16(DEBUG_PUTC, b'x' as u16);
        }

        assert_eq!(b.debug_out.len(), DEBUG_OUT_CAP);
    }

    #[test]
    fn pointer_position_and_buttons_read_back() {
        let mut b = bus();

        b.mouse = [319, 7];
        b.mouse_btn = MOUSE_L | MOUSE_R;

        assert_eq!(b.read_u16(MOUSE_X), 319);
        assert_eq!(b.read_u16(MOUSE_Y), 7);
        assert_eq!(b.read_u16(MOUSE_BTN), 0b11);
    }

    #[test]
    fn irq_ack_clears_pending() {
        let mut b = bus();

        b.irq_pending = 0b11;
        b.write_u16(IRQ_ACK, 0b01);

        assert_eq!(b.irq_pending, 0b10);
        assert_eq!(b.read_u16(IRQ_ACK), 0b10);
    }

    #[test]
    fn audio_range_is_byte_granular_through_the_bus() {
        let mut b = bus();

        b.write_u8(AUDIO_BASE + 0x1D, 0xAB);
        b.write_u16(AUDIO_BASE, 0x7101);

        assert_eq!(b.read_u8(AUDIO_BASE + 0x1D), 0xAB);
        assert_eq!(b.read_u8(AUDIO_BASE), 0x71);
        assert_eq!(b.read_u8(AUDIO_BASE + 1), 0x01);
        assert_eq!(b.read_u16(AUDIO_BASE), 0x7101);
    }

    #[test]
    fn rom_windows_read_but_refuse_writes() {
        let mut b = Bus::new(vec![0x12, 0x34, 0x56, 0x78]);

        b.mem[CART_BASE as usize] = 0x9A;

        assert_eq!(b.read(0, 4), Ok(0x1234_5678));
        assert_eq!(b.read(CART_BASE, 1), Ok(0x9A));
        assert_eq!(
            b.read(BIOS_SIZE - 4, 4),
            Ok(0),
            "the window past the image is still rom"
        );

        for a in [0, 0x70, 0x78, BIOS_SIZE - 1, CART_BASE, RAM_BASE - 1] {
            assert_eq!(b.write(a, 0xFF, 1), Err(BusError), "{a:#010x}");
        }

        assert_eq!(
            b.mem[..4],
            [0x12, 0x34, 0x56, 0x78],
            "a refused write landed"
        );
        assert_eq!(b.mem[CART_BASE as usize], 0x9A, "a refused write landed");
    }

    #[test]
    fn unmapped_addresses_fault_on_read_and_write() {
        let mut b = bus();

        for a in [
            BIOS_SIZE,
            CART_BASE - 1,
            RAM_BASE + RAM_SIZE,
            VRAM_BASE - 1,
            PALETTE_BASE + PALETTE_SIZE,
            HI_TILES_BASE - 1,
            MEM_END,
            MMIO_BASE - 1,
            MMIO_BASE + MMIO_SIZE,
            u32::MAX,
        ] {
            assert_eq!(b.read(a, 1), Err(BusError), "read {a:#010x}");
            assert_eq!(b.write(a, 0, 1), Err(BusError), "write {a:#010x}");
        }
    }

    #[test]
    fn every_mapped_region_reads_and_writes_at_both_ends() {
        let mut b = bus();

        for (base, size) in [
            (RAM_BASE, RAM_SIZE),
            (VRAM_BASE, VRAM_SIZE),
            (PALETTE_BASE, PALETTE_SIZE),
            (HI_TILES_BASE, HI_TILES_SIZE),
        ] {
            for a in [base, base + size - 4] {
                assert_eq!(b.write(a, 0xDEAD_BEEF, 4), Ok(()), "write {a:#010x}");
                assert_eq!(b.read(a, 4), Ok(0xDEAD_BEEF), "read {a:#010x}");
            }
        }

        assert_eq!(b.read(MMIO_BASE + MMIO_SIZE - 4, 4), Ok(0));
        assert_eq!(b.write(MMIO_BASE + MMIO_SIZE - 4, 0, 4), Ok(()));
    }

    #[test]
    fn an_access_straddling_a_region_edge_faults_whole() {
        let mut b = bus();
        let end = RAM_BASE + RAM_SIZE;

        assert_eq!(b.read(end - 2, 4), Err(BusError));
        assert_eq!(b.write(end - 2, 0xAABB_CCDD, 4), Err(BusError));
        assert_eq!(
            b.mem[end as usize - 2..end as usize],
            [0, 0],
            "the mapped half of a faulting write landed"
        );

        assert_eq!(
            b.write(RAM_BASE - 2, 0xAABB_CCDD, 4),
            Err(BusError),
            "a write that starts in cart rom reached ram"
        );
        assert_eq!(b.read(RAM_BASE - 2, 4), Ok(0), "rom into ram reads through");
        assert_eq!(
            b.read(u32::MAX - 1, 4),
            Err(BusError),
            "wrapped past the top"
        );
    }

    #[test]
    fn host_side_peeks_and_pokes_never_fault() {
        let mut b = bus();

        b.write_u32(MEM_END, 0xDEAD_BEEF);
        b.write_u8(0, 0xFF);

        assert_eq!(b.read_u32(MEM_END), 0);
        assert_eq!(b.read_u8(0), 0, "a host poke wrote through to rom");
    }

    #[test]
    fn a_flat_bus_is_writable_everywhere_and_never_faults() {
        let mut b = Bus::flat(vec![0; 8]);

        assert_eq!(b.write(0x3F0, 0x1234_5678, 4), Ok(()));
        assert_eq!(b.read(0x3F0, 4), Ok(0x1234_5678));
        assert_eq!(b.write(0x0010_0004, 1, 4), Ok(()));
        assert_eq!(b.read(0x0010_0004, 4), Ok(1));
        assert_eq!(b.write(MEM_END, 1, 4), Ok(()));
        assert_eq!(b.read(MEM_END, 4), Ok(0));
    }

    #[test]
    fn a_write_straddling_into_the_audio_range_still_reaches_the_apu() {
        let mut b = bus();

        b.write_u16(AUDIO_BASE - 1, 0xAB71);

        assert_eq!(
            b.read_u8(AUDIO_BASE),
            0x71,
            "the straddled byte never reached the APU"
        );
    }
}
