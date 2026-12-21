use std::time::{Duration, Instant};

use vega68::System;
use vega68::bus;
use vega68::vdp::HI;

use crate::sdl::{AudioOut, Input, Platform};
use crate::watch::Watch;

const DRIFT_DIVISOR: i64 = 32;
const FRAME: Duration = Duration::from_nanos(16_666_667);
const MAX_DRIFT: i64 = 2_000_000;
const SAMPLE_NANOS: i64 = 1_000_000_000 / 48_000;

pub struct App {
    audio: Option<AudioOut>,
    frame: Vec<u32>,
    input: Input,
    next_frame: Instant,
    platform: Platform,
    system: System,
    watch: Option<Watch>,
}

impl App {
    pub fn new(system: System, scale: Option<usize>, watch: Option<Watch>) -> App {
        App {
            audio: AudioOut::new(),
            frame: vec![0u32; HI.w * HI.h],
            input: Input::default(),
            next_frame: Instant::now(),
            platform: Platform::new(scale),
            system,
            watch,
        }
    }

    pub fn run(mut self) -> i32 {
        loop {
            if !self.platform.poll(&mut self.input) {
                return 0;
            }

            let now = Instant::now();
            if now >= self.next_frame {
                if let Some(w) = &mut self.watch {
                    w.poll(&mut self.system);
                }

                let pads = self.input.keys | self.input.gamepad | self.input.lstick;
                let mut buttons = self.input.buttons;

                if pads & bus::PAD_A != 0 {
                    buttons |= bus::MOUSE_L;
                }

                if pads & bus::PAD_B != 0 {
                    buttons |= bus::MOUSE_R;
                }

                self.input.drive_cursor();

                self.system.bus.pads[0] = pads;
                self.system.bus.mouse = self.input.mouse_xy(self.system.bus.mode_next == 1);
                self.system.bus.mouse_btn = buttons;
                self.system.run_frame();

                if let Some(code) = self.system.bus.exit {
                    return code as i32;
                }

                let drift = match &self.audio {
                    Some(a) => {
                        let ahead = a.queued() as i64 - a.target() as i64;

                        a.push(&self.system.bus.apu.frame);

                        (ahead * SAMPLE_NANOS / DRIFT_DIVISOR).clamp(-MAX_DRIFT, MAX_DRIFT)
                    }
                    None => 0,
                };

                self.system.render(&mut self.frame);

                let mode = self.system.mode();
                self.platform
                    .present(&self.frame[..mode.w * mode.h], mode.w, mode.h);
                let step = Duration::from_nanos((FRAME.as_nanos() as i64 + drift) as u64);

                self.next_frame = (self.next_frame + step).max(now - FRAME);
            }

            self.platform.wait(
                self.next_frame
                    .saturating_duration_since(Instant::now())
                    .as_millis() as i32,
            );
        }
    }

    pub fn run_headless(mut system: System, frames: u64, mut watch: Option<Watch>) -> i32 {
        let mut frame = vec![0u32; HI.w * HI.h];

        for i in 0..frames {
            if let Some(w) = &mut watch {
                w.poll(&mut system);
            }

            system.run_frame();
            system.render(&mut frame);
            let mode = system.mode();

            println!(
                "frame {i} {:016x}",
                vega68::fnv1a64(
                    frame[..mode.w * mode.h]
                        .iter()
                        .flat_map(|p| p.to_le_bytes())
                )
            );

            if let Some(code) = system.bus.exit {
                return code as i32;
            }
        }

        0
    }
}
