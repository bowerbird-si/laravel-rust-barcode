#![no_main]

use laravel_rust_barcode_core::{Grid, Logo, RasterOptions};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(logo) = Logo::decode(data)
        && let Ok(grid) = Grid::from_packed(16, 16, &[0xaa; 32])
    {
        let _ = grid.png(RasterOptions::default(), Some(&logo));
    }
});
