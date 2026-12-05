#![no_main]

use laravel_rust_barcode_core::Linear;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    const KINDS: [Linear; 31] = [
        Linear::Code39,
        Linear::Code39Check,
        Linear::Code39Full,
        Linear::Code39FullCheck,
        Linear::Industrial25,
        Linear::Industrial25Check,
        Linear::Interleaved25,
        Linear::Interleaved25Check,
        Linear::Msi,
        Linear::MsiCheck,
        Linear::Code93,
        Linear::Codabar,
        Linear::Ean2,
        Linear::Ean5,
        Linear::Ean8,
        Linear::Ean13,
        Linear::UpcA,
        Linear::UpcE,
        Linear::Code11,
        Linear::Postnet,
        Linear::Planet,
        Linear::Rm4scc,
        Linear::Kix,
        Linear::Pharma,
        Linear::PharmaTwoTrack,
        Linear::Code128,
        Linear::Code128A,
        Linear::Code128B,
        Linear::Code128C,
        Linear::Gs1128,
        Linear::Imb,
    ];
    if let Some((&selector, data)) = input.split_first() {
        let kind = KINDS[usize::from(selector) % KINDS.len()];
        if let Ok(symbol) = kind.encode(data) {
            let label = std::str::from_utf8(data).ok();
            let _ = symbol.svg(label, true, Default::default());
            let _ = symbol.html(label.map(|text| (text, 12)), Default::default());
        }
    }
    if let Ok(name) = std::str::from_utf8(input) {
        let _ = name.parse::<Linear>();
    }
});
