# Laravel integration

Register `BarcodeServiceProvider` to resolve `Dns1d` and `Dns2d` from the container and use MiniJinja or Oxblade template helpers.

```sh
cargo add laravel-rust-barcode
# Or with Oxblade Blade helpers and <x-barcode />:
cargo add laravel-rust-barcode --features oxblade
```

```rust
use laravel::Application;
use laravel_rust_barcode::BarcodeServiceProvider;

let app = Application::configure()
    .with_providers(|providers| { providers.add(BarcodeServiceProvider); })
    .create();
```

The provider binds `Dns1d` and `Dns2d` as immutable singletons. Render options belong to each call.

| Variable | Default | Effect |
| --- | --- | --- |
| `BARCODE_STORE_PATH` | Application public directory | Existing directory for image files |
| `BARCODE_PUBLIC_PATH` | Site root | Public path prefix for saved files |

Public URLs combine `APP_URL`, the configured prefix, and the encoded filename. Set
`BarcodeConfig` in the application's configuration callback to override these settings in code.

## Linear and matrix services

```rust
use laravel_rust_barcode::{Dns1d, Dns2d, core::{GridStyle, RasterOptions}};

let dns1d = app.resolve::<Dns1d>().await;
let png = dns1d.png("HELLO", "C39+", true, RasterOptions::default())?;
let file = dns1d.store(&png, "HELLO", None)?;
let url = dns1d.uri(&file);

let dns2d = app.resolve::<Dns2d>().await;
let svg = dns2d.svg("https://example.com", "QRCODE,M", GridStyle::default())?;
```

Both services accept PHP type names without regard to ASCII case. Use `Dns1d` for SVG, HTML,
PNG or JPEG. Use `Dns2d` for SVG, HTML or PNG. A 2D type string may include QR or PDF417 options.
The matrix PNG method accepts an optional `Logo` decoded from image bytes.

The default filename uses a lowercase slug. For 2D symbols it also includes the full type string.
The slug transliterates Latin-1 and Latin Extended-A letters and drops other scripts. A custom file
name keeps the last path component and takes its extension from the renderer. The file is replaced
atomically.

## Templates

The default `minijinja` feature and the optional `oxblade` feature provide the same three
template functions.

| Function | Output |
| --- | --- |
| `barcode_svg(code, kind)` | Inline linear SVG with a label |
| `barcode_html(code, kind)` | Linear HTML without a label |
| `barcode_2d_svg(code, kind)` | Matrix SVG |

```jinja
{{ barcode_svg(order.reference, "C128") }}
{{ barcode_2d_svg(order.url, "QRCODE,M") }}
```

Pass the payload as a string to preserve it exactly, including leading zeros. The renderer escapes
label text before returning safe markup. Invalid inputs return a template error. Disable default features to omit MiniJinja. Use the services for custom dimensions and colours
in MiniJinja or the component below in Blade.

## Blade templates

Enable the adapter's `oxblade` feature (`cargo add laravel-rust-barcode --features oxblade`). For
Laravel, install `oxblade-laravel` (`>=0.3.4, <0.4`) in your application and add its provider
alongside `BarcodeServiceProvider`:

```rust
use laravel::Application;
use laravel_rust_barcode::BarcodeServiceProvider;
use oxblade_laravel::{BladeEngine, BladeServiceProvider};

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
        providers.add(BarcodeServiceProvider);
    })
    .create();
```

The barcode provider registers the helpers and `<x-barcode />` automatically. If you already have
`BladeServiceProvider`, keep that registration. In a standalone Oxblade environment, pass your
builder to `laravel_rust_barcode::blade::register` before calling `build()`.

```blade
{{ barcode_svg('ITEM-7', 'C128') }}
{{ barcode_html('ITEM-7', 'C128') }}
{{ barcode_2d_svg('ITEM-7', 'QRCODE,M') }}
<x-barcode code="ITEM-7" />
<x-barcode code="ITEM-7" kind="qrcode,M" width="4" color="navy" />
```

| Prop | Meaning | Default |
| --- | --- | --- |
| `code` | Payload string. Use `:code="expression"` to bind a value. | Required |
| `kind` | Barcode type, case-insensitive. Use the same type strings as `Dns1d` or `Dns2d`. | `C128` |
| `format` | `svg` for inline SVG or `html` for inline HTML | `svg` |
| `width` | Width of one module in pixels | Linear: 2. Matrix: 3 for SVG, 10 for HTML. |
| `height` | Linear symbol height or matrix module height in pixels | Linear: 30. Matrix: 3 for SVG, 10 for HTML. |
| `color` | Foreground colour, using ASCII letters, `#rgb`, or `#rrggbb` | `black` |

Use literal dimensions such as `width="4"` or bind numeric expressions with `:width` and `:height`.
Matrix dimensions must be whole numbers from 1 to 100. Linear SVG includes a label, while linear
HTML and both matrix formats omit it. The component adds no padding. Use
[the core renderer](cookbook.md#two-dimensional) to add a quiet zone or set other options. Invalid props, unsupported types, and invalid payloads
produce an Oxblade render error. The component escapes label text and does not forward extra
attributes to the generated markup. A value marked safe by Blade is still treated as data.

## Binary payloads and static serving

For raw Code 128 function bytes, call `Dns1d::encode` with a byte slice and render the returned
symbol directly. The rendering shortcuts and templates take UTF-8 strings. For PDF417 options
containing the legacy raw `0xFF` comma escape, call `core::Pdf417Options::from_type_bytes` with a byte slice. The escape is allowed in optional text fields, not in numeric file IDs.

On Unix, the atomic store creates files readable only by the application user. Serve them as
that user, or manage file permissions separately if a static server runs under another account.

Use a dedicated barcode store for request-driven writes. Slugs can collide and each write replaces
the existing image, including its permissions. Avoid accepting caller-chosen names in shared stores.
Use `uri()` for an encoded URL. The core's explicit `Store::temporary()` is intended for local use,
not shared production storage. The Laravel provider instead defaults to the application's public
directory when no path is configured.

Rendering is synchronous. In services handling concurrent requests, set smaller application-level
dimension limits and bound the number of blocking render tasks.

## Next steps

- [Getting started](getting-started.md) — standalone core crate usage, QR Code, Data Matrix, PNG/JPEG, and `Store`.
- [Cookbook](cookbook.md) — tested recipes for retail labels, shipping labels, 2D symbols, routes, and templates.
- [Migrating from PHP](migrating-from-php.md) — map `milon/barcode` calls to Rust services and templates.
- [Troubleshooting](troubleshooting.md) — error variants, symbology alphabets, rendering limits, and feature flags.
