use crate::{EncodeError, LinearSymbol};

// ISO/IEC 16388:2023, Table 1. Bit 8 is the leftmost element; a set bit is wide.
const PATTERNS: [u16; 44] = [
    0x034, 0x121, 0x061, 0x160, 0x031, 0x130, 0x070, 0x025, 0x124, 0x064, 0x109, 0x049, 0x148, 0x019, 0x118,
    0x058, 0x00d, 0x10c, 0x04c, 0x01c, 0x103, 0x043, 0x142, 0x013, 0x112, 0x052, 0x007, 0x106, 0x046, 0x016,
    0x181, 0x0c1, 0x1c0, 0x091, 0x190, 0x0d0, 0x085, 0x184, 0x0c4, 0x0a8, 0x0a2, 0x08a, 0x02a, 0x094,
];
const ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-. $/+%";
const START_STOP: usize = ALPHABET.len();

fn value(byte: u8) -> Option<usize> {
    ALPHABET.iter().position(|&candidate| candidate == byte)
}

/// ISO/IEC 16388 Annex A. Code 93 uses the same byte expansion with separate shifts.
pub(crate) fn full_ascii(byte: u8) -> Option<(Option<u8>, u8)> {
    let pair = match byte {
        0 => (Some(b'%'), b'U'),
        1..=26 => (Some(b'$'), b'A' + byte - 1),
        27..=31 => (Some(b'%'), b'A' + byte - 27),
        b' ' | b'-' | b'.' | b'0'..=b'9' | b'A'..=b'Z' => (None, byte),
        b'!'..=b',' => (Some(b'/'), b'A' + byte - b'!'),
        b'/' => (Some(b'/'), b'O'),
        b':' => (Some(b'/'), b'Z'),
        b';'..=b'?' => (Some(b'%'), b'F' + byte - b';'),
        b'@' => (Some(b'%'), b'V'),
        b'['..=b'_' => (Some(b'%'), b'K' + byte - b'['),
        b'`' => (Some(b'%'), b'W'),
        b'a'..=b'z' => (Some(b'+'), b'A' + byte - b'a'),
        b'{'..=127 => (Some(b'%'), b'P' + byte - b'{'),
        _ => return None,
    };
    Some(pair)
}

fn encode(data: &[u8], extended: bool, checksum: bool) -> Option<Vec<u8>> {
    let mut symbols = Vec::with_capacity(data.len() + 3);
    symbols.push(START_STOP);
    for &byte in data {
        if extended {
            let (shift, letter) = full_ascii(byte)?;
            if let Some(shift) = shift {
                symbols.push(value(shift)?);
            }
            symbols.push(value(letter)?);
        } else {
            symbols.push(value(byte.to_ascii_uppercase())?);
        }
    }
    if checksum {
        let digit = symbols.iter().skip(1).sum::<usize>() % ALPHABET.len();
        symbols.push(digit);
    }
    symbols.push(START_STOP);

    let mut widths = Vec::with_capacity(symbols.len() * 10);
    for symbol in symbols {
        let pattern = PATTERNS[symbol];
        widths.extend(
            (0..9)
                .rev()
                .map(|bit| 1 + 2 * u8::from(pattern & (1 << bit) != 0)),
        );
        widths.push(1);
    }
    Some(widths)
}

pub(crate) fn symbol(data: &[u8], extended: bool, checksum: bool) -> Result<LinearSymbol, EncodeError> {
    encode(data, extended, checksum)
        .map(LinearSymbol::from_widths)
        .ok_or(EncodeError::InvalidPayload)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_code39_normalizes_lowercase_and_checks_expanded_data() {
        assert_eq!(encode(b"a", false, false), encode(b"A", false, false));
        assert_eq!(encode(b"A", false, true), encode(b"AA", false, false));
        assert!(encode(b"*", false, false).is_none());
        assert_eq!(encode(b"", false, false).unwrap().len(), 20);
    }

    #[test]
    fn extended_code39_preserves_lowercase_and_vertical_tab() {
        assert_eq!(encode(b"a", true, false), encode(b"+A", false, false));
        assert_eq!(encode(b"\x0b", true, false), encode(b"$K", false, false));
        assert_eq!(encode(b"a", true, true), encode(b"+A", false, true));
        assert!(encode(b"\xff", true, false).is_none());
    }
}
