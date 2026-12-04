use crate::{EncodeError, LinearSymbol, code39::full_ascii};

// AIM BC5, the nine-module bar/space patterns in symbol value order.
const PATTERNS: [u16; 48] = [
    0x114, 0x148, 0x144, 0x142, 0x128, 0x124, 0x122, 0x150, 0x112, 0x10a, 0x1a8, 0x1a4, 0x1a2, 0x194, 0x192,
    0x18a, 0x168, 0x164, 0x162, 0x134, 0x11a, 0x158, 0x14c, 0x146, 0x12c, 0x116, 0x1b4, 0x1b2, 0x1ac, 0x1a6,
    0x196, 0x19a, 0x16c, 0x166, 0x136, 0x13a, 0x12e, 0x1d4, 0x1d2, 0x1ca, 0x16e, 0x176, 0x1ae, 0x126, 0x1da,
    0x1d6, 0x132, 0x15e,
];
const ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-. $/+%";
const GUARD: usize = 47;

fn symbols(data: &[u8]) -> Result<Vec<usize>, EncodeError> {
    let mut values = Vec::with_capacity(data.len() + 2);
    for &byte in data {
        let (shift, character) = full_ascii(byte).ok_or(EncodeError::InvalidPayload)?;
        if let Some(shift) = shift {
            let value = match shift {
                b'$' => 43,
                b'%' => 44,
                b'/' => 45,
                b'+' => 46,
                _ => return Err(EncodeError::InvalidPayload),
            };
            values.push(value);
        }
        let value = ALPHABET
            .iter()
            .position(|&candidate| candidate == character)
            .ok_or(EncodeError::InvalidPayload)?;
        values.push(value);
    }
    Ok(values)
}

fn check(values: &[usize], cycle: usize) -> usize {
    values
        .iter()
        .rev()
        .enumerate()
        .map(|(index, value)| value * (1 + index % cycle))
        .sum::<usize>()
        % GUARD
}

pub(crate) fn encode(data: &[u8]) -> Result<LinearSymbol, EncodeError> {
    let mut values = symbols(data)?;
    values.push(check(&values, 20));
    values.push(check(&values, 15));
    let mut widths = Vec::with_capacity((values.len() + 2) * 6 + 1);
    for value in [GUARD].into_iter().chain(values).chain([GUARD]) {
        let pattern = PATTERNS[value];
        let mut previous = true;
        let mut width = 0;
        for bit in (0..9).rev() {
            let dark = pattern & (1 << bit) != 0;
            if dark != previous {
                widths.push(width);
                width = 0;
                previous = dark;
            }
            width += 1;
        }
        widths.push(width);
    }
    widths.push(1);
    Ok(LinearSymbol::from_widths(widths))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_ascii_keeps_lowercase_and_vertical_tab() {
        assert_eq!(symbols(b"a\x0b"), Ok(vec![46, 10, 43, 20]));
        assert_eq!(symbols(b"\xff"), Err(EncodeError::InvalidPayload));
    }
}
