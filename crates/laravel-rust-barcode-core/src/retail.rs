use crate::{EncodeError, Linear, LinearSymbol};

// ISO/IEC 15420 number set A. B reverses the inverted pattern; C inverts A.
const DIGITS: [u8; 10] = [13, 25, 19, 61, 35, 49, 47, 59, 55, 11];
const EAN13_PARITY: [u8; 10] = [0, 11, 13, 14, 19, 25, 28, 21, 22, 26];
const UPCE_PARITY: [u8; 10] = [56, 52, 50, 49, 44, 38, 35, 42, 41, 37];
const EAN5_PARITY: [u8; 10] = [24, 20, 18, 17, 12, 6, 3, 10, 9, 5];

pub(crate) fn encode(kind: Linear, data: &[u8]) -> Result<LinearSymbol, EncodeError> {
    let count = match kind {
        Linear::Ean2 => 2,
        Linear::Ean5 => 5,
        Linear::Ean8 => 8,
        Linear::Ean13 => 13,
        Linear::UpcA => 12,
        Linear::UpcE => 6,
        _ => return Err(EncodeError::UnsupportedType),
    };
    if data.is_empty() || data.len() > count || !data.iter().all(u8::is_ascii_digit) {
        return Err(EncodeError::InvalidPayload);
    }
    let add_on = matches!(kind, Linear::Ean2 | Linear::Ean5);
    let supplied_check = !add_on && kind != Linear::UpcE && data.len() == count;
    let size = count - usize::from(!add_on && kind != Linear::UpcE && !supplied_check);
    let mut digits = vec![0; size - data.len()];
    digits.extend(data.iter().map(|byte| byte - b'0'));

    if add_on {
        return Ok(supplement(&digits));
    }
    if kind == Linear::UpcE {
        return Ok(upce(&digits));
    }
    if supplied_check {
        let supplied = digits.pop().ok_or(EncodeError::InvalidPayload)?;
        let expected = check_digit(&digits);
        if supplied != expected {
            return Err(EncodeError::WrongCheckDigit { expected, supplied });
        }
    }
    digits.push(check_digit(&digits));
    let mut pattern = Pattern::default();
    pattern.push(0b101, 3, 11);
    match kind {
        Linear::Ean8 => pattern.left(&digits[..4], 0),
        Linear::Ean13 => pattern.left(&digits[1..7], EAN13_PARITY[usize::from(digits[0])]),
        _ => pattern.left(&digits[..6], 0),
    }
    pattern.push(0b01010, 5, 11);
    let right = if kind == Linear::Ean8 { 4 } else { digits.len() - 6 };
    for &digit in &digits[right..] {
        pattern.push(DIGITS[usize::from(digit)] ^ 127, 7, 7);
    }
    pattern.push(0b101, 3, 11);
    Ok(pattern.finish(Some((kind, digits))))
}

fn check_digit(digits: &[u8]) -> u8 {
    let sum: u16 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(index, &digit)| u16::from(digit) * if index % 2 == 0 { 3 } else { 1 })
        .sum();
    ((10 - sum % 10) % 10) as u8
}

fn supplement(digits: &[u8]) -> LinearSymbol {
    let parity = if digits.len() == 2 {
        (10 * digits[0] + digits[1]) % 4
    } else {
        let sum = 3 * (digits[0] + digits[2] + digits[4]) + 9 * (digits[1] + digits[3]);
        EAN5_PARITY[usize::from(sum % 10)]
    };
    let mut pattern = Pattern::default();
    pattern.push(0b1011, 4, 1);
    for (index, &digit) in digits.iter().enumerate() {
        if index != 0 {
            pattern.push(0b01, 2, 1);
        }
        let even = parity & (1 << (digits.len() - 1 - index)) != 0;
        pattern.push(left_digit(digit, even), 7, 1);
    }
    pattern.finish(None)
}

fn upce(digits: &[u8]) -> LinearSymbol {
    let [a, b, c, d, e, f] = [digits[0], digits[1], digits[2], digits[3], digits[4], digits[5]];
    let upca = match f {
        0..=2 => [0, a, b, f, 0, 0, 0, 0, c, d, e],
        3 => [0, a, b, c, 0, 0, 0, 0, 0, d, e],
        4 => [0, a, b, c, d, 0, 0, 0, 0, 0, e],
        _ => [0, a, b, c, d, e, 0, 0, 0, 0, f],
    };
    let check = check_digit(&upca);
    let compressed = if upca[3] <= 2 && upca[4..8] == [0; 4] {
        [a, b, upca[8], upca[9], upca[10], upca[3]]
    } else if upca[4..9] == [0; 5] {
        [a, b, c, upca[9], upca[10], 3]
    } else if upca[5..10] == [0; 5] {
        [a, b, c, d, upca[10], 4]
    } else {
        [a, b, c, d, e, f]
    };
    let mut pattern = Pattern::default();
    pattern.push(0b101, 3, 11);
    pattern.left(&compressed, UPCE_PARITY[usize::from(check)]);
    pattern.push(0b010101, 6, 11);
    let label = [0].into_iter().chain(compressed).chain([check]).collect();
    pattern.finish(Some((Linear::UpcE, label)))
}

fn left_digit(digit: u8, even: bool) -> u8 {
    let odd = DIGITS[usize::from(digit)];
    if even {
        (odd ^ 127).reverse_bits() >> 1
    } else {
        odd
    }
}

#[derive(Default)]
struct Pattern {
    widths: Vec<u8>,
    heights: Vec<u8>,
    dark: bool,
}

impl Pattern {
    fn push(&mut self, bits: u8, width: u8, height: u8) {
        for bit in (0..width).rev() {
            let dark = bits & (1 << bit) != 0;
            if dark == self.dark
                && let Some(width) = self.widths.last_mut()
            {
                *width += 1;
            } else {
                self.widths.push(1);
                if dark {
                    self.heights.push(height);
                }
            }
            self.dark = dark;
        }
    }

    fn left(&mut self, digits: &[u8], parity: u8) {
        for (index, &digit) in digits.iter().enumerate() {
            let even = parity & (1 << (digits.len() - 1 - index)) != 0;
            self.push(left_digit(digit, even), 7, 7);
        }
    }

    fn finish(self, retail: Option<(Linear, Vec<u8>)>) -> LinearSymbol {
        let mut symbol = LinearSymbol::from_widths(self.widths);
        if retail.is_some() {
            symbol.bar_heights = self.heights;
        }
        symbol.retail = retail;
        symbol
    }
}
