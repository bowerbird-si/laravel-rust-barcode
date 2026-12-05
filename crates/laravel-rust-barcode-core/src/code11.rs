use crate::{EncodeError, LinearSymbol};

// Interdec Code 11 encodation. Bit 4 marks the first run; set bits are wide.
const PATTERNS: [u8; 12] = [
    0b00001, 0b10001, 0b01001, 0b11000, 0b00101, 0b10100, 0b01100, 0b00011, 0b10010, 0b10000, 0b00100,
    0b00110,
];
const GUARD: u8 = 11;

fn check(values: &[u8], cycle: usize) -> u8 {
    (values
        .iter()
        .rev()
        .enumerate()
        .map(|(index, &value)| usize::from(value) * (1 + index % cycle))
        .sum::<usize>()
        % 11) as u8
}

pub(crate) fn encode(data: &[u8]) -> Result<LinearSymbol, EncodeError> {
    let mut values = Vec::with_capacity(data.len() + 2);
    for &byte in data {
        values.push(match byte {
            b'0'..=b'9' => byte - b'0',
            b'-' => 10,
            _ => return Err(EncodeError::InvalidPayload),
        });
    }
    values.push(check(&values, 10));
    if data.len() >= 11 {
        values.push(check(&values, 9));
    }

    let mut widths = Vec::with_capacity((values.len() + 2) * 6);
    for value in [GUARD].into_iter().chain(values).chain([GUARD]) {
        let pattern = PATTERNS[usize::from(value)];
        widths.extend((0..5).rev().map(|bit| 1 + u8::from(pattern & (1 << bit) != 0)));
        widths.push(1);
    }
    Ok(LinearSymbol::from_widths(widths))
}
