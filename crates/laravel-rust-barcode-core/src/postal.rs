use crate::{EncodeError, LinearSymbol};

// USPS Publication 25. Set bits are the two tall bars of a POSTNET digit.
const POSTNET: [u8; 10] = [24, 3, 5, 6, 9, 10, 12, 17, 18, 20];
// Royal Mail's six combinations of two ascenders or descenders.
const TWO_OF_FOUR: [u8; 6] = [3, 5, 6, 9, 10, 12];

pub(crate) fn postnet(data: &[u8], planet: bool) -> Result<LinearSymbol, EncodeError> {
    let mut digits = Vec::with_capacity(data.len() + 1);
    let mut sum = 0usize;
    for &byte in data {
        match byte {
            b' ' | b'-' => {}
            b'0'..=b'9' => {
                let digit = usize::from(byte - b'0');
                digits.push(digit);
                sum += digit;
            }
            _ => return Err(EncodeError::InvalidPayload),
        }
    }
    digits.push((10 - sum % 10) % 10);
    let mut bars = Vec::with_capacity(digits.len() * 5 + 2);
    bars.push((0, 2));
    for digit in digits {
        for bit in (0..5).rev() {
            let tall = (POSTNET[digit] & (1 << bit) != 0) != planet;
            bars.push(if tall { (0, 2) } else { (1, 1) });
        }
    }
    bars.push((0, 2));
    Ok(tracks(bars, 2, false))
}

pub(crate) fn royal_mail(data: &[u8], kix: bool) -> Result<LinearSymbol, EncodeError> {
    let mut bars = Vec::with_capacity(data.len() * 4 + 6);
    let mut row_sum = 0;
    let mut column_sum = 0;
    if !kix {
        bars.push((0, 2));
    }
    for &byte in data {
        let value = match byte.to_ascii_uppercase() {
            digit @ b'0'..=b'9' => usize::from(digit - b'0'),
            letter @ b'A'..=b'Z' => usize::from(letter - b'A') + 10,
            _ => return Err(EncodeError::InvalidPayload),
        };
        let row = value / 6;
        let column = value % 6;
        row_sum += row + 1;
        column_sum += column + 1;
        royal_character(&mut bars, row, column);
    }
    if !kix {
        royal_character(&mut bars, (row_sum + 5) % 6, (column_sum + 5) % 6);
        bars.push((0, 3));
    }
    Ok(tracks(bars, 3, kix))
}

fn royal_character(bars: &mut Vec<(u8, u8)>, row: usize, column: usize) {
    for bit in (0..4).rev() {
        let ascender = u8::from(TWO_OF_FOUR[row] & (1 << bit) != 0);
        let descender = u8::from(TWO_OF_FOUR[column] & (1 << bit) != 0);
        bars.push((1 - ascender, 1 + ascender + descender));
    }
}

pub(crate) fn tracks(bars: Vec<(u8, u8)>, extent: u8, trailing_space: bool) -> LinearSymbol {
    let mut widths = vec![1; bars.len() * 2];
    if !trailing_space {
        widths.pop();
    }
    let mut symbol = LinearSymbol::from_widths(widths);
    symbol.extent = extent;
    symbol.tracks = bars;
    symbol
}
