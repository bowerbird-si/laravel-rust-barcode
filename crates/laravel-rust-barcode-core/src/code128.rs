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
        if !data.iter().all(u8::is_ascii_digit) {
            return Err(EncodeError::InvalidPayload);
        }
        if !leftover.is_empty() {
            return Err(EncodeError::OddCode128Digits);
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
    if !data.starts_with(b"(") {
        return Err(EncodeError::Gs1Parentheses);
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
        if !(2..=4).contains(&identifier.len())
            || !identifier.iter().all(u8::is_ascii_digit)
            || value.contains(&b')')
        {
            return Err(EncodeError::InvalidPayload);
        }
        let Some((min, max, name)) = gs1_length(identifier) else {
            let mut digits = [0; 4];
            digits[..identifier.len()].copy_from_slice(identifier);
            return Err(EncodeError::UnknownGs1 {
                digits,
                length: identifier.len() as u8,
            });
        };
        if !(min..=max).contains(&value.len()) {
            return Err(EncodeError::Gs1Length { name, min, max });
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
fn gs1_length(identifier: &[u8]) -> Option<(usize, usize, &'static str)> {
    Some(match identifier {
        b"00" => (18, 18, "Serial Shipping Container Code (SSCC-18)"),
        b"01" => (14, 14, "Global Trade Item Number (GTIN)"),
        b"02" => (14, 14, "GTIN of Contained Trade Items"),
        b"10" => (1, 20, "Batch or Lot Number"),
        b"11" => (6, 6, "Production Date"),
        b"12" => (6, 6, "Due Date"),
        b"13" => (6, 6, "Packaging Date"),
        b"15" => (6, 6, "Best Before Date"),
        b"16" => (6, 6, "Sell By Date"),
        b"17" => (6, 6, "Expiration Date"),
        b"20" => (2, 2, "Internal Product Variant"),
        b"21" => (1, 20, "Serial Number"),
        b"22" => (1, 20, "Consumer Product Variant"),
        b"235" => (
            1,
            28,
            "Third Party Controlled, Serialised Extension of GTIN (TPX)",
        ),
        b"240" => (1, 30, "Additional Item Identification"),
        b"241" => (1, 30, "Customer Part Number"),
        b"242" => (1, 6, "Made-to-Order Variation Number"),
        b"243" => (1, 20, "Packaging Comnponent Number"),
        b"250" => (1, 30, "Second Serial Number"),
        b"251" => (1, 30, "Reference to Source Entity"),
        b"253" => (14, 30, "Global Document Type Identifier (GDTI)"),
        b"254" => (1, 20, "GLN Extension Component"),
        b"255" => (14, 25, "Global Coupon Number (GCN)"),
        b"30" => (1, 8, "Variable Count of Items (variable measure trade item)"),
        b"37" => (1, 8, "Count of trade items"),
        b"400" => (1, 30, "Customer's Purchase Order Number"),
        b"401" => (1, 30, "Global Identification Number for Consignment (GINC)"),
        b"402" => (17, 17, "Global Shipment Identification Number (GSIN)"),
        b"403" => (1, 30, "Routing Code"),
        b"410" => (13, 13, "Ship To/Deliver To Global Location Number"),
        b"411" => (13, 13, "Bill To/Invoice To Global Location Number"),
        b"412" => (13, 13, "Purchased From Global Location Number"),
        b"413" => (13, 13, "Ship For/Deliver For/Forward To Global Location Number"),
        b"414" => (
            13,
            13,
            "Identification of a Physical Location - Global Location Number",
        ),
        b"415" => (13, 13, "Global Location Number of The Invoicing Party"),
        b"416" => (
            13,
            13,
            "Global Location Number of The Production or Service Location",
        ),
        b"417" => (13, 13, "Party GLN"),
        b"420" => (
            1,
            20,
            "Ship To/Deliver To Postal Code Within a Single Postal Authority",
        ),
        b"421" => (4, 12, "Ship To/Deliver To Postal Code With ISO Country Code"),
        b"422" => (3, 3, "Country of Origin of a Trade Item"),
        b"423" => (3, 15, "Country of Initial Processing"),
        b"424" => (3, 3, "Country of Processing"),
        b"425" => (3, 3, "Country of Disassembly"),
        b"426" => (3, 3, "Country Covering Full Process Chain"),
        b"427" => (1, 3, "Country Subdivision of Origin"),
        b"4300" => (1, 35, "Ship-to / Deliver-to company name"),
        b"4301" => (1, 35, "Ship-to / Deliver-to contact"),
        b"4302" => (1, 70, "Ship-to / Deliver-to address line 1"),
        b"4303" => (1, 70, "Ship-to / Deliver-to address line 2"),
        b"4304" => (1, 70, "Ship-to / Deliver-to suburb"),
        b"4305" => (1, 70, "Ship-to / Deliver-to locality"),
        b"4306" => (1, 70, "Ship-to / Deliver-to region"),
        b"4307" => (2, 2, "Ship-to / Deliver-to country code"),
        b"4308" => (1, 30, "Ship-to / Deliver-to telephone number"),
        b"4310" => (1, 35, "Return-to company name"),
        b"4311" => (1, 35, "Return-to contact"),
        b"4312" => (1, 70, "Return-to address line 1"),
        b"4313" => (1, 70, "Return-to address line 2"),
        b"4314" => (1, 70, "Return-to suburb"),
        b"4315" => (1, 70, "Return-to locality"),
        b"4316" => (1, 70, "Return-to region"),
        b"4317" => (2, 2, "Return-to country code"),
        b"4318" => (1, 20, "Return-to postal code"),
        b"4319" => (1, 30, "Return-to telephone number"),
        b"4320" => (1, 35, "Service code description"),
        b"4321" => (1, 1, "Dangerous goods flag"),
        b"4322" => (1, 1, "Authority to leave"),
        b"4323" => (1, 1, "Signature required flag"),
        b"4324" => (10, 10, "Not before delivery date time"),
        b"4325" => (10, 10, "Not after delivery date time"),
        b"4326" => (6, 6, "Release date"),
        b"7001" => (13, 13, "NATO Stock Number (NSN)"),
        b"7002" => (1, 30, "UN/ECE Meat Carcasses and Cuts Classification"),
        b"7003" => (10, 10, "Expiration Date and Time"),
        b"7004" => (1, 4, "Active Potency"),
        b"7005" => (1, 12, "Catch Area"),
        b"7006" => (6, 6, "First Freeze Date"),
        b"7007" => (6, 12, "Harvest Date"),
        b"7008" => (1, 3, "Species For Fishery Purposes"),
        b"7009" => (1, 10, "Fishing Gear Type"),
        b"7010" => (1, 2, "Production Method"),
        b"7020" => (1, 20, "Refurbishment Lot ID"),
        b"7021" => (1, 20, "Functional Status"),
        b"7022" => (1, 20, "Revision Status"),
        b"7023" => (1, 30, "Global Individual Asset Identifier (GIAI) of an Assembly"),
        b"7040" => (4, 4, "GS1 UIC with Extension 1 and Importer index"),
        b"710" => (
            1,
            20,
            "National Healthcare Reimbursement Number (NHRN) - Germany PZN",
        ),
        b"711" => (
            1,
            20,
            "National Healthcare Reimbursement Number (NHRN) - France CIP",
        ),
        b"712" => (
            1,
            20,
            "National Healthcare Reimbursement Number (NHRN) - Spain CN",
        ),
        b"713" => (
            1,
            20,
            "National Healthcare Reimbursement Number (NHRN) - Brasil DRN",
        ),
        b"714" => (
            1,
            20,
            "National Healthcare Reimbursement Number (NHRN) - Portugal AIM",
        ),
        b"7240" => (1, 20, "Protocol ID"),
        b"8001" => (
            14,
            14,
            "Roll Products - Width/Length/Core Diameter/Direction/Splices",
        ),
        b"8002" => (1, 20, "Cellular Mobile Telphone Identifier"),
        b"8003" => (15, 30, "Global Returnable Asset Identifier (GRAI)"),
        b"8004" => (1, 30, "Global Individual Asset Identifier (GIAI)"),
        b"8005" => (6, 6, "Price per Unit of Measure"),
        b"8006" => (18, 18, "Identification of an Individual Trade Item Piece"),
        b"8007" => (1, 34, "International Bank Account Number (IBAN)"),
        b"8008" => (8, 12, "Date and Time of Production"),
        b"8009" => (1, 50, "Optically Readable Sensor Indicator"),
        b"8010" => (1, 30, "Component/Part Identifier (CPID)"),
        b"8011" => (1, 12, "Component/Part Identifier Serial Number (CPID Serial)"),
        b"8012" => (1, 20, "Software Version"),
        b"8013" => (1, 30, "Global Model Number (GMN)"),
        b"8017" => (
            18,
            18,
            "Global Service Relation Number to Identify the Relationship Between an Organisation Offering Services and the Provider of Services",
        ),
        b"8018" => (
            18,
            18,
            "Global Service Relation Number to Identify the Relationship Between an Organisation Offering Services and the Recipient of Services",
        ),
        b"8019" => (1, 10, "Service Relation Instance Number (SRIN)"),
        b"8020" => (1, 25, "Payment Slip Reference Number"),
        b"8026" => (
            18,
            18,
            "Identification of pieces of a trade item (ITIP) contained in a logistic unit",
        ),
        b"8110" => (1, 70, "Coupon Code Identification for Use in North America"),
        b"8111" => (4, 4, "Loyalty Points of a Coupon"),
        b"8112" => (
            1,
            70,
            "Paperless Coupon Code Identification for Use in North America (AI 8112)",
        ),
        b"8200" => (1, 70, "Extended Packaging URL"),
        b"90" => (1, 30, "Information Mutually Agreed Between Trading Partners"),
        b"91" => (1, 90, "Internal Company Codes"),
        b"92" => (1, 90, "Internal Company Codes"),
        b"93" => (1, 90, "Internal Company Codes"),
        b"94" => (1, 90, "Internal Company Codes"),
        b"95" => (1, 90, "Internal Company Codes"),
        b"96" => (1, 90, "Internal Company Codes"),
        b"97" => (1, 90, "Internal Company Codes"),
        b"98" => (1, 90, "Internal Company Codes"),
        b"99" => (1, 90, "Internal Company Codes"),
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
