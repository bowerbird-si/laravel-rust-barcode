use crate::{EncodeError, Grid, pdf417_patterns::PATTERNS};

/// Layout, error correction and optional segment metadata for a PDF417 symbol.
///
/// ```
/// use laravel_rust_barcode_core::Pdf417Options;
/// let grid = "PDF417,2,2".parse::<Pdf417Options>()?.encode(b"BOX 47")?;
/// assert!(grid.dimensions().1 > 4);
/// # Ok::<(), laravel_rust_barcode_core::EncodeError>(())
/// ```
#[derive(Clone, Debug)]
pub struct Pdf417Options {
    aspect: f64,
    level: Option<u8>,
    segment: Option<Segment>,
}

impl Default for Pdf417Options {
    fn default() -> Self {
        Self {
            aspect: 2.0,
            level: None,
            segment: None,
        }
    }
}

#[derive(Clone, Debug)]
struct Segment {
    index: u32,
    total: u32,
    file: u16,
    optional: Vec<u16>,
}

impl Pdf417Options {
    /// Parse the PHP type bytes, including legacy 0xFF comma escaping in macro fields.
    pub fn from_type_bytes(value: &[u8]) -> Result<Self, EncodeError> {
        if value.len() > 4096 {
            return Err(EncodeError::InvalidOption);
        }
        let fields: Vec<&[u8]> = value.split(|&byte| byte == b',').take(14).collect();
        if !fields[0].eq_ignore_ascii_case(b"PDF417") {
            return Err(EncodeError::UnsupportedType);
        }
        if fields.len() > 13 {
            return Err(EncodeError::InvalidOption);
        }
        let field = |i| fields.get(i).copied().unwrap_or_default();
        let aspect = if field(1).is_empty() {
            2.0
        } else {
            parse(field(1))?
        };
        if !f64::is_finite(aspect) || aspect <= 0.0 {
            return Err(EncodeError::InvalidOption);
        }
        let level = match field(2) {
            b"" | b"-1" => None,
            [value @ b'0'..=b'8'] => Some(value - b'0'),
            _ => return Err(EncodeError::InvalidOption),
        };
        let segment = if fields.len() > 3 {
            Some(Segment::parse(&fields[3..])?)
        } else {
            None
        };
        Ok(Self {
            aspect,
            level,
            segment,
        })
    }

    /// Encode bytes as PDF417 or Macro PDF417 according to these options.
    pub fn encode(&self, data: impl AsRef<[u8]>) -> Result<Grid, EncodeError> {
        let data = data.as_ref();
        if data.is_empty() || data.len() > 2710 || data == br"\0" {
            return Err(EncodeError::InvalidPayload);
        }
        let mut words = data_words(data);
        let macro_words = self.segment.as_ref().map(Segment::codewords).unwrap_or_default();
        let used = 1 + words.len() + macro_words.len();
        if used > 926 {
            return Err(EncodeError::PayloadTooLong);
        }
        let auto = match used {
            0..=41 => 2,
            42..=161 => 3,
            162..=321 => 4,
            _ => 5,
        };
        let level = self.level.unwrap_or_else(|| {
            (0..=auto)
                .rev()
                .find(|&level| used + correction_words(level) <= 928)
                .unwrap_or(0)
        });
        let ecc_count = correction_words(level);
        let (rows, cols) = layout(used + ecc_count, self.aspect).ok_or(EncodeError::PayloadTooLong)?;
        let capacity = usize::from(rows) * usize::from(cols);
        let data_capacity = capacity - ecc_count;
        let mut codewords = Vec::with_capacity(capacity);
        codewords.push(data_capacity as u16);
        codewords.append(&mut words);
        codewords.resize(data_capacity - macro_words.len(), 900);
        codewords.extend(macro_words);
        codewords.resize(capacity, 0);
        generate_ecc(&mut codewords, ecc_count);
        let width = symbol_width(cols);
        let bits = render_rows(&codewords, rows, cols, level);
        Grid::from_modules(width as u16 + 4, u16::from(rows) * 4 + 4, |x, y| {
            let x = usize::from(x);
            let y = usize::from(y);
            x >= 2
                && x < width + 2
                && y >= 2
                && y < usize::from(rows) * 4 + 2
                && bits[(y - 2) / 4 * width + x - 2]
        })
        .map_err(|_| EncodeError::InvalidPayload)
    }
}

impl std::str::FromStr for Pdf417Options {
    type Err = EncodeError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::from_type_bytes(value.as_bytes())
    }
}

fn parse<T: std::str::FromStr>(bytes: &[u8]) -> Result<T, EncodeError> {
    std::str::from_utf8(bytes)
        .ok()
        .and_then(|text| text.parse().ok())
        .ok_or(EncodeError::InvalidOption)
}

fn layout(required: usize, aspect: f64) -> Option<(u8, u8)> {
    (1u8..=30)
        .filter_map(|col| {
            let row = required.div_ceil(usize::from(col)).max(3);
            (row <= 90 && row * usize::from(col) <= 928).then_some((row as u8, col))
        })
        .min_by(|&(ar, ac), &(br, bc)| {
            let error = |row, col| {
                (symbol_width(col) as f64 / (4.0 * f64::from(row)) / aspect)
                    .ln()
                    .abs()
            };
            error(ar, ac).total_cmp(&error(br, bc))
        })
}

fn symbol_width(cols: u8) -> usize {
    69 + 17 * usize::from(cols)
}

fn render_rows(codewords: &[u16], rows: u8, cols: u8, level: u8) -> Vec<bool> {
    let mut bits = Vec::with_capacity(symbol_width(cols) * usize::from(rows));
    let mut append = |pattern: u32, length| {
        bits.extend((0..length).rev().map(|bit| pattern & (1 << bit) != 0));
    };
    let row_count = usize::from(rows);
    let col_count = usize::from(cols);
    let row_value = (row_count - 1) / 3;
    let col_value = col_count - 1;
    let level_value = usize::from(level) * 3 + (row_count - 1) % 3;
    for (row, words) in codewords.chunks_exact(col_count).enumerate() {
        let cluster = row % 3;
        let base = row / 3 * 30;
        let left = [row_value, level_value, col_value][cluster] + base;
        let right = [col_value, row_value, level_value][cluster] + base;
        append(0x1fea8, 17);
        for word in [left]
            .into_iter()
            .chain(words.iter().map(|&word| usize::from(word)))
            .chain([right])
        {
            append(0x10000 | u32::from(PATTERNS[cluster * 929 + word]), 17);
        }
        append(0x3fa29, 18);
    }
    bits
}

fn correction_words(level: u8) -> usize {
    1 << (level + 1)
}

fn generate_ecc(words: &mut [u16], count: usize) {
    // The generator has consecutive roots 3^1 through 3^count in GF(929).
    let mut generator = vec![0u32; count + 1];
    generator[0] = 1;
    let mut root = 1;
    for degree in 1..=count {
        root = root * 3 % 929;
        for i in (1..=degree).rev() {
            generator[i] = (generator[i] + 929 - generator[i - 1] * root % 929) % 929;
        }
    }
    let data_len = words.len() - count;
    let mut remainder: Vec<u32> = words.iter().map(|&word| u32::from(word)).collect();
    for index in 0..data_len {
        let multiplier = remainder[index];
        for (offset, &coefficient) in generator.iter().enumerate().skip(1) {
            remainder[index + offset] =
                (remainder[index + offset] + 929 - multiplier * coefficient % 929) % 929;
        }
    }
    for (word, rem) in words[data_len..].iter_mut().zip(&remainder[data_len..]) {
        *word = ((929 - rem) % 929) as u16;
    }
}

fn data_words(data: &[u8]) -> Vec<u16> {
    if data.len() >= 13 && data.iter().all(u8::is_ascii_digit) {
        let mut words = vec![902];
        for chunk in data.chunks(44) {
            let digits = [1]
                .into_iter()
                .chain(chunk.iter().map(|byte| byte - b'0'))
                .collect();
            words.extend(decimal_to_base_900(digits));
        }
        return words;
    }
    let (chunks, rest) = data.as_chunks::<6>();
    let byte_words =
        chunks.len() * 5 + rest.len() + usize::from(!chunks.is_empty()) + usize::from(!rest.is_empty());
    if let Some(words) = text_words(data)
        && words.len() <= byte_words
    {
        return words;
    }
    let mut words = Vec::with_capacity(data.len() + 2);
    // 924 handles complete groups. 901 handles the remaining one to five bytes.
    if !chunks.is_empty() {
        words.push(924);
        for chunk in chunks {
            let mut value = chunk
                .iter()
                .fold(0u64, |value, &byte| (value << 8) | u64::from(byte));
            let mut group = [0; 5];
            for word in group.iter_mut().rev() {
                *word = (value % 900) as u16;
                value /= 900;
            }
            words.extend(group);
        }
    }
    if !rest.is_empty() {
        words.push(901);
        words.extend(rest.iter().map(|&byte| u16::from(byte)));
    }
    words
}

fn decimal_to_base_900(mut digits: Vec<u8>) -> Vec<u16> {
    let mut words = Vec::new();
    let mut start = 0;
    while start < digits.len() {
        let mut remainder = 0;
        for digit in &mut digits[start..] {
            let next = remainder * 10 + u16::from(*digit);
            *digit = (next / 900) as u8;
            remainder = next % 900;
        }
        words.push(remainder);
        while digits.get(start) == Some(&0) {
            start += 1;
        }
    }
    words.reverse();
    words
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TextMode {
    Upper,
    Lower,
    Mixed,
}

fn text_words(data: &[u8]) -> Option<Vec<u16>> {
    const MIXED: &[u8] = b"0123456789&\r\t,:#-.$/+%*=^";
    const PUNCT: &[u8] = b";<>@[\\]_`~!\r\t,:\n-.$/\"|*()?{}'";
    let mut mode = TextMode::Upper;
    let mut values = Vec::with_capacity(data.len() * 2);
    for &byte in data {
        if byte == b' ' {
            values.push(26);
        } else if byte.is_ascii_uppercase() {
            match mode {
                TextMode::Upper => {}
                TextMode::Lower => {
                    values.push(27);
                    values.push(byte - b'A');
                    continue;
                }
                TextMode::Mixed => values.push(28),
            }
            mode = TextMode::Upper;
            values.push(byte - b'A');
        } else if byte.is_ascii_lowercase() {
            if mode != TextMode::Lower {
                values.push(27);
            }
            mode = TextMode::Lower;
            values.push(byte - b'a');
        } else if let Some(index) = MIXED.iter().position(|&candidate| candidate == byte) {
            if mode != TextMode::Mixed {
                values.push(28);
            }
            mode = TextMode::Mixed;
            values.push(index as u8);
        } else {
            let index = PUNCT.iter().position(|&candidate| candidate == byte)?;
            values.extend([29, index as u8]);
        }
    }
    if values.len() % 2 != 0 {
        values.push(29);
    }
    Some(
        values
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&[a, b]| 30 * u16::from(a) + u16::from(b))
            .collect(),
    )
}

impl Segment {
    fn parse(fields: &[&[u8]]) -> Result<Self, EncodeError> {
        let field = |i| fields.get(i).copied().unwrap_or_default();
        let total: u32 = decimal(field(0), 5)?;
        let index: u32 = decimal(field(1), 5)?;
        if total == 0 || total > 99_999 || index >= total {
            return Err(EncodeError::InvalidOption);
        }
        let id = field(2);
        let file: u16 = decimal(id, 3)?;
        if file >= 900 {
            return Err(EncodeError::InvalidOption);
        }

        let mut optional = Vec::new();
        for index in 0..7 {
            let value = field(index + 3);
            if value.is_empty() {
                continue;
            }
            optional.extend([923, index as u16]);
            if matches!(index, 0 | 3 | 4) {
                if value.len() > 255 {
                    return Err(EncodeError::InvalidOption);
                }
                let text: Vec<u8> = value
                    .iter()
                    .map(|&byte| if byte == 0xff { b',' } else { byte })
                    .collect();
                if !text.iter().all(|byte| matches!(byte, b' '..=b'~')) {
                    return Err(EncodeError::InvalidOption);
                }
                let words = text_words(&text).ok_or(EncodeError::InvalidOption)?;
                optional.extend(words);
            } else {
                let max_digits = match index {
                    1 => 5,
                    2 => 10,
                    _ => 18,
                };
                let number: u64 = decimal(value, max_digits)?;
                if index == 1 && number != u64::from(total) {
                    return Err(EncodeError::InvalidOption);
                }
                let width = match index {
                    1 | 6 => 5,
                    2 => 10,
                    _ => 1,
                };
                optional.extend(numeric_words(number, width));
            }
        }
        Ok(Self {
            index,
            total,
            file,
            optional,
        })
    }

    fn codewords(&self) -> Vec<u16> {
        let mut words = vec![928];
        words.extend(numeric_words(u64::from(self.index), 5));
        words.push(self.file);
        words.extend_from_slice(&self.optional);
        if self.index + 1 == self.total {
            words.push(922);
        }
        words
    }
}

fn decimal<T: std::str::FromStr>(bytes: &[u8], max: usize) -> Result<T, EncodeError> {
    if bytes.is_empty() || bytes.len() > max || !bytes.iter().all(u8::is_ascii_digit) {
        return Err(EncodeError::InvalidOption);
    }
    parse(bytes)
}

fn numeric_words(value: u64, width: u32) -> Vec<u16> {
    let mut number = u128::from(value);
    let mut prefix = 10_u128.pow(width);
    while number >= prefix {
        prefix *= 10;
    }
    number += prefix;
    let mut digits = Vec::new();
    while number != 0 {
        digits.push((number % 900) as u16);
        number /= 900;
    }
    digits.reverse();
    digits
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::iter;

    #[test]
    fn checksum_uses_decimal_compaction_across_signed_32_bit_boundary() -> Result<(), EncodeError> {
        for checksum in [2_147_483_647_u64, 2_147_483_648, 999_999_999_999_999_999] {
            let checksum_text = checksum.to_string();
            let fields: [&[u8]; 10] = [
                b"1",
                b"0",
                b"001",
                b"",
                b"",
                b"",
                b"",
                b"",
                b"",
                checksum_text.as_bytes(),
            ];
            let segment = Segment::parse(&fields)?;
            let mut checksum_words = segment.optional.iter();
            assert!(checksum_words.by_ref().take(2).copied().eq([923, 6]));
            let decimal_with_prefix = checksum_words.fold(0_u128, |n, &word| n * 900 + u128::from(word));
            assert!(
                decimal_with_prefix
                    .to_string()
                    .chars()
                    .eq(iter::once('1').chain(checksum_text.chars()))
            );
        }
        Ok(())
    }
}
