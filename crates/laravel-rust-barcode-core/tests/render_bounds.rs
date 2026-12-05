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
