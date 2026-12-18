//! Musashi binding. The C core is one global; every `Cpu` owns a context
//! copy and swaps it in under `LOCK` for the duration of each call, with
//! `BUS` pointing at the caller's bus so the memory callbacks can reach it.

use std::ffi::c_void;
use std::ptr;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::bus::{Bus, BusError};

const CPU_TYPE_68LC040: u32 = 8;
const REG_IR: u32 = 30;
const REG_PC: u32 = 16;
const STOP: u32 = 0x4E72;

static LOCK: Mutex<()> = Mutex::new(());
static mut BUS: *mut Bus = ptr::null_mut();
static mut HALTED: bool = false;
static mut PC: u32 = 0;
static mut RETIRED: u64 = 0;
static mut TRAP: bool = false;

pub struct Cpu {
    ctx: Box<[u64]>,
    pub full_cycles: u64,
    pub full_retired: u64,
    pub halted: bool,
    irq: u8,
    pub retired: u64,
}

unsafe extern "C-unwind" {
    fn m68k_pulse_bus_error();
}

unsafe extern "C" {
    fn m68k_context_size() -> u32;
    fn m68k_end_timeslice();
    fn m68k_execute(cycles: i32) -> i32;
    fn m68k_get_context(dst: *mut c_void) -> u32;
    fn m68k_get_reg(context: *mut c_void, reg: u32) -> u32;
    fn m68k_init();
    fn m68k_pulse_halt();
    fn m68k_pulse_reset();
    fn m68k_set_context(src: *mut c_void);
    fn m68k_set_cpu_type(cpu_type: u32);
    fn m68k_set_instr_hook_callback(hook: Option<unsafe extern "C" fn(u32)>);
    fn m68k_set_irq(level: u32);
}

impl Default for Cpu {
    fn default() -> Cpu {
        Cpu::new()
    }
}

impl Cpu {
    pub fn new() -> Cpu {
        let _lock = lock();

        unsafe {
            let words = (m68k_context_size() as usize).div_ceil(8);
            let mut ctx = vec![0u64; words].into_boxed_slice();

            m68k_set_context(ctx.as_mut_ptr().cast());
            m68k_init();
            m68k_set_cpu_type(CPU_TYPE_68LC040);
            m68k_set_instr_hook_callback(Some(step));
            m68k_get_context(ctx.as_mut_ptr().cast());

            Cpu {
                ctx,
                full_cycles: 0,
                full_retired: 0,
                halted: false,
                irq: 0,
                retired: 0,
            }
        }
    }

    pub fn reset(&mut self, bus: &mut Bus) {
        self.with(bus, || unsafe { m68k_pulse_reset() });
        self.halted = false;
    }

    pub fn run(&mut self, bus: &mut Bus, cycles: u32) -> u32 {
        let irq = self.irq;
        let before = self.retired;

        let (used, skipped) = self.with(bus, || unsafe {
            m68k_set_irq(irq as u32);

            (m68k_execute(cycles as i32) as u32, skipped())
        });

        if self.halted {
            return cycles;
        }

        if self.retired > before && !skipped {
            self.full_cycles += used as u64;
            self.full_retired += self.retired - before;
        }

        used
    }

    pub fn set_irq(&mut self, level: u8) {
        self.irq = level;
    }

    fn with<T>(&mut self, bus: &mut Bus, f: impl FnOnce() -> T) -> T {
        let _lock = lock();

        unsafe {
            m68k_set_context(self.ctx.as_mut_ptr().cast());
            BUS = bus;
            HALTED = false;
            TRAP = false;
            let before = RETIRED;

            let r = f();

            self.halted |= HALTED;
            self.retired += RETIRED - before;
            BUS = ptr::null_mut();
            m68k_get_context(self.ctx.as_mut_ptr().cast());

            r
        }
    }
}

fn lock() -> MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

unsafe fn bus<'a>() -> &'a mut Bus {
    unsafe { &mut *BUS }
}

unsafe fn skipped() -> bool {
    unsafe {
        let ir = m68k_get_reg(ptr::null_mut(), REG_IR);
        let pc = m68k_get_reg(ptr::null_mut(), REG_PC);
        let jump = ir >> 8 == 0x60 || ir & 0xFFC0 == 0x4EC0;

        ir == STOP || (jump && bus().read_u16(pc) as u32 == ir)
    }
}

unsafe extern "C" fn step(pc: u32) {
    unsafe {
        PC = pc;
        RETIRED += 1;
        TRAP = true;
    }
}

unsafe fn fault(a: u32) {
    unsafe {
        if TRAP {
            TRAP = false;
            m68k_pulse_bus_error();
        }

        if !HALTED {
            let pc = PC;

            eprintln!("vega68: cpu halted: double bus fault at {a:#010x}, pc {pc:#010x}");
        }

        HALTED = true;
        m68k_pulse_halt();
        m68k_end_timeslice();
    }
}

fn read(a: u32, bytes: usize) -> u32 {
    match unsafe { bus() }.read(a, bytes) {
        Ok(v) => v,
        Err(BusError) => {
            unsafe { fault(a) };
            0
        }
    }
}

fn write(a: u32, v: u32, bytes: usize) {
    if unsafe { bus() }.write(a, v, bytes).is_err() {
        unsafe { fault(a) }
    }
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn m68k_read_memory_8(a: u32) -> u32 {
    read(a, 1)
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn m68k_read_memory_16(a: u32) -> u32 {
    read(a, 2)
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn m68k_read_memory_32(a: u32) -> u32 {
    read(a, 4)
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn m68k_write_memory_8(a: u32, v: u32) {
    write(a, v, 1)
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn m68k_write_memory_16(a: u32, v: u32) {
    write(a, v, 2)
}

#[unsafe(no_mangle)]
pub extern "C-unwind" fn m68k_write_memory_32(a: u32, v: u32) {
    write(a, v, 4)
}

#[unsafe(no_mangle)]
pub extern "C" fn m68k_read_disassembler_8(a: u32) -> u32 {
    unsafe { bus() }.read_u8(a) as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn m68k_read_disassembler_16(a: u32) -> u32 {
    unsafe { bus() }.read_u16(a) as u32
}

#[unsafe(no_mangle)]
pub extern "C" fn m68k_read_disassembler_32(a: u32) -> u32 {
    unsafe { bus() }.read_u32(a)
}
