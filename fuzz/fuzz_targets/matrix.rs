#![no_main]

use laravel_rust_barcode_core::{Grid, GridStyle, Pdf417Options, QrLevel, encode_data_matrix};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    let Some((&selector, bytes)) = input.split_first() else {
        return;
    };
    let grid = if selector < 4 {
        [QrLevel::L, QrLevel::M, QrLevel::Q, QrLevel::H][usize::from(selector)]
            .encode(bytes)
            .ok()
    } else if selector == 5 {
        encode_data_matrix(bytes).ok()
    } else if selector == 6 {
        let split = bytes.iter().position(|&byte| byte == 0).unwrap_or(bytes.len());
        let (kind, data) = bytes.split_at(split);
        Pdf417Options::from_type_bytes(kind)
            .and_then(|options| options.encode(data.get(1..).unwrap_or_default()))
            .ok()
    } else if let Some(([x0, x1, y0, y1], packed)) = bytes.split_first_chunk::<4>() {
        Grid::from_packed(
            u16::from_le_bytes([*x0, *x1]),
            u16::from_le_bytes([*y0, *y1]),
            packed,
        )
        .ok()
    } else {
        None
    };
    if let Some(grid) = grid {
        let _ = grid.svg(GridStyle::default());
        let _ = grid.html(GridStyle::default());
    }
});
