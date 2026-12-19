use vega68::System;

use std::time::SystemTime;

pub struct Watch {
    bytes: Vec<u8>,
    mtime: Option<SystemTime>,
    path: String,
}

impl Watch {
    pub fn new(path: String, bytes: Vec<u8>) -> Self {
        let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();

        Watch { bytes, mtime, path }
    }

    pub fn poll(&mut self, sys: &mut System) {
        let Some(mtime) = std::fs::metadata(&self.path)
            .and_then(|m| m.modified())
            .ok()
        else {
            return;
        };

        if Some(mtime) == self.mtime {
            return;
        }
        self.mtime = Some(mtime);

        let bytes = match std::fs::read(&self.path) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("vega68: watch: failed to read {}: {e}", self.path);
                return;
            }
        };

        if bytes == self.bytes {
            return;
        }

        match sys.reload(&bytes) {
            Ok(()) => {
                eprintln!("vega68: reloaded {}", self.path);
                self.bytes = bytes;
            }
            Err(e) => eprintln!("vega68: watch: {} is not a valid cart: {e}", self.path),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::fs::File;
    use std::time::Duration;

    use vega68::cart::{HEADER_LEN, MAGIC, VECTORS_LEN};

    fn cart(code: &[u8]) -> Vec<u8> {
        [
            &[0; 4][..],
            &(HEADER_LEN as u32).to_be_bytes(),
            &[0; VECTORS_LEN - 8],
            &MAGIC,
            code,
        ]
        .concat()
    }

    #[test]
    fn poll_reloads_only_when_the_file_changes_to_another_valid_cart() {
        let path = std::env::temp_dir().join(format!("vega68-watch-{}.v68", std::process::id()));
        let (old, new) = (cart(&[0x60, 0xfe]), cart(&[0x4e, 0x71, 0x60, 0xfe]));
        let mut age = SystemTime::now();
        let mut save = |bytes: &[u8]| {
            age += Duration::from_secs(1);
            std::fs::write(&path, bytes).unwrap();
            File::options()
                .write(true)
                .open(&path)
                .unwrap()
                .set_modified(age)
                .unwrap();
        };

        save(&old);

        let mut sys = System::new(&old).unwrap();
        let mut watch = Watch::new(path.to_string_lossy().into_owned(), old.clone());

        for (what, bytes, reloads) in [
            ("an untouched file", None, false),
            ("the same bytes saved again", Some(&old[..]), false),
            ("a file that is not a cart", Some(&b"junk"[..]), false),
            ("a new cart", Some(&new[..]), true),
        ] {
            if let Some(bytes) = bytes {
                save(bytes);
            }

            sys.bus.exit = Some(9);
            watch.poll(&mut sys);

            assert_eq!(sys.bus.exit.is_none(), reloads, "{what}");
        }

        sys.bus.exit = Some(9);
        std::fs::remove_file(&path).unwrap();
        watch.poll(&mut sys);
        std::fs::create_dir(&path).unwrap();
        watch.poll(&mut sys);
        std::fs::remove_dir(&path).unwrap();

        assert_eq!(sys.bus.exit, Some(9), "a file that went away reloaded");
    }
}
