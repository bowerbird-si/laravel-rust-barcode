# Migrating from PHP

Map `milon/barcode`'s 1D and 2D calls, file storage, and template helpers to `laravel-rust-barcode` and `laravel-rust-barcode-core`.

## Before and after

PHP (`milon/barcode`):

```php
$svg = DNS1D::getBarcodeSVG('HELLO', 'C39+', 2, 60, '#333', true);
$qr = DNS2D::getBarcodeSVG('https://example.com', 'QRCODE,M', 4, 4);
```

Rust (`laravel-rust-barcode-core`):

```rust
use laravel_rust_barcode_core::{GridStyle, Linear, LinearRenderOptions, QrLevel};

let kind: Linear = "C39+".parse()?;
let symbol = kind.encode("HELLO")?;
let svg = symbol.svg(Some("HELLO"), true, LinearRenderOptions::new().height(60.0).color("#333"))?;

let qr = QrLevel::M
    .encode("https://example.com")?
    .svg(GridStyle::new().module(4, 4).padding(16))?;
```

In Blade templates with the `oxblade` feature enabled on `laravel-rust-barcode`, replace `{!! DNS1D::getBarcodeSVG(...) !!}` with `{{ barcode_svg('ITEM-7', 'C128') }}` or `<x-barcode code="ITEM-7" kind="C128" />`.

## API mapping

| PHP | Rust |
| --- | --- |
| Type string | `type_name.parse::<Linear>()?` (or `Dns1d` / `Dns2d`) accepts the same names case-insensitively |
| `getBarcodeSVG` (1D) | `kind.encode(code)?.svg(label, inline, options)?` or `dns1d.svg(...)` |
| `getBarcodeHTML` (1D) | `kind.encode(code)?.html(label, options)?` or `dns1d.html(...)` |
| `getBarcodePNG` / `getBarcodeJPG` | `symbol.png(...)` / `symbol.jpeg(...)` or `dns1d.png(...)` / `dns1d.jpeg(...)` |
| `DNS2D::getBarcodeSVG` / `HTML` / `PNG` | `QrLevel` / `encode_data_matrix` / `Pdf417Options`, or `dns2d.svg(...)` / `html(...)` / `png(...)` |
| `setPadding` | `LinearRenderOptions::new().padding(pixels)` or `GridStyle::new().padding(pixels)` |
| `getBarcodePNGPath` / `getBarcodePNGUri` | `Store::write` (or `dns1d.store(...)` / `dns2d.store(...)`) and `dns1d.uri(&file)` |
| Blade `{!! DNS1D::... !!}` / `{!! DNS2D::... !!}` | `barcode_svg`, `barcode_html`, `barcode_2d_svg` (MiniJinja or Oxblade), or `<x-barcode />` (Oxblade) |

## Behaviour differences

Code 39 Full ASCII (`C39E`, `C39E+`) preserves lowercase letters and encodes the vertical tab byte
`0x0B`. Plain Code 39 continues to uppercase ASCII letters.

Code 93 preserves lowercase and the vertical tab as well. Codabar preserves a caller-supplied
start or stop letter and supplies `A` at a missing end. Interior delimiter letters are rejected.

Industrial and Interleaved 2 of 5 require at least one digit, with or without a check digit.

Matrix PNG files use the same bounds and pixels as the in-memory renderer, without PHP's edge
overdraw. Invalid QR error-correction levels return an error instead of falling back.

Single-track Pharmacode returns an error for zero, negative, non-numeric or out-of-range values
instead of producing a blank symbol.

## Next steps

- [Getting started](getting-started.md) — install the core crate and render 1D, QR Code, Data Matrix, and raster images.
- [Laravel integration](laravel.md) — register `BarcodeServiceProvider`, `Dns1d`/`Dns2d`, MiniJinja, and Oxblade `<x-barcode />`.
- [Cookbook](cookbook.md) — tested recipes for labels, logos, HTTP responses, and templates.
- [Troubleshooting](troubleshooting.md) — error variants, symbology alphabets, quiet zones, and limits.
