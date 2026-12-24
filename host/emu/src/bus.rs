use std::collections::VecDeque;
use std::ops::Range;
use std::path::{Path, PathBuf};

use crate::apu::Apu;
use crate::vdp;

pub const CART_BASE: u32 = 0x0000_0000;
pub const CART_SIZE: u32 = 0x0100_0000;
pub const RAM_BASE: u32 = 0x0200_0000;
pub const RAM_SIZE: u32 = 0x0040_0000;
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
pub const KEY: u32 = 0xFF00_0114;
pub const KEY_MODS: u32 = 0xFF00_0118;
pub const DEBUG_PUTC: u32 = 0xFF00_0200;
pub const EXIT: u32 = 0xFF00_0304;
pub const FILE_NAME: u32 = 0xFF00_0320;
pub const FILE_BUF: u32 = 0xFF00_0324;
pub const FILE_LEN: u32 = 0xFF00_0328;
pub const FILE_CMD: u32 = 0xFF00_032C;
pub const FILE_RESULT: u32 = 0xFF00_0330;

pub const FILE_LOAD: u32 = 1;
pub const FILE_SAVE: u32 = 2;
pub const FILE_LIST: u32 = 3;
pub const FILE_DELETE: u32 = 4;

pub const FILE_NO_DISK: i32 = -1;
pub const FILE_BAD_NAME: i32 = -2;
pub const FILE_NOT_FOUND: i32 = -3;
pub const FILE_BAD_BUFFER: i32 = -4;
pub const FILE_FAILED: i32 = -5;

pub const FILE_NAME_MAX: usize = 63;

pub const MOUSE_L: u16 = 0x0001;
pub const MOUSE_R: u16 = 0x0002;

pub const KEY_LEFT: u16 = 0x0080;
pub const KEY_RIGHT: u16 = 0x0081;
pub const KEY_UP: u16 = 0x0082;
pub const KEY_DOWN: u16 = 0x0083;
pub const KEY_SHIFT: u16 = 0x0100;
pub const KEY_CTRL: u16 = 0x0200;
pub const KEY_ALT: u16 = 0x0400;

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
const KEYS_MAX: usize = 32;
const SPAN_STEP: usize = 0x400;

fn file_error(e: std::io::Error) -> i32 {
    match e.kind() {
        std::io::ErrorKind::NotFound => FILE_NOT_FOUND,
        _ => FILE_FAILED,
    }
}

fn file_name_ok(name: &[u8]) -> bool {
    (1..=FILE_NAME_MAX).contains(&name.len())
        && name[0] != b'.'
        && name
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(b))
}

fn printable(b: u8) -> bool {
    b == b'\n' || (0x20..=0x7E).contains(&b)
}

fn write_atomic(dir: &Path, name: &str, data: &[u8]) -> std::io::Result<()> {
    let tmp = dir.join(format!(".{name}.tmp"));

    std::fs::create_dir_all(dir)?;
    std::fs::write(&tmp, data)?;
    std::fs::rename(tmp, dir.join(name))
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
    pub disk: Option<PathBuf>,
    pub exit: Option<u8>,
    file_buf: u32,
    file_len: u32,
    file_name: u32,
    file_result: i32,
    flat: bool,
    pub irq_enable: u16,
    pub irq_pending: u16,
    pub key_mods: u16,
    pub keys: VecDeque<u16>,
    pub line: u32,
    pub line_compare: u16,
    pub line_interval: u16,
    pub mem: Vec<u8>,
    pub mode: u8,
    pub mode_next: u8,
    pub mouse: [u16; 2],
    pub mouse_btn: u16,
    pub pads: [u16; 2],
}

impl Default for Bus {
    fn default() -> Self {
        Self {
            apu: Apu::new(),
            brightness: 255,
            debug_out: Vec::new(),
            disk: None,
            exit: None,
            file_buf: 0,
            file_len: 0,
            file_name: 0,
            file_result: 0,
            flat: false,
            irq_enable: 0,
            irq_pending: 0,
            key_mods: 0,
            keys: VecDeque::new(),
            line: 0,
            line_compare: 0,
            line_interval: 0,
            mem: vec![0u8; MEM_END as usize],
            mode: 0,
            mode_next: 0,
            mouse: [0; 2],
            mouse_btn: 0,
            pads: [0; 2],
        }
    }
}

impl Bus {
    pub fn flat(image: &[u8]) -> Self {
        let mut bus = Self {
            flat: true,
            ..Self::default()
        };

        bus.mem[..image.len()].copy_from_slice(image);

        bus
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
        } else if within(CART_BASE, CART_SIZE) {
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

    fn file_command(&mut self, cmd: u32) -> Result<i32, i32> {
        let dir = self.disk.clone().ok_or(FILE_NO_DISK)?;
        let (buf, len) = (self.file_buf, self.file_len as usize);

        match cmd {
            FILE_DELETE => {
                std::fs::remove_file(dir.join(self.file_name()?)).map_err(file_error)?;

                Ok(0)
            }
            FILE_LOAD => {
                let data = std::fs::read(dir.join(self.file_name()?)).map_err(file_error)?;

                self.fill(buf, len, &data)
            }
            FILE_SAVE => {
                let name = self.file_name()?;
                let span = self.span(buf, len, Access::Read)?;

                write_atomic(&dir, &name, &self.mem[span]).map_err(|_| FILE_FAILED)?;

                Ok(len as i32)
            }
            FILE_LIST => {
                let mut names: Vec<String> = match std::fs::read_dir(&dir) {
                    Ok(entries) => entries
                        .filter_map(|entry| entry.ok())
                        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_file()))
                        .filter_map(|entry| entry.file_name().into_string().ok())
                        .filter(|name| file_name_ok(name.as_bytes()))
                        .collect(),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
                    Err(_) => return Err(FILE_FAILED),
                };

                names.sort();

                let list: Vec<u8> = names
                    .iter()
                    .flat_map(|name| name.bytes().chain([0]))
                    .collect();

                self.fill(buf, len, &list)
            }
            _ => Err(FILE_FAILED),
        }
    }

    fn file_name(&self) -> Result<String, i32> {
        let start = self.file_name as usize;
        let name: Vec<u8> = (start..start + FILE_NAME_MAX + 1)
            .map_while(|a| self.mem.get(a).copied())
            .take_while(|&b| b != 0)
            .collect();

        self.span(self.file_name, name.len() + 1, Access::Read)?;

        if file_name_ok(&name) {
            Ok(String::from_utf8_lossy(&name).into_owned())
        } else {
            Err(FILE_BAD_NAME)
        }
    }

    fn fill(&mut self, buf: u32, len: usize, data: &[u8]) -> Result<i32, i32> {
        let n = len.min(data.len());
        let span = self.span(buf, n, Access::Write)?;

        self.mem[span].copy_from_slice(&data[..n]);

        i32::try_from(data.len()).map_err(|_| FILE_FAILED)
    }

    fn mmio_reg(&self, slot: u32) -> u32 {
        let half = match slot {
            FILE_RESULT => return self.file_result as u32,
            VDP_STATUS => (((self.line >= self.mode().h as u32) as u16) << 15) | self.line as u16,
            IRQ_ENABLE => self.irq_enable,
            IRQ_ACK => self.irq_pending,
            LINE_COMPARE => self.line_compare,
            BRIGHTNESS => self.brightness as u16,
            LINE_INTERVAL => self.line_interval,
            SCREEN_MODE => self.mode as u16,
            KEY => self.keys.front().copied().unwrap_or(0),
            KEY_MODS => self.key_mods,
            MOUSE_BTN => self.mouse_btn,
            MOUSE_X => self.mouse[0],
            MOUSE_Y => self.mouse[1],
            PAD_1 => self.pads[0],
            PAD_2 => self.pads[1],
            _ => 0,
        };

        (half as u32) << 16
    }

    pub fn press_key(&mut self, key: u16) {
        if self.keys.len() == KEYS_MAX {
            self.keys.pop_front();
        }

        self.keys.push_back(key);
    }

    fn span(&self, address: u32, len: usize, need: Access) -> Result<Range<usize>, i32> {
        let start = address as usize;
        let end = start.checked_add(len).ok_or(FILE_BAD_BUFFER)?;

        if end > self.mem.len() {
            return Err(FILE_BAD_BUFFER);
        }

        let mapped = (start..end)
            .step_by(SPAN_STEP)
            .chain(end.checked_sub(1).filter(|_| len > 0))
            .all(|a| self.access(a as u32) >= need);

        if mapped {
            Ok(start..end)
        } else {
            Err(FILE_BAD_BUFFER)
        }
    }

    pub fn read(&self, address: u32, bytes: usize) -> Result<u32, BusError> {
        self.check(address, bytes, Access::Read)?;

        let mut v = 0u32;

        for i in 0..bytes {
            let a = address.wrapping_add(i as u32);
            let b = if a < MMIO_BASE {
                *self.mem.get(a as usize).unwrap_or(&0)
            } else if (AUDIO_BASE..AUDIO_END).contains(&a) {
                self.apu.read(a - AUDIO_BASE)
            } else {
                self.mmio_reg(a & !3).to_be_bytes()[(a & 3) as usize]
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
                KEY => {
                    self.keys.pop_front();
                }
                DEBUG_PUTC => {
                    let b = value as u8;

                    if self.debug_out.len() < DEBUG_OUT_CAP {
                        self.debug_out.push(b);
                    }

                    if printable(b) {
                        eprint!("{}", b as char);
                    }
                }
                EXIT => self.exit = Some(value as u8),
                FILE_NAME => self.file_name = value,
                FILE_BUF => self.file_buf = value,
                FILE_LEN => self.file_len = value,
                FILE_CMD => self.file_result = self.file_command(value).unwrap_or_else(|e| e),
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
        Bus::default()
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
    fn debug_putc_is_captured_up_to_the_cap() {
        let mut b = bus();

        for c in b"hi!" {
            b.write_u16(DEBUG_PUTC, *c as u16);
        }

        assert_eq!(b.debug_out, b"hi!");

        for _ in 0..DEBUG_OUT_CAP {
            b.write_u16(DEBUG_PUTC, b'x' as u16);
        }

        assert_eq!(b.debug_out.len(), DEBUG_OUT_CAP);
    }

    #[test]
    fn an_exit_write_latches_its_code() {
        let mut b = bus();

        assert_eq!(b.exit, None);

        b.write_u16(EXIT, 7);

        assert_eq!(b.exit, Some(7));
    }

    #[test]
    fn mouse_position_and_buttons_read_back() {
        let mut b = bus();

        b.mouse = [319, 7];
        b.mouse_btn = MOUSE_L | MOUSE_R;

        assert_eq!(b.read_u16(MOUSE_X), 319);
        assert_eq!(b.read_u16(MOUSE_Y), 7);
        assert_eq!(b.read_u16(MOUSE_BTN), 0b11);
    }

    #[test]
    fn keys_wait_in_order_until_written_and_the_oldest_is_dropped_when_full() {
        let mut b = bus();

        assert_eq!(b.read_u16(KEY), 0);
        b.write_u16(KEY, 0);

        for key in 1..=KEYS_MAX as u16 + 1 {
            b.press_key(key);
        }

        for key in 2..=KEYS_MAX as u16 + 1 {
            assert_eq!(b.read_u16(KEY), key);
            assert_eq!(b.read_u16(KEY), key, "a read removed the key");
            b.write_u16(KEY, 0);
        }

        assert_eq!(b.read_u16(KEY), 0);

        b.key_mods = KEY_SHIFT | KEY_ALT;
        assert_eq!(b.read_u16(KEY_MODS), 0x0500);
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
        let mut b = bus();

        b.mem[..4].copy_from_slice(&[0x12, 0x34, 0x56, 0x78]);

        assert_eq!(b.read(CART_BASE, 4), Ok(0x1234_5678));
        assert_eq!(
            b.read(CART_BASE + CART_SIZE - 4, 4),
            Ok(0),
            "the window past the image is still rom"
        );

        for a in [CART_BASE, 0x70, 0x78, CART_BASE + CART_SIZE - 1] {
            assert_eq!(b.write(a, 0xFF, 1), Err(BusError), "{a:#010x}");
        }

        assert_eq!(
            b.mem[..4],
            [0x12, 0x34, 0x56, 0x78],
            "a refused write landed"
        );
    }

    #[test]
    fn unmapped_addresses_fault_on_read_and_write() {
        let mut b = bus();

        for a in [
            CART_BASE + CART_SIZE,
            RAM_BASE - 1,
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
            "a write that starts below ram reached it"
        );
        assert_eq!(b.read(RAM_BASE - 2, 4), Err(BusError));
        assert_eq!(
            b.mem[RAM_BASE as usize..RAM_BASE as usize + 2],
            [0, 0],
            "the mapped half of a faulting write landed"
        );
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
        let mut b = Bus::flat(&[0; 8]);

        assert_eq!(b.write(0x3F0, 0x1234_5678, 4), Ok(()));
        assert_eq!(b.read(0x3F0, 4), Ok(0x1234_5678));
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
