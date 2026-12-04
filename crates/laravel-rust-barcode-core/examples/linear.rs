//! Render Code 39 as SVG and HTML.

use laravel_rust_barcode_core::{Linear, LinearRenderOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let kind: Linear = "C39+".parse()?;
    let symbol = kind.encode("HELLO")?;
    let options = LinearRenderOptions::new().height(60.0).color("#333");

    let svg = symbol.svg(Some("HELLO"), true, options)?;
    let html = symbol.html(Some(("HELLO", 12)), options)?;

    println!("{svg}\n{html}");
    Ok(())
}
