use crate::{EncodeError, LinearSymbol, postal::tracks};

pub(crate) fn encode(data: &[u8], two_track: bool) -> Result<LinearSymbol, EncodeError> {
    let parsed = std::str::from_utf8(data)
        .ok()
        .and_then(|text| text.parse::<u64>().ok());
    let Some(mut value) = parsed.filter(|&value| value != 0) else {
        return if two_track {
            Err(EncodeError::InvalidPayload)
        } else {
            Ok(LinearSymbol::from_widths(Vec::new()))
        };
    };

    if two_track {
        let mut bars = Vec::new();
        while value != 0 {
            value -= 1;
            bars.push(match value % 3 {
                0 => (1, 1),
                1 => (0, 1),
                _ => (0, 2),
            });
            value /= 3;
        }
        bars.reverse();
        return Ok(tracks(bars, 2, false));
    }
    let mut widths = Vec::new();
    while value != 0 {
        let narrow = value % 2 == 1;
        widths.push(if narrow { 1 } else { 3 });
        value = (value - if narrow { 1 } else { 2 }) / 2;
        if value != 0 {
            widths.push(2);
        }
    }
    widths.reverse();
    Ok(LinearSymbol::from_widths(widths))
}
