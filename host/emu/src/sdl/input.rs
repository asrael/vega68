use sdl3_sys::everything::*;

use vega68::bus;
use vega68::vdp::HI;

#[derive(Default)]
pub struct Input {
    pub buttons: u16,
    pub cursor: (f64, f64),
    pub gamepad: u16,
    pub keys: u16,
    pub lstick: u16,
    pub rstick: (f64, f64),
}

impl Input {
    const CURSOR_SPEED: f64 = 8.0;
    const DEADZONE: i16 = 4_915;
    const STICK_ON: i16 = 16_384;

    pub fn apply_axis(&mut self, axis: SDL_GamepadAxis, raw: i16) {
        let analog = |v: i16| {
            if v.abs() > Self::DEADZONE {
                v as f64 / 32_767.0
            } else {
                0.0
            }
        };

        match axis {
            SDL_GAMEPAD_AXIS_LEFTY => {
                self.lstick &= !(bus::PAD_UP | bus::PAD_DOWN);

                if raw < -Self::STICK_ON {
                    self.lstick |= bus::PAD_UP;
                } else if raw > Self::STICK_ON {
                    self.lstick |= bus::PAD_DOWN;
                }
            }

            SDL_GAMEPAD_AXIS_LEFTX => {
                self.lstick &= !(bus::PAD_LEFT | bus::PAD_RIGHT);

                if raw < -Self::STICK_ON {
                    self.lstick |= bus::PAD_LEFT;
                } else if raw > Self::STICK_ON {
                    self.lstick |= bus::PAD_RIGHT;
                }
            }

            SDL_GAMEPAD_AXIS_RIGHTX => self.rstick.0 = analog(raw),
            SDL_GAMEPAD_AXIS_RIGHTY => self.rstick.1 = analog(raw),

            _ => {}
        }
    }

    pub fn drive_cursor(&mut self) {
        self.set_cursor(
            self.cursor.0 + self.rstick.0 * Self::CURSOR_SPEED,
            self.cursor.1 + self.rstick.1 * Self::CURSOR_SPEED,
        );
    }

    pub fn gamepad_bit(button: SDL_GamepadButton) -> Option<u16> {
        Some(match button {
            SDL_GAMEPAD_BUTTON_DPAD_UP => bus::PAD_UP,
            SDL_GAMEPAD_BUTTON_DPAD_DOWN => bus::PAD_DOWN,
            SDL_GAMEPAD_BUTTON_DPAD_LEFT => bus::PAD_LEFT,
            SDL_GAMEPAD_BUTTON_DPAD_RIGHT => bus::PAD_RIGHT,
            SDL_GAMEPAD_BUTTON_EAST => bus::PAD_A,
            SDL_GAMEPAD_BUTTON_SOUTH => bus::PAD_B,
            SDL_GAMEPAD_BUTTON_NORTH => bus::PAD_X,
            SDL_GAMEPAD_BUTTON_WEST => bus::PAD_Y,
            SDL_GAMEPAD_BUTTON_START => bus::PAD_START,
            SDL_GAMEPAD_BUTTON_BACK => bus::PAD_SELECT,
            SDL_GAMEPAD_BUTTON_LEFT_SHOULDER => bus::PAD_L,
            SDL_GAMEPAD_BUTTON_RIGHT_SHOULDER => bus::PAD_R,
            _ => return None,
        })
    }

    pub fn key_bit(code: SDL_Scancode) -> Option<u16> {
        Some(match code {
            SDL_SCANCODE_UP | SDL_SCANCODE_W => bus::PAD_UP,
            SDL_SCANCODE_DOWN | SDL_SCANCODE_S => bus::PAD_DOWN,
            SDL_SCANCODE_LEFT | SDL_SCANCODE_A => bus::PAD_LEFT,
            SDL_SCANCODE_RIGHT | SDL_SCANCODE_D => bus::PAD_RIGHT,
            SDL_SCANCODE_X => bus::PAD_A,
            SDL_SCANCODE_Z => bus::PAD_B,
            SDL_SCANCODE_C => bus::PAD_X,
            SDL_SCANCODE_V => bus::PAD_Y,
            SDL_SCANCODE_RETURN => bus::PAD_START,
            SDL_SCANCODE_RSHIFT => bus::PAD_SELECT,
            SDL_SCANCODE_Q => bus::PAD_L,
            SDL_SCANCODE_E => bus::PAD_R,
            _ => return None,
        })
    }

    pub fn mouse_xy(&self, hi: bool) -> [u16; 2] {
        let shift = !hi as u32;

        [
            (self.cursor.0 as u16) >> shift,
            (self.cursor.1 as u16) >> shift,
        ]
    }

    pub fn set_cursor(&mut self, x: f64, y: f64) {
        self.cursor = (
            x.clamp(0.0, (HI.w - 1) as f64),
            y.clamp(0.0, (HI.h - 1) as f64),
        );
    }
}
