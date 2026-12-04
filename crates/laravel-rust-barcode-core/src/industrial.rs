use crate::{EncodeError, LinearSymbol};

// ANSI/AIM BC2 and ISO/IEC 16390. Each digit has two wide and three narrow elements.
const TWO_OF_FIVE: [[bool; 5]; 10] = [
    [false, false, true, true, false],
    [true, false, false, false, true],
    [false, true, false, false, true],
    [true, true, false, false, false],
    [false, false, true, false, true],
    [true, false, true, false, false],
    [false, true, true, false, false],
    [false, false, false, true, true],
    [true, false, false, true, false],
    [false, true, false, true, false],
];

pub(crate) fn two_of_five(
    data: &[u8],
    interleaved: bool,
    checksum: bool,
) -> Result<LinearSymbol, EncodeError> {
    if data.is_empty() {
        return Err(EncodeError::InvalidPayload);
    }
    let mut digits = Vec::with_capacity(data.len() + 2);
    for &byte in data {
        if !byte.is_ascii_digit() {
            return Err(EncodeError::InvalidPayload);
        }
        digits.push(byte - b'0');
    }
    if checksum {
        let sum: u32 = digits
            .iter()
            .enumerate()
            .map(|(index, &digit)| u32::from(digit) * if index % 2 == 0 { 3 } else { 1 })
            .sum();
        digits.push(((10 - sum % 10) % 10) as u8);
    }
    if digits.len() % 2 != 0 {
        digits.insert(0, 0);
    }

    let mut runs = Vec::new();
    if interleaved {
        runs.extend([1, 1, 1, 1]);
        for pair in digits.as_chunks::<2>().0 {
            let bars = TWO_OF_FIVE[usize::from(pair[0])];
            let spaces = TWO_OF_FIVE[usize::from(pair[1])];
            for (bar, space) in bars.into_iter().zip(spaces) {
                runs.extend([1 + u8::from(bar), 1 + u8::from(space)]);
            }
        }
        runs.extend([2, 1, 1, 1]);
    } else {
        runs.extend([2, 1, 2, 1, 1, 1]);
        for digit in digits {
            for wide in TWO_OF_FIVE[usize::from(digit)] {
                runs.extend([1 + 2 * u8::from(wide), 1]);
            }
        }
        runs.extend([2, 1, 1, 1, 2]);
    }
    Ok(LinearSymbol::from_widths(runs))
}

/// MSI Plessey encodes each bit as one narrow and one wide run.
pub(crate) fn msi(data: &[u8], checksum: bool) -> Result<LinearSymbol, EncodeError> {
    let mut values = Vec::with_capacity(data.len() + 2);
    for &byte in data {
        values.push(match byte {
            b'0'..=b'9' => byte - b'0',
            b'A'..=b'F' => byte - b'A' + 10,
            _ => return Err(EncodeError::InvalidPayload),
        });
    }
    if checksum {
        let sum: usize = values
            .iter()
            .rev()
            .enumerate()
            .map(|(index, &value)| usize::from(value) * (2 + index % 6))
            .sum();
        match (11 - sum % 11) % 11 {
            10 => values.extend([1, 0]),
            digit => values.push(digit as u8),
        }
    }

    let mut runs = Vec::with_capacity(2 + values.len() * 8 + 3);
    runs.extend([2, 1]);
    for value in values {
        for bit in (0..4).rev() {
            let bar = 1 + ((value >> bit) & 1);
            runs.extend([bar, 3 - bar]);
        }
    }
    runs.extend([1, 2, 1]);
    Ok(LinearSymbol::from_widths(runs))
}
