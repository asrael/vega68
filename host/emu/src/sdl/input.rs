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
    pub mods: u16,
    pub over_frame: bool,
    pub rstick: (f64, f64),
    pub shown: bool,
    pub typed: Vec<u16>,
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

    pub fn key_code(code: SDL_Scancode, mods: u16) -> Option<u16> {
        let shift = if mods & bus::KEY_SHIFT != 0 {
            SDL_KMOD_SHIFT
        } else {
            SDL_KMOD_NONE
        };

        let key = match unsafe { SDL_GetKeyFromScancode(code, shift, false) } {
            SDLK_LEFT => bus::KEY_LEFT,
            SDLK_RIGHT => bus::KEY_RIGHT,
            SDLK_UP => bus::KEY_UP,
            SDLK_DOWN => bus::KEY_DOWN,
            key => u16::try_from(key.0)
                .ok()
                .filter(|k| (1..0x80).contains(k))?,
        };

        Some(key | mods)
    }

    pub fn key_mods(state: SDL_Keymod) -> u16 {
        [
            (SDL_KMOD_SHIFT, bus::KEY_SHIFT),
            (SDL_KMOD_CTRL | SDL_KMOD_GUI, bus::KEY_CTRL),
            (SDL_KMOD_ALT, bus::KEY_ALT),
        ]
        .iter()
        .filter(|(mask, _)| state & *mask != SDL_KMOD_NONE)
        .fold(0, |mods, (_, bit)| mods | bit)
    }

    pub fn mouse_buttons(&self) -> u16 {
        let pads = self.pads();
        let mut buttons = self.buttons;

        if pads & bus::PAD_A != 0 {
            buttons |= bus::MOUSE_L;
        }

        if pads & bus::PAD_B != 0 {
            buttons |= bus::MOUSE_R;
        }

        buttons
    }

    pub fn mouse_xy(&self, hi: bool) -> [u16; 2] {
        let shift = !hi as u32;
        let (x, y) = if self.shown {
            self.cursor
        } else {
            (HI.w as f64, HI.h as f64)
        };

        [x as u16 >> shift, y as u16 >> shift]
    }

    pub fn pads(&self) -> u16 {
        self.keys | self.gamepad | self.lstick
    }

    pub fn set_cursor(&mut self, x: f64, y: f64) {
        self.over_frame = (0.0..HI.w as f64).contains(&x) && (0.0..HI.h as f64).contains(&y);
        self.cursor = (
            x.clamp(0.0, (HI.w - 1) as f64),
            y.clamp(0.0, (HI.h - 1) as f64),
        );
    }

    pub fn update_cursor(&mut self) {
        if self.rstick != (0.0, 0.0) {
            self.set_cursor(
                self.cursor.0 + self.rstick.0 * Self::CURSOR_SPEED,
                self.cursor.1 + self.rstick.1 * Self::CURSOR_SPEED,
            );
            self.over_frame = true;
        }

        self.shown = self.over_frame || self.shown && self.mouse_buttons() != 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_become_characters_with_modifiers() {
        let key = Input::key_code;

        assert_eq!(key(SDL_SCANCODE_B, 0), Some(b'b' as u16));
        assert_eq!(
            key(SDL_SCANCODE_H, bus::KEY_SHIFT),
            Some(b'H' as u16 | bus::KEY_SHIFT)
        );
        assert_eq!(
            key(SDL_SCANCODE_Z, bus::KEY_CTRL),
            Some(b'z' as u16 | bus::KEY_CTRL)
        );
        assert_eq!(key(SDL_SCANCODE_UP, 0), Some(bus::KEY_UP));
        assert_eq!(key(SDL_SCANCODE_LSHIFT, bus::KEY_SHIFT), None);
        assert_eq!(key(SDL_SCANCODE_F1, 0), None);

        assert_eq!(Input::key_mods(SDL_KMOD_LGUI), bus::KEY_CTRL);
        assert_eq!(
            Input::key_mods(SDL_KMOD_RSHIFT | SDL_KMOD_LALT | SDL_KMOD_CAPS),
            bus::KEY_SHIFT | bus::KEY_ALT
        );
    }

    #[test]
    fn the_mouse_is_off_screen_outside_the_frame_unless_a_button_is_held() {
        let mut input = Input::default();
        let mut at = |x: f64, y: f64, buttons: u16, keys: u16| {
            input.set_cursor(x, y);
            input.buttons = buttons;
            input.keys = keys;
            input.update_cursor();

            input.mouse_xy(true)
        };

        assert_eq!(at(-1.0, 50.0, 0, 0), [640, 360]);
        assert_eq!(at(-1.0, 50.0, bus::MOUSE_L, 0), [640, 360]);
        assert_eq!(at(9.0, 50.0, bus::MOUSE_L, 0), [9, 50]);
        assert_eq!(at(-90.0, 50.0, bus::MOUSE_L, 0), [0, 50]);
        assert_eq!(at(-90.0, 50.0, 0, bus::PAD_A), [0, 50]);
        assert_eq!(at(-90.0, 50.0, 0, 0), [640, 360]);
        assert_eq!(at(639.9, 359.9, 0, 0), [639, 359]);
        assert_eq!(at(640.0, 20.0, 0, 0), [640, 360]);
        assert_eq!(input.mouse_xy(false), [320, 180]);
    }

    #[test]
    fn the_right_stick_brings_the_pointer_back_and_stops_at_the_edge() {
        let mut input = Input::default();

        input.set_cursor(8.0, 50.0);
        input.over_frame = false;
        input.update_cursor();
        assert_eq!(input.mouse_xy(true), [640, 360]);

        input.rstick.0 = -1.0;
        input.update_cursor();
        input.update_cursor();
        assert_eq!(input.mouse_xy(true), [0, 50]);

        input.rstick.0 = 0.0;
        input.update_cursor();
        assert_eq!(input.mouse_xy(true), [0, 50]);
    }
}
