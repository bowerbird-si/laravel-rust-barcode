//! Regression tests for invisible linear symbols.
#![allow(clippy::unwrap_used)]

use laravel_rust_barcode_core::{Linear, LinearRenderOptions, RasterOptions, RenderError};

#[test]
fn rejects_dimensions_that_erase_bars() {
    let code = Linear::Code39.encode("A").unwrap();
    let options = LinearRenderOptions::new().height(10.0);
    assert!(matches!(
        code.svg(Some("A"), true, options),
        Err(RenderError::Bounds)
    ));
    assert!(matches!(
        code.html(Some(("A", 12)), options),
        Err(RenderError::Bounds)
    ));
    assert!(matches!(
        code.png(RasterOptions::default().dimensions(0.25, 30.0), None),
        Err(RenderError::Bounds)
    ));
}

#[test]
fn single_track_pharmacode_rejects_values_that_would_produce_blank_symbols() {
    use laravel_rust_barcode_core::EncodeError;
    for input in ["0", "-1", "foo", "18446744073709551616"] {
        assert!(matches!(
            Linear::Pharma.encode(input),
            Err(EncodeError::InvalidPayload)
        ));
    }
}

#[test]
fn pdf417_enforces_macro_field_constraints_and_rejects_literal_backslash_zero() {
    use laravel_rust_barcode_core::{EncodeError, Pdf417Options};
    let filename = "A".repeat(256);
    for kind in [
        "PDF417,2,2,2,0,001,,1".to_owned(),
        "PDF417,2,2,2,0,001002".to_owned(),
        format!("PDF417,2,2,2,0,001,{filename}"),
        "PDF417,2,2,2,0,001,,,,,,1234567890123456789".to_owned(),
        "PDF417,2,2,2,0,001,,,,,,,1234567890123456789".to_owned(),
    ] {
        assert!(
            matches!(kind.parse::<Pdf417Options>(), Err(EncodeError::InvalidOption)),
            "{kind}"
        );
    }
    let valid = Pdf417Options::from_type_bytes(b"PDF417,2,2,2,0,001,file\xffname,2").unwrap();
    assert!(valid.encode("A").is_ok());
    let plain = "PDF417".parse::<Pdf417Options>().unwrap();
    assert!(matches!(plain.encode(br"\0"), Err(EncodeError::InvalidPayload)));
}
