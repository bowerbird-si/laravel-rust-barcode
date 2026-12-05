use crate::{EncodeError, Linear, LinearSymbol};

// ISO/IEC 15417, Table 1, expressed as alternating bar and space widths.
const PATTERNS: [&[u8; 6]; 106] = [
    b"212222", b"222122", b"222221", b"121223", b"121322", b"131222", b"122213", b"122312", b"132212",
    b"221213", b"221312", b"231212", b"112232", b"122132", b"122231", b"113222", b"123122", b"123221",
    b"223211", b"221132", b"221231", b"213212", b"223112", b"312131", b"311222", b"321122", b"321221",
    b"312212", b"322112", b"322211", b"212123", b"212321", b"232121", b"111323", b"131123", b"131321",
    b"112313", b"132113", b"132311", b"211313", b"231113", b"231311", b"112133", b"112331", b"132131",
    b"113123", b"113321", b"133121", b"313121", b"211331", b"231131", b"213113", b"213311", b"213131",
    b"311123", b"311321", b"331121", b"312113", b"312311", b"332111", b"314111", b"221411", b"431111",
    b"111224", b"111422", b"121124", b"121421", b"141122", b"141221", b"112214", b"112412", b"122114",
    b"122411", b"142112", b"142211", b"241211", b"221114", b"413111", b"241112", b"134111", b"111242",
    b"121142", b"121241", b"114212", b"124112", b"124211", b"411212", b"421112", b"421211", b"212141",
    b"214121", b"412121", b"111143", b"111341", b"131141", b"114113", b"114311", b"411113", b"411311",
    b"113141", b"114131", b"311141", b"411131", b"211412", b"211214", b"211232",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Set {
    A,
    B,
    C,
}

impl Set {
    fn start(self) -> u8 {
        match self {
            Self::A => 103,
            Self::B => 104,
            Self::C => 105,
        }
    }

    fn latch(self) -> u8 {
        match self {
            Self::A => 101,
            Self::B => 100,
            Self::C => 99,
        }
    }

    fn single(self, byte: u8) -> Result<u8, EncodeError> {
        match (self, byte) {
            (Self::A | Self::B, 0xf1) => Ok(102),
            (Self::A | Self::B, 0xf2) => Ok(97),
            (Self::A | Self::B, 0xf3) => Ok(96),
            (Self::A | Self::B, 0xf4) => Ok(self.latch()),
            (Self::A, 0..=31) => Ok(byte + 64),
            (Self::A, 32..=95) | (Self::B, 32..=127) => Ok(byte - 32),
            _ => Err(EncodeError::InvalidPayload),
        }
    }
}

pub(crate) fn encode(kind: Linear, data: &[u8]) -> Result<LinearSymbol, EncodeError> {
    let codewords = match kind {
        Linear::Code128 => automatic(data)?,
        Linear::Code128A => fixed(Set::A, data)?,
        Linear::Code128B => fixed(Set::B, data)?,
        Linear::Code128C => fixed(Set::C, data)?,
        Linear::Gs1128 => gs1(data)?,
        _ => return Err(EncodeError::UnsupportedType),
    };
    Ok(make_symbol(codewords))
}

fn fixed(set: Set, data: &[u8]) -> Result<Vec<u8>, EncodeError> {
    let mut codes = vec![set.start()];
    if set == Set::C {
        let data = if let Some(data) = data.strip_prefix(&[0xf1]) {
            codes.push(102);
            data
        } else {
            data
        };
        let (pairs, leftover) = data.as_chunks::<2>();
        if !leftover.is_empty() || !data.iter().all(u8::is_ascii_digit) {
            return Err(EncodeError::InvalidPayload);
        }
        codes.extend(pairs.iter().map(digit_pair));
    } else {
        for &byte in data {
            codes.push(set.single(byte)?);
        }
    }
    Ok(codes)
}

fn digit_pair([first, second]: &[u8; 2]) -> u8 {
    (first - b'0') * 10 + (second - b'0')
}

fn runs(mut data: &[u8]) -> Vec<(Set, &[u8])> {
    let mut runs = Vec::new();
    while !data.is_empty() {
        let digits = data.iter().take_while(|byte| byte.is_ascii_digit()).count();
        let (set, length) = if digits >= 4 {
            (Set::C, digits - digits % 2)
        } else if data[0] < 32 {
            (Set::A, data.iter().take_while(|&&byte| byte < 32).count())
        } else {
            let mut end = digits.max(1);
            while end < data.len() && data[end] >= 32 {
                if data[end..]
                    .get(..4)
                    .is_some_and(|run| run.iter().all(u8::is_ascii_digit))
                {
                    break;
                }
                end += 1;
            }
            (Set::B, end)
        };
        let (run, rest) = data.split_at(length);
        runs.push((set, run));
        data = rest;
    }
    runs
}

fn automatic(data: &[u8]) -> Result<Vec<u8>, EncodeError> {
    let mut runs = runs(data);
    let mut leading_fnc = None;
    if let [(Set::B, [byte @ 0xf1..=0xf4]), _, ..] = runs.as_slice() {
        leading_fnc = Some(*byte);
        runs.remove(0);
    }
    let mut active = runs.first().map_or(Set::B, |(set, _)| *set);
    if active == Set::C && leading_fnc.is_some_and(|byte| byte != 0xf1) {
        active = Set::B;
    }
    let mut codewords = vec![active.start()];
    if let Some(byte) = leading_fnc {
        codewords.push(if active == Set::C {
            102
        } else {
            active.single(byte)?
        });
    }
    for (set, bytes) in runs {
        if active != set {
            if active != Set::C && set != Set::C && bytes.len() == 1 {
                codewords.push(98);
            } else {
                codewords.push(set.latch());
                active = set;
            }
        }
        if set == Set::C {
            codewords.extend(bytes.as_chunks::<2>().0.iter().map(digit_pair));
        } else {
            for &byte in bytes {
                codewords.push(set.single(byte)?);
            }
        }
    }
    Ok(codewords)
}

fn gs1(mut data: &[u8]) -> Result<Vec<u8>, EncodeError> {
    let mut codewords = vec![Set::C.start(), 102];
    let mut active = Set::C;
    if data.is_empty() {
        return Err(EncodeError::InvalidPayload);
    }
    while !data.is_empty() {
        let open = data.strip_prefix(b"(").ok_or(EncodeError::InvalidPayload)?;
        let end = open
            .iter()
            .position(|&byte| byte == b')')
            .ok_or(EncodeError::InvalidPayload)?;
        let (identifier, rest) = open.split_at(end);
        let rest = &rest[1..];
        let value_end = rest.iter().position(|&byte| byte == b'(').unwrap_or(rest.len());
        let (value, next) = rest.split_at(value_end);
        let (min, max) = gs1_length(identifier).ok_or(EncodeError::InvalidPayload)?;
        if !(min..=max).contains(&value.len()) || value.contains(&b')') {
            return Err(EncodeError::InvalidPayload);
        }
        let field: Vec<u8> = identifier.iter().chain(value).copied().collect();
        for pair in field.chunks(2) {
            if let [a, b] = pair
                && a.is_ascii_digit()
                && b.is_ascii_digit()
            {
                latch(&mut codewords, &mut active, Set::C);
                codewords.push(digit_pair(&[*a, *b]));
            } else {
                for &byte in pair {
                    let set = if byte < 32 { Set::A } else { Set::B };
                    latch(&mut codewords, &mut active, set);
                    codewords.push(set.single(byte)?);
                }
            }
        }
        if min != max && !next.is_empty() {
            codewords.push(102);
        }
        data = next;
    }
    Ok(codewords)
}

fn latch(codes: &mut Vec<u8>, active: &mut Set, desired: Set) {
    if *active != desired {
        codes.push(desired.latch());
        *active = desired;
    }
}

fn make_symbol(mut codes: Vec<u8>) -> LinearSymbol {
    let checksum: usize = codes
        .iter()
        .enumerate()
        .map(|(index, &code)| index.max(1) * usize::from(code))
        .sum();
    codes.push((checksum % 103) as u8);
    let mut widths = Vec::with_capacity(codes.len() * 6 + 11);
    for code in codes {
        widths.extend(PATTERNS[usize::from(code)].iter().map(|width| width - b'0'));
    }
    widths.extend([2, 3, 3, 1, 1, 1, 2]);
    // The string renderers preserve the oracle's two final zero-width rectangles.
    widths.extend([0, 0, 0, 0]);
    LinearSymbol::from_widths(widths)
}

// Length rules observed through the public encoder, as recorded in design/gs1-ai-registry.md.
fn gs1_length(identifier: &[u8]) -> Option<(usize, usize)> {
    Some(match identifier {
        b"00" | b"8006" | b"8017" | b"8018" | b"8026" => (18, 18),
        b"01" | b"02" | b"8001" => (14, 14),
        b"10" | b"21" | b"22" | b"243" | b"254" | b"420" | b"4318" | b"7020" | b"7021" | b"7022" | b"710"
        | b"711" | b"712" | b"713" | b"714" | b"7240" | b"8002" | b"8012" => (1, 20),
        b"11" | b"12" | b"13" | b"15" | b"16" | b"17" | b"4326" | b"7006" | b"8005" => (6, 6),
        b"20" | b"4307" | b"4317" => (2, 2),
        b"235" => (1, 28),
        b"240" | b"241" | b"250" | b"251" | b"400" | b"401" | b"403" | b"4308" | b"4319" | b"7002"
        | b"7023" | b"8004" | b"8010" | b"8013" | b"90" => (1, 30),
        b"242" => (1, 6),
        b"253" => (14, 30),
        b"255" => (14, 25),
        b"30" | b"37" => (1, 8),
        b"402" => (17, 17),
        b"410" | b"411" | b"412" | b"413" | b"414" | b"415" | b"416" | b"417" | b"7001" => (13, 13),
        b"421" => (4, 12),
        b"422" | b"424" | b"425" | b"426" => (3, 3),
        b"423" => (3, 15),
        b"427" | b"7008" => (1, 3),
        b"4300" | b"4301" | b"4310" | b"4311" | b"4320" => (1, 35),
        b"4302" | b"4303" | b"4304" | b"4305" | b"4306" | b"4312" | b"4313" | b"4314" | b"4315" | b"4316"
        | b"8110" | b"8112" | b"8200" => (1, 70),
        b"4321" | b"4322" | b"4323" => (1, 1),
        b"4324" | b"4325" | b"7003" => (10, 10),
        b"7004" => (1, 4),
        b"7005" | b"8011" => (1, 12),
        b"7007" => (6, 12),
        b"7009" | b"8019" => (1, 10),
        b"7010" => (1, 2),
        b"7040" | b"8111" => (4, 4),
        b"8003" => (15, 30),
        b"8007" => (1, 34),
        b"8008" => (8, 12),
        b"8009" => (1, 50),
        b"8020" => (1, 25),
        b"91" | b"92" | b"93" | b"94" | b"95" | b"96" | b"97" | b"98" | b"99" => (1, 90),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rxing::{
        DecodeHints,
        common::BitArray,
        oned::{Code128Reader, OneDReader},
    };

    #[test]
    fn consecutive_control_bytes_decode_without_loss() {
        let data = b"AB\x03\x04\x04B";
        let symbol = encode(Linear::Code128, data).unwrap();
        let quiet_zone = 12;
        let mut row = BitArray::with_size(symbol.width as usize + 2 * quiet_zone);
        let mut x = quiet_zone;
        for (index, &width) in symbol.widths.iter().enumerate() {
            if index % 2 == 0 {
                for pixel in x..x + usize::from(width) {
                    row.set(pixel);
                }
            }
            x += usize::from(width);
        }
        let decoded = Code128Reader
            .decode_row(0, &row, &DecodeHints::default())
            .unwrap();
        assert_eq!(decoded.getText().as_bytes(), data);
    }
}
