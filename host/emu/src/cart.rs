use crate::bus::{CART_BASE, CART_SIZE};

pub const BUNDLE_MAGIC: [u8; 8] = *b"V68BNDL\0";
pub const HEADER_LEN: usize = 16;
pub const MAGIC: [u8; 4] = *b"V68\0";
pub const VERSION: u32 = 0;

#[derive(Debug, PartialEq, Eq)]
pub enum CartError {
    BadEntry(u32),
    BadFooter,
    BadMagic,
    BadVersion(u32),
    Empty,
    OddEntry(u32),
    TooLarge(usize),
    Truncated,
}

impl std::fmt::Display for CartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BadEntry(entry) => write!(f, "entry {entry:#010x} is outside the cart image"),
            Self::BadFooter => f.write_str("bundled cart length exceeds the executable"),
            Self::BadMagic => f.write_str("not a .v68 cart (bad magic)"),
            Self::BadVersion(version) => write!(f, "cart format version {version} is unsupported"),
            Self::Empty => f.write_str("entry is 0"),
            Self::OddEntry(entry) => write!(f, "entry {entry:#010x} is odd"),
            Self::TooLarge(len) => write!(f, "{len} bytes, over the {CART_SIZE}-byte cart window"),
            Self::Truncated => f.write_str("truncated"),
        }
    }
}

pub fn bundled(exe: &[u8]) -> Result<Option<&[u8]>, CartError> {
    const FOOTER: usize = 8 + BUNDLE_MAGIC.len();

    let Some(foot) = exe.len().checked_sub(FOOTER) else {
        return Ok(None);
    };

    if exe[foot + 8..] != BUNDLE_MAGIC {
        return Ok(None);
    }

    let len = u64::from_be_bytes(exe[foot..foot + 8].try_into().unwrap());
    let start = usize::try_from(len)
        .ok()
        .and_then(|l| foot.checked_sub(l))
        .ok_or(CartError::BadFooter)?;

    Ok(Some(&exe[start..foot]))
}

pub fn parse(file: &[u8]) -> Result<u32, CartError> {
    if file.len() < HEADER_LEN {
        return Err(CartError::Truncated);
    }

    if file[0..4] != MAGIC {
        return Err(CartError::BadMagic);
    }

    if file.len() > CART_SIZE as usize {
        return Err(CartError::TooLarge(file.len()));
    }

    let be32 = |o: usize| u32::from_be_bytes(file[o..o + 4].try_into().unwrap());
    let version = be32(4);

    if version != VERSION {
        return Err(CartError::BadVersion(version));
    }

    let entry = be32(8);

    if entry == 0 {
        return Err(CartError::Empty);
    }

    let offset = entry
        .checked_sub(CART_BASE)
        .map_or(usize::MAX, |o| o as usize);

    if !(HEADER_LEN..file.len()).contains(&offset) {
        return Err(CartError::BadEntry(entry));
    }

    if entry % 2 != 0 {
        return Err(CartError::OddEntry(entry));
    }

    Ok(entry)
}

#[cfg(test)]
pub(crate) fn test_bios() -> Vec<u8> {
    use crate::bus::STACK_TOP;

    let mut b = Vec::new();

    b.extend_from_slice(&STACK_TOP.to_be_bytes()); // vector 0: initial SP
    b.extend_from_slice(&8u32.to_be_bytes()); // vector 1: reset PC
    b.extend_from_slice(&[0x23, 0xfc, 0x00, 0x00, 0x00, 0x7f, 0xff, 0x00, 0x00, 0x10]); // move.l #0x7F, BRIGHTNESS
    b.extend_from_slice(&[0x4e, 0xf9]); // jmp cart entry
    b.extend_from_slice(&(CART_BASE + HEADER_LEN as u32).to_be_bytes());

    b
}

#[cfg(test)]
pub(crate) fn test_cart(code: &[u8]) -> Vec<u8> {
    [
        &MAGIC[..],
        &VERSION.to_be_bytes(),
        &(CART_BASE + HEADER_LEN as u32).to_be_bytes(),
        &[0; 4],
        code,
    ]
    .concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_finds_the_cart_appended_to_an_executable() {
        let bundle = |exe: &[u8], len: u64| [exe, &len.to_be_bytes(), &BUNDLE_MAGIC].concat();

        for plain in [
            &b"no footer here, just plain trailing bytes"[..],
            b"short",
            b"",
        ] {
            assert_eq!(bundled(plain), Ok(None));
        }

        assert_eq!(
            bundled(&bundle(b"an executable image, cart bytes", 10)),
            Ok(Some(&b"cart bytes"[..]))
        );
        assert_eq!(bundled(&bundle(b"exe", 0)), Ok(Some(&b""[..])));

        let e = bundled(&bundle(b"tiny", 100)).unwrap_err();

        assert_eq!(e, CartError::BadFooter);
        assert!(e.to_string().contains("exceeds the executable"), "{e}");
    }

    #[test]
    fn parse_returns_the_entry_or_says_what_is_wrong() {
        const ENTRY: u32 = CART_BASE + HEADER_LEN as u32;

        let good = test_cart(&[0x60, 0xfe]);
        let with = |at: usize, bytes: &[u8]| {
            let mut f = good.clone();

            f[at..at + bytes.len()].copy_from_slice(bytes);

            f
        };
        let entry = |e: u32| with(8, &e.to_be_bytes());
        let mut huge = good.clone();

        huge.resize(CART_SIZE as usize + 1, 0);

        assert_eq!(parse(&good), Ok(ENTRY));

        let mut bad = vec![
            (Vec::new(), CartError::Truncated, "truncated"),
            (
                good[..HEADER_LEN - 1].to_vec(),
                CartError::Truncated,
                "truncated",
            ),
            (with(0, b"X"), CartError::BadMagic, "bad magic"),
            (huge, CartError::TooLarge(0x0100_0001), "16777217 bytes"),
            (with(7, &[1]), CartError::BadVersion(1), "version 1"),
            (entry(0), CartError::Empty, "entry is 0"),
            (
                entry(ENTRY + 1),
                CartError::OddEntry(ENTRY + 1),
                "0x01000011 is odd",
            ),
        ];

        for e in [
            1,
            CART_BASE - 1,
            CART_BASE,
            ENTRY - 4,
            ENTRY + 2,
            CART_BASE + CART_SIZE,
            u32::MAX,
        ] {
            bad.push((entry(e), CartError::BadEntry(e), "is outside the cart"));
        }

        for (file, want, says) in bad {
            let e = parse(&file).unwrap_err();

            assert_eq!(e, want);
            assert!(e.to_string().contains(says), "{e}");
        }
    }
}
