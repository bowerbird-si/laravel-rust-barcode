# Cookbook

Tested Rust recipes for retail labels, Code 128 shipping labels, QR Code, Data Matrix and PDF417, routes, templates and check digits.

The runnable recipes are verified by `crates/laravel-rust-barcode/tests/cookbook.rs`, which compiles and runs them against this package's API. The shelf label, shipping label, 2D symbol and inspection recipes use the framework-free `laravel-rust-barcode-core` crate; the adapter re-exports it as `laravel_rust_barcode::core`. The route and template recipes use the Laravel adapter.

## Print an EAN-13 or UPC-A shelf label {#retail}

Encode the code, then render the same symbol as SVG for a page and as PNG for a label printer. Give the encoder 12 digits and it adds the check digit; give it 13 and it checks yours.

```rust
use laravel_rust_barcode_core::{Linear, LinearRenderOptions, RasterOptions};

type BoxResult<T> = Result<T, Box<dyn std::error::Error>>;

fn shelf_label(code: &str) -> BoxResult<(String, Vec<u8>)> {
    let symbol = Linear::Ean13.encode(code)?;
    let svg = symbol.svg(
        Some(code),
        true,
        LinearRenderOptions::new().height(60.0).padding(10.0),
    )?;
    let png = symbol.png(
        RasterOptions::default().dimensions(2.0, 60.0).padding(10.0),
        Some(code),
    )?;
    Ok((svg, png.bytes().to_vec()))
}
```

`shelf_label("400638133393")` makes the symbol for `4006381333931`. The label under the bars is drawn from the digits the symbol encodes, check digit included, whatever string you pass as the label: for EAN and UPC, `Some(...)` only switches the label on. The SVG is 234 px wide and 80 px high: 190 px of bars (95 modules at 2 px), a 12 px margin each side for the first and last digits, and 10 px of padding. The PNG has the same size.

UPC-A works the same way with `Linear::UpcA` and 11 or 12 digits. The first digit prints outside the bars on the left and the check digit outside on the right. `Linear::UpcA.encode("03600029145")` makes `036000291452`.

Retail bars scale with the height you ask for, and the digits sit below the shorter bars. Other symbologies give up part of their bar height to the label, so a small height with a label returns `RenderError::Bounds`; see [Troubleshooting](troubleshooting.md#render-errors).

## Make a Code 128 shipping label {#shipping}

`Linear::Code128` picks the code sets for you: digit runs of four or more switch to the compact set C, and control bytes switch to set A. Set the module width, height, padding and colour in `LinearRenderOptions`.

```rust
use laravel_rust_barcode_core::{Linear, LinearRenderOptions, RasterOptions};

fn shipping_label(reference: &str) -> Result<(String, String), Box<dyn std::error::Error>> {
    let symbol = Linear::Code128.encode(reference)?;
    let options = LinearRenderOptions::new()
        .module_width(1.5)
        .height(80.0)
        .padding(6.0)
        .color("#1a1a1a");
    // `false` makes a standalone file: it starts with the XML declaration.
    let svg = symbol.svg(Some(reference), false, options)?;
    let html = symbol.html(Some((reference, 14)), options)?;
    Ok((svg, html))
}

fn shipping_png(reference: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let symbol = Linear::Code128.encode(reference)?;
    let options = RasterOptions::default()
        .dimensions(2.0, 80.0)
        .padding(10.0)
        .color([0x1a, 0x1a, 0x1a])
        .background([0xff, 0xff, 0xff]);
    Ok(symbol.png(options, Some(reference))?.bytes().to_vec())
}
```

The `inline` argument of `svg` decides the wrapper: `true` returns the `<svg>` element to put in a page, `false` adds the XML declaration and doctype so the text can be saved as a `.svg` file or served as `image/svg+xml`. Markup colours are 1 to 24 ASCII letters or `#rgb` or `#rrggbb`; raster colours are `[u8; 3]` RGB. A JPEG always has a white background. Colour, size and padding are checked when you render, and each failure has its own error:

```rust
use laravel_rust_barcode_core::{Linear, LinearRenderOptions, RenderError};

fn main() {
    let symbol = Linear::Code128.encode("SHIP-1042").unwrap();
    let render = |options: LinearRenderOptions<'_>| symbol.svg(None, true, options);

    assert_eq!(render(LinearRenderOptions::new().color("rgb(0,0,0)")), Err(RenderError::Color));
    assert_eq!(render(LinearRenderOptions::new().module_width(0.0)), Err(RenderError::Bounds));
    assert_eq!(render(LinearRenderOptions::new().padding(-1.0)), Err(RenderError::NegativePadding));
}
```

For a GS1-128 label with application identifiers, use `Linear::Gs1128` and write each identifier in parentheses, as in `(01)09501101530003`. See [Troubleshooting](troubleshooting.md#code-128).

## Print a QR Code, a Data Matrix or a PDF417 {#two-dimensional}

2D symbols are a `Grid` of dark and light modules, rendered with `GridStyle` for markup or `RasterOptions` for PNG. `QrLevel` picks the error-correction level, `encode_data_matrix` makes a square Data Matrix, and `Pdf417Options` parses the PHP type string.

```rust
use laravel_rust_barcode_core::{
    GridStyle, Pdf417Options, QrLevel, RasterOptions, encode_data_matrix,
};

fn qr_label(url: &str) -> Result<String, Box<dyn std::error::Error>> {
    let grid = QrLevel::M.encode(url)?;
    // 4 px modules and 16 px of padding: a four-module quiet zone on every side.
    Ok(grid.svg(GridStyle::new().module(4, 4).padding(16))?)
}

fn qr_png(url: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let grid = QrLevel::M.encode(url)?;
    let png = grid.png(RasterOptions::default().dimensions(4.0, 4.0).padding(16.0), None)?;
    Ok(png.bytes().to_vec())
}

fn part_label(lot: &str) -> Result<String, Box<dyn std::error::Error>> {
    // Data Matrix is square. Leave a quiet zone at least one module wide.
    let grid = encode_data_matrix(lot)?;
    Ok(grid.svg(GridStyle::new().module(3, 3).padding(6))?)
}

fn manifest_label(text: &str) -> Result<String, Box<dyn std::error::Error>> {
    // PDF417 with an aspect ratio of 3 and error-correction level 5.
    let options: Pdf417Options = "PDF417,3,5".parse()?;
    Ok(options.encode(text)?.svg(GridStyle::new().module(2, 2).padding(8))?)
}
```

The padding is what makes the quiet zone: `padding(16)` with 4 px modules is four modules on every side, which is what scanners expect around a QR Code. The grid itself has none. Without the explicit padding, the SVG, HTML and PNG have no margin at all.

`grid.dimensions()` returns the width and height in modules and `grid.module(x, y)` reads one module, so the size of a printed symbol is `(modules + 2 × quiet zone) × module size`. For a 21-module QR Code with a four-module quiet zone at 4 px, that is `(21 + 8) × 4 = 116` px each way. The encoder chooses the QR mask, version and Data Matrix compaction itself; a scanner recovers the same payload, but the grid can differ from PHP's.

To put a logo in the middle of a QR PNG, decode it with `Logo::decode` and pass `Some(&logo)` to `png`; use `QrLevel::H` so the covered modules can be recovered. `Logo::ratio` sets the width fraction, clamped to 5 to 35 per cent. Scan a printed sample before you print a run.

## Serve a barcode from a route {#routes}

Register `BarcodeServiceProvider`, inject `Dns1d` into a handler and return the SVG or PNG with a content type. The service takes the PHP type name as a string, so an unknown type name is a `BarcodeError`, not a panic.

```rust
use laravel::container::Inject;
use laravel::http::{IntoResponse, Response};
use laravel::routing::Params;
use laravel_rust_barcode::Dns1d;
use laravel_rust_barcode::core::{LinearRenderOptions, RasterOptions};

async fn retail_svg(Params(code): Params<String>, barcodes: Inject<Dns1d>) -> laravel::Result<Response> {
    let svg = barcodes
        .svg(&code, "EAN13", true, false, LinearRenderOptions::new().height(60.0).padding(10.0))
        .map_err(|_| laravel::abort(422))?;
    Ok(svg.with_headers([
        ("content-type", "image/svg+xml"),
        ("cache-control", "public, max-age=86400"),
    ]))
}

async fn shipping_png(Params(reference): Params<String>, barcodes: Inject<Dns1d>) -> laravel::Result<Response> {
    let image = barcodes
        .png(&reference, "C128", true, RasterOptions::default().dimensions(2.0, 80.0).padding(10.0))
        .map_err(|_| laravel::abort(422))?;
    Ok(image.bytes().to_vec().with_headers([
        ("content-type", image.mime_type()),
        ("cache-control", "private, max-age=3600"),
    ]))
}
```

Register the two handlers with `route.get("/retail/{code}/svg", retail_svg)` and `route.get("/shipping/{reference}/png", shipping_png)`. A request for `/retail/4006381333931/svg` returns the symbol; one for `/retail/4006381333930/svg` (wrong check digit) or `/retail/abc/svg` is a `422`. When you want a more precise answer, call `barcodes.encode(code, "EAN13")` first and match the error: a wrong check digit is `BarcodeError::Encode(EncodeError::WrongCheckDigit { expected, supplied })`.

The same barcode for the same code never changes, so cache it. If a barcode must exist as a file, render a PNG, call `barcodes.store(&image, code, None)` and link it with `barcodes.uri(&file)`; see [static serving](laravel.md#binary-payloads-and-static-serving) before you let a request choose the file name.

## Show barcodes in a template {#templates}

The default `minijinja` feature registers three functions. They take strings and return safe markup, so the engine doesn't escape the output again. Put them in any template:

```jinja
<div class="label">{{ barcode_svg(order.reference, "C128") }}</div>
<p>{{ order.reference }}</p>
<div class="qr">{{ barcode_2d_svg(order.url, "QRCODE,M") }}</div>
```

`barcode_svg` draws a linear symbol with its label as an inline `<svg>`. `barcode_html` draws it as `<div>` bars without a label, and `barcode_2d_svg` draws a QR Code, Data Matrix or PDF417 as inline SVG. All three use the default sizes: 2 px modules and a 30 px height for linear symbols, 3 px modules for 2D symbols and no padding. The label text is escaped before the markup is marked safe, so an order reference such as `<script>` is shown as text. An invalid code or type name raises a template error and the view fails to render; use the services when you need your own sizes, colours or padding.

To render a view from a handler or in a test, name it as usual: `view("shop::label", json!({ "order": { "reference": "SHIP-1042", "url": "https://example.com/o/1042" } }))`. Disable default features to leave the functions out.

## Check a code and read the size of a symbol {#inspect}

The encoder reports both digits of a wrong check digit, so the same call that validates a scan can also compute the digit.

```rust
use laravel_rust_barcode_core::{EncodeError, Linear, QrLevel};

/// The check digit that completes a 12-digit EAN-13 payload.
fn ean13_check_digit(payload: &str) -> Result<u8, EncodeError> {
    if payload.len() != 12 {
        return Err(EncodeError::InvalidPayload);
    }
    // A zero in the check position is right for one payload in ten; for the others
    // the encoder reports the digit it expected.
    match Linear::Ean13.encode(format!("{payload}0")) {
        Ok(_) => Ok(0),
        Err(EncodeError::WrongCheckDigit { expected, .. }) => Ok(expected),
        Err(other) => Err(other),
    }
}

/// Whether a scanned 13-digit value has a correct check digit.
fn is_valid_ean13(scan: &str) -> bool {
    scan.len() == 13 && Linear::Ean13.encode(scan).is_ok()
}

fn main() {
    assert_eq!(ean13_check_digit("400638133393"), Ok(1));
    assert_eq!(ean13_check_digit("590123412345"), Ok(7));
    assert!(is_valid_ean13("4006381333931"));
    assert!(!is_valid_ean13("4006381333930"));

    // Width in narrow modules: EAN-13 and UPC-A are 95 modules wide, Code 39 `A` is 48.
    assert_eq!(Linear::Ean13.encode("400638133393").unwrap().width(), 95);
    assert_eq!(Linear::Code39.encode(b"A").unwrap().width(), 48);

    // A grid's size in modules.
    assert_eq!(QrLevel::M.encode(b"0123456789").unwrap().dimensions(), (21, 21));
}
```

Check the length yourself before you encode. The retail encoders pad short input on the left with zeros instead of rejecting it, and the check digit is only compared when the input has the full 12 or 13 digits. `Linear::Ean13.encode("1")` is a valid symbol, for `0000000000017`. An application that must catch missing leading digits should require exactly 12 or 13 digits first, as `is_valid_ean13` does.

`LinearSymbol::width` is the width in narrow modules, and it multiplies by the module width to give pixels. The rendered SVG and PNG add the padding, and for EAN and UPC a label margin of at least 10 px on each side, as the shelf label recipe shows.

## Next steps

- [Laravel integration](laravel.md#blade-templates) — enable the `oxblade` feature for Blade helpers and `<x-barcode />`.
- [Getting started](getting-started.md) — core crate installation and quick examples.
- [Migrating from PHP](migrating-from-php.md) — map `milon/barcode` calls to Rust.
- [Troubleshooting](troubleshooting.md) — error reference, alphabets, quiet zones, and limits.
