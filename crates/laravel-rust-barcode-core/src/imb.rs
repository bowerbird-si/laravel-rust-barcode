use crate::{EncodeError, LinearSymbol, postal::tracks};

// USPS-B-3200 Rev H, table 22. For each bar, (descender character and bit,
// ascender character and bit), using zero-based indices for characters A–J.
const BAR_MAP: [((usize, u8), (usize, u8)); 65] = [
    ((7, 2), (4, 3)),
    ((1, 10), (0, 0)),
    ((9, 12), (2, 8)),
    ((5, 5), (6, 11)),
    ((8, 9), (3, 1)),
    ((0, 1), (5, 12)),
    ((2, 5), (1, 8)),
    ((4, 4), (9, 11)),
    ((6, 3), (8, 10)),
    ((3, 9), (7, 6)),
    ((5, 11), (1, 4)),
    ((8, 5), (2, 12)),
    ((9, 10), (0, 2)),
    ((7, 1), (6, 7)),
    ((3, 6), (4, 9)),
    ((0, 3), (8, 6)),
    ((6, 4), (2, 7)),
    ((1, 1), (9, 9)),
    ((7, 10), (5, 2)),
    ((4, 0), (3, 8)),
    ((6, 2), (0, 4)),
    ((8, 11), (1, 0)),
    ((9, 8), (3, 12)),
    ((2, 6), (7, 7)),
    ((5, 1), (4, 10)),
    ((1, 12), (6, 9)),
    ((7, 3), (8, 0)),
    ((5, 8), (9, 7)),
    ((4, 6), (2, 10)),
    ((3, 4), (0, 5)),
    ((8, 4), (5, 7)),
    ((7, 11), (1, 9)),
    ((6, 0), (9, 6)),
    ((0, 6), (4, 8)),
    ((2, 1), (3, 2)),
    ((5, 9), (8, 12)),
    ((4, 11), (6, 1)),
    ((9, 5), (7, 4)),
    ((3, 3), (1, 2)),
    ((0, 7), (2, 0)),
    ((1, 3), (4, 1)),
    ((6, 10), (3, 5)),
    ((8, 7), (9, 4)),
    ((2, 11), (5, 6)),
    ((0, 8), (7, 12)),
    ((4, 2), (8, 1)),
    ((5, 10), (3, 0)),
    ((9, 3), (0, 9)),
    ((6, 5), (2, 4)),
    ((7, 8), (1, 7)),
    ((5, 0), (4, 5)),
    ((2, 3), (0, 10)),
    ((6, 12), (9, 2)),
    ((3, 11), (1, 6)),
    ((8, 8), (7, 9)),
    ((5, 4), (0, 11)),
    ((1, 5), (2, 2)),
    ((9, 1), (4, 12)),
    ((8, 3), (6, 6)),
    ((7, 0), (3, 7)),
    ((4, 7), (7, 5)),
    ((0, 12), (1, 11)),
    ((2, 9), (9, 0)),
    ((6, 8), (5, 3)),
    ((3, 10), (8, 2)),
];

const MASK: u16 = (1 << 13) - 1;
const FIVE_OF_THIRTEEN: [u16; 1287] = bit_patterns::<1287>(5);
const TWO_OF_THIRTEEN: [u16; 78] = bit_patterns::<78>(2);

const fn bit_patterns<const N: usize>(weight: u32) -> [u16; N] {
    let mut result = [0; N];
    let mut high = N;
    let mut low = 0;
    let mut pattern = 0u16;
    while pattern <= MASK {
        if pattern.count_ones() == weight {
            let reversed = pattern.reverse_bits() >> 3;
            if pattern < reversed {
                result[low] = pattern;
                result[low + 1] = reversed;
                low += 2;
            } else if pattern == reversed {
                high -= 1;
                result[high] = pattern;
            }
        }
        pattern += 1;
    }
    result
}

pub(crate) fn encode(data: &[u8]) -> Result<LinearSymbol, EncodeError> {
    let (tracking, route) = match data.iter().position(|&byte| byte == b'-') {
        Some(separator) => (&data[..separator], &data[separator + 1..]),
        None => (data, &[][..]),
    };
    if tracking.len() != 20
        || !tracking.iter().all(u8::is_ascii_digit)
        || tracking[1] > b'4'
        || !route.iter().all(u8::is_ascii_digit)
    {
        return Err(EncodeError::InvalidPayload);
    }
    let offset = match route.len() {
        0 => 0,
        5 => 1,
        9 => 100_001,
        11 => 1_000_100_001,
        _ => return Err(EncodeError::InvalidPayload),
    };
    let digit = |byte| u128::from(byte - b'0');
    let route = route.iter().fold(0, |value, &byte| value * 10 + digit(byte)) + offset;
    let barcode = (
        (route * 10 + digit(tracking[0])) * 5 + digit(tracking[1]),
        &tracking[2..],
    );
    let value = barcode
        .1
        .iter()
        .fold(barcode.0, |value, &byte| value * 10 + digit(byte));
    let fcs = crc11(value);
    let mut remaining = value;
    let mut codewords = [0usize; 10];
    codewords[9] = (2 * (remaining % 636)) as usize;
    remaining /= 636;
    for codeword in codewords[1..9].iter_mut().rev() {
        *codeword = (remaining % 1365) as usize;
        remaining /= 1365;
    }
    codewords[0] = remaining as usize + if fcs & 1024 != 0 { 659 } else { 0 };

    let mut chars = [0; 10];
    for (index, word) in codewords.into_iter().enumerate() {
        let pattern = if word < FIVE_OF_THIRTEEN.len() {
            FIVE_OF_THIRTEEN.get(word)
        } else {
            TWO_OF_THIRTEEN.get(word - FIVE_OF_THIRTEEN.len())
        }
        .copied()
        .ok_or(EncodeError::InvalidPayload)?;
        chars[index] = if fcs & (1 << index) != 0 {
            pattern ^ MASK
        } else {
            pattern
        };
    }
    let bars = BAR_MAP
        .into_iter()
        .map(|((di, db), (ai, ab))| {
            let descender = u8::from(chars[di] & (1 << db) != 0);
            let ascender = u8::from(chars[ai] & (1 << ab) != 0);
            (1 - ascender, 1 + ascender + descender)
        })
        .collect();
    Ok(tracks(bars, 3, false))
}

fn crc11(value: u128) -> u16 {
    let mut crc = 0x7ff;
    for bit in (0..102).rev() {
        let feedback = ((value >> bit) as u16 ^ (crc >> 10)) & 1;
        crc = (crc << 1) & 0x7ff;
        if feedback != 0 {
            crc ^= 0x735;
        }
    }
    crc
}
