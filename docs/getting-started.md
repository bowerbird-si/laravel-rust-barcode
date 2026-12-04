# Getting started

Install the framework-free crate and render a Code 39 symbol as SVG or HTML.

```toml
[dependencies]
laravel-rust-barcode-core = { git = "https://github.com/bowerbird-si/laravel-rust-barcode" }
```

```rust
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
```

The SVG call requests inline markup. The HTML call sets a 12 px human-readable label. Omit the
label with `None`. With default rendering options, each narrow module is 2 px wide, the symbol is
30 px high, and the foreground is black.

Encoding returns `EncodeError` for an unknown type name, an invalid byte or a payload above
4096 bytes. Rendering returns `RenderError` for out-of-range dimensions or an invalid colour.
Markup colours accept alphabetic names and hexadecimal RGB.
