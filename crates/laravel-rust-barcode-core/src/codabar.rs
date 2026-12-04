use crate::{EncodeError, LinearSymbol};

const ALPHABET: &[u8; 20] = b"0123456789-$:/.+ABCD";
// ANSI/AIM BC3. Bit 6 is the leftmost run; a set bit denotes a wide element.
const PATTERNS: [u8; 20] = [
    0x03, 0x06, 0x09, 0x60, 0x12, 0x42, 0x21, 0x24, 0x30, 0x48, 0x0c, 0x18, 0x45, 0x51, 0x54, 0x15, 0x1a,
    0x29, 0x0b, 0x0e,
];

fn framed(data: &[u8]) -> Result<Vec<u8>, EncodeError> {
    let mut bytes: Vec<_> = data.iter().map(u8::to_ascii_uppercase).collect();
    let delimiter = |byte: &u8| matches!(byte, b'A'..=b'D');
    if !bytes.first().is_some_and(delimiter) {
        bytes.insert(0, b'A');
    }
    if bytes.len() == 1 || !bytes.last().is_some_and(delimiter) {
        bytes.push(b'A');
    }
    if bytes[1..bytes.len() - 1].iter().any(delimiter) {
        return Err(EncodeError::InvalidPayload);
    }
    Ok(bytes)
}

pub(crate) fn encode(data: &[u8]) -> Result<LinearSymbol, EncodeError> {
    let bytes = framed(data)?;
    let mut widths = Vec::with_capacity(bytes.len() * 8);
    for byte in bytes {
        let index = ALPHABET
            .iter()
            .position(|&symbol| symbol == byte)
            .ok_or(EncodeError::InvalidPayload)?;
        let pattern = PATTERNS[index];
        widths.extend((0..7).rev().map(|bit| 1 + u8::from(pattern & (1 << bit) != 0)));
        widths.push(1);
    }
    Ok(LinearSymbol::from_widths(widths))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caller_delimiters_are_only_used_at_the_boundaries() {
        for (input, expected) in [
            (b"A1234B".as_slice(), b"A1234B".as_slice()),
            (b"b1234", b"B1234A"),
            (b"1234D", b"A1234D"),
            (b"B", b"BA"),
            (b"", b"AA"),
        ] {
            assert_eq!(framed(input).as_deref(), Ok(expected));
        }
        assert_eq!(encode(b"A12B34C"), Err(EncodeError::InvalidPayload));
        assert_eq!(encode(b"E1234"), Err(EncodeError::InvalidPayload));
    }
}
