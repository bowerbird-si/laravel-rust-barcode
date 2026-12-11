# Troubleshooting

Find the error you got, the alphabet and length rule behind it, and the rendering limits that explain the rest.

## Errors from encoding {#encode-errors}

`Linear::encode`, `QrLevel::encode`, `encode_data_matrix` and `Pdf417Options` return `EncodeError`. It is non-exhaustive, so match it with a final `_` arm.

| Error | Message | Cause and fix |
| --- | --- | --- |
| `UnsupportedType` | unsupported barcode type | The type name isn't a linear symbology. Names are matched without regard to ASCII case (`c128` works), but `QRCODE` is not a `Linear`: use `QrLevel`, or the `Dns2d` service for 2D names. |
| `InvalidOption` | invalid barcode option | A 2D type string has a bad parameter: `QRCODE,` with no level, `QRCODE,Z`, any parameter on `DATAMATRIX` (all three are `InvalidOption` through `Dns2d`; parsing `"Z"` as a bare `QrLevel` is `UnsupportedType`), a PDF417 aspect ratio of zero or less, a PDF417 level other than `-1` and `0` to `8`, or more than 13 comma-separated fields. |
| `InvalidPayload` | invalid barcode payload | A byte is outside the symbology's alphabet, or the payload is empty where a symbol needs data. See the [alphabets](#alphabets). |
| `PayloadTooLong` | barcode payload exceeds its length limit | A linear payload over 4096 bytes, a QR Code over 7089 bytes, or a Data Matrix over 3116 bytes. A PDF417 over 2710 bytes is `InvalidPayload`. |
| `OddCode128Digits` | C128C requires an even number of digits. | Code set C encodes digit pairs. Use `Code128` to let the encoder choose, or add a digit. |
| `Gs1Parentheses` | GS1 Application Identifiers (AI) should be in parentheses. | A GS1-128 payload must start with `(`, as in `(01)09501101530003`. |
| `UnknownGs1 { digits, length }` | Unknown application identifier followed by the digits | The identifier isn't in the GS1 table the encoder carries. Only the first `length` entries of `digits` are the identifier. |
| `Gs1Length { name, min, max }` | Global Trade Item Number (GTIN) must be exactly 14 characters. | The value of an identifier is shorter or longer than GS1 allows. The message names the field and its limits. |
| `WrongCheckDigit { expected, supplied }` | expected check digit 1, supplied 0 | A full-length EAN or UPC payload ended in the wrong check digit. A zero is reported too. [Compute the digit](cookbook.md#inspect) or leave it out. |

## Errors from rendering {#render-errors}

`svg`, `html`, `png`, `jpeg` and the grid renderers return `RenderError`, also non-exhaustive.

| Error | Message | Cause and fix |
| --- | --- | --- |
| `Bounds` | barcode rendering limits exceeded | A size is outside its range, a label is over 4096 bytes, a raster image is over 4096 px on a side or 16,777,216 px in all, a packed grid is over 600 modules on an axis or 250,000 in all, or the label leaves no height for the bars. See the [limits](#limits). |
| `Color` | invalid barcode colour | Markup colours are 1 to 24 ASCII letters (`black`, `darkred`) or `#rgb` or `#rrggbb`. `rgb(0,0,0)`, `#ffff` and `red1` are errors. Raster colours are `[u8; 3]`. |
| `GridLength` | invalid packed barcode grid | `Grid::from_packed` got the wrong number of bytes, or a row has set bits after its last module. Each row starts at a byte boundary and the leftmost module is the most significant bit. |
| `NegativePadding` | barcode padding cannot be negative | A padding below zero, for markup or raster. |
| `Logo` | invalid barcode logo | The logo isn't PNG, JPEG or GIF, can't be decoded, or is over 1024 px on a side or the 8 MiB decoder budget. A logo over 2 MiB is `Bounds`. |
| `Raster` | barcode raster encoding failed | The image encoder failed after the limits had passed. |

Colour, size and padding are checked when you render, not when you build `LinearRenderOptions`, `GridStyle` or `RasterOptions`.

## Errors from the store and the services {#store-errors}

`Store::write` and the services' `store` return `StoreError`:

| Error | Message | Cause and fix |
| --- | --- | --- |
| `Filename` | invalid barcode filename | A custom name or the default slug has a control or bidirectional character, one of `< > : " \| ? *`, a trailing dot or space, is empty or over 251 bytes, or is a reserved name such as `CON`, `AUX`, `PRN`, `NUL`, `COM1` or `LPT1`. |
| `Io(error)` | could not store barcode: the operating system's message | The directory doesn't exist, isn't writable, or the disk is full. The store never creates the directory. |

The `Dns1d` and `Dns2d` services return `BarcodeError`, which wraps all three and adds two cases of its own:

| Error | Message | Cause and fix |
| --- | --- | --- |
| `UnsupportedType(name)` | Unsupported barcode type: NAME | The string isn't a type name. For `Dns2d` it must be `QRCODE`, `DATAMATRIX` or `PDF417` with optional parameters. The text is cut at 256 bytes and control characters are replaced. |
| `InvalidBarcode { kind, hint }` | Unable to encode barcode of type C39 for the given code. CODE 39 supports digits, uppercase letters A-Z, and - . $ / + % space. Use C39E for extended characters. | The service wraps `InvalidPayload` and `PayloadTooLong` with a hint for the alphabet of `kind`: Code 39, Code 128 A, B and C, the numeric symbologies and the 2D symbologies. It also wraps `OddCode128Digits`, `Gs1Parentheses`, `UnknownGs1` and `Gs1Length`, with the inner message as the hint. |
| `Encode`, `Render`, `Store` | The message of the inner error | Every other failure, passed through. `WrongCheckDigit`, `InvalidOption` and `UnsupportedType` from the encoder reach you as `Encode(..)`, for example `Encode(EncodeError::WrongCheckDigit { .. })`. |

## Alphabets and lengths {#alphabets}

| Type | Accepts | Notes |
| --- | --- | --- |
| `C39`, `C39+` | Digits, `A` to `Z`, `-` `.` `$` `/` `+` `%` and space | Lowercase letters are uppercased. `*` is an error. `C39+` adds a modulo 43 check character. |
| `C39E`, `C39E+` | Bytes 0 to 127 | Lowercase is kept, as the standard defines, and `0x0B` is encoded. PHP uppercases first and rejects `0x0B`. |
| `C93` | Bytes 0 to 127 | Same Full ASCII expansion as `C39E`. |
| `C128` | Bytes 0 to 127, and the function bytes `0xF1` to `0xF4` | The encoder switches sets: digit runs of four or more use set C, control bytes use set A. |
| `C128A`, `C128B` | Bytes 0 to 95 (A, with control bytes) or 32 to 127 (B) | A lowercase letter is an error in set A. |
| `C128C` | An even number of digits, optionally after a `0xF1` byte | An odd count is `OddCode128Digits`, a non-digit is `InvalidPayload`. |
| `GS1-128` | `(AI)value` groups | Identifiers have two to four digits. Each value must fit the length GS1 gives its identifier. |
| `S25`, `S25+`, `I25`, `I25+` | Digits, at least one | An odd number of digits, check digit included, gets a leading zero. |
| `MSI`, `MSI+` | Digits and `A` to `F` | `MSI+` adds a check digit, or two when the check is 10. |
| `CODABAR` | Digits and `-` `$` `:` `/` `.` `+` | A letter `A` to `D` first or last is that end's start or stop character, and `A` is added at a missing end. `A` to `D` inside the code is an error. |
| `CODE11` | Digits and `-` | One check character, and a second when the code has 11 or more characters. |
| `EAN2`, `EAN5`, `EAN8`, `EAN13`, `UPCA`, `UPCE` | Digits only | Up to 2, 5, 8 (7 plus check), 13 (12 plus check), 12 (11 plus check) and 6 digits. A short input is padded on the left. See [retail codes](#retail-codes). |
| `POSTNET`, `PLANET` | Digits, spaces and hyphens | Spaces and hyphens are dropped and a check digit is added. |
| `RMS4CC`, `KIX` | Digits and letters, in any case | `RMS4CC` adds start, stop and check bars. |
| `PHARMA`, `PHARMA2T` | A nonzero number that fits `u64` | `0`, a negative number, text and a number over `u64::MAX` are `InvalidPayload`. PHP drew a blank symbol. |
| `IMB` | 20 digits whose second digit is 0 to 4, then optionally `-` and a routing code of 5, 9 or 11 digits | Any other length is `InvalidPayload`. |
| `QRCODE` | Any bytes, 1 to 7089 | The level is `L`, `M`, `Q` or `H` in either case. |
| `DATAMATRIX` | Any bytes, 1 to 3116 | The literal two characters `\0` are rejected. |
| `PDF417` | Any bytes, 1 to 2710 | The literal `\0` is rejected. |

## Retail codes {#retail-codes}

An EAN or UPC symbol with a full-length payload has its check digit checked. A shorter payload is padded on the left with zeros and gets a computed digit:

| Type | Digits you give | What happens |
| --- | --- | --- |
| `EAN13` | 13 | The last digit must be the check digit, or `WrongCheckDigit`. |
| `EAN13` | 1 to 12 | Padded to 12 digits; the check digit is added. |
| `UPCA` | 12, or 1 to 11 | The same, with 12 digits in all. |
| `EAN8` | 8, or 1 to 7 | The same, with 8 digits in all. |
| `UPCE` | 1 to 6 | Six digits of payload; the check digit is computed and printed. A full eight-digit UPC-E, with number system and check digit, is `InvalidPayload`. |
| `EAN2`, `EAN5` | 1 to 2 or 1 to 5 | Padded to the add-on length. No check digit. |

More digits than the symbol takes and any non-digit are `InvalidPayload`. Because short input is accepted, a dropped leading digit still makes a valid barcode of a different product. Require exactly 12 or 13 digits yourself when that matters.

## Code 128 and GS1-128 {#code-128}

- `C128` handles any text with bytes up to 127. Bytes above 127 are `InvalidPayload`, except the function bytes `0xF1` to `0xF4`; to send them, call `Dns1d::encode` with a byte slice.
- A run of control bytes switches to set A so the whole sequence decodes, where PHP's automatic mode could not encode it.
- For GS1-128, write each identifier in parentheses and give its value without them: `(01)09501101530003(17)261231(10)LOT42`. The encoder checks the length of each value against GS1's table, not the check digit.

## Rendering limits {#limits}

| What | Limit |
| --- | --- |
| Linear payload | 4096 bytes |
| Label text | 4096 bytes |
| Linear module width | 0.001 to 100 px |
| Linear height | 0.001 to 4096 px |
| Linear padding | 0 to 4096 px |
| 2D module width and height | 1 to 100 px each, whole numbers |
| 2D padding | 0 to 4096 px, a whole number |
| Raster image | 4096 px per side and 16,777,216 px in all |
| Packed grid | 600 modules per axis and 250,000 in all |
| Logo | PNG, JPEG or GIF, 2 MiB, 1024 px per side, 8 MiB decoder budget |

A raster 2D image needs whole numbers for module size and padding: `RasterOptions::dimensions(3.5, 3.0)` is `Bounds`. A linear raster accepts fractions but must be at least 1 px in width and height.

## Quiet zones {#quiet-zones}

Rendering adds no quiet zone unless you ask for one. A scanner needs blank space around the symbol, and without it a barcode on a dark or busy page often fails to scan.

- For a 2D symbol, set `GridStyle::padding` (or `RasterOptions::padding`) to at least 4 modules for a QR Code and at least 1 module for a Data Matrix. With 4 px modules, that is `padding(16)` and `padding(4)`.
- For a linear symbol, leave at least 10 modules of blank space on each side, which is `padding(20.0)` with 2 px modules. EAN and UPC symbols already add a label margin of at least 10 px on each side when the label is shown.
- The padding takes the colour of the page behind the image. A PNG has a transparent background unless you call `background`, so it shows whatever it is placed on. JPEG is always white.

## Pitfalls with PNG, SVG and HTML {#output-pitfalls}

- **SVG for a file.** `svg(label, true, ...)` returns an `<svg>` element without an XML declaration, which is right inside HTML. To save a file or send `image/svg+xml`, pass `false`.
- **Label on a retail symbol.** `Some(text)` only switches the label on. The digits drawn are the encoded ones, check digit included (SVG, HTML and PNG; JPEG draws the string you pass, centred and with no retail margin).
- **Label height.** For symbologies other than EAN and UPC, the label takes 12 px from the SVG bars, `font + 12` px from HTML bars and 13 px from raster bars. A small height with a label leaves no bar: `RenderError::Bounds`. Raise the height or omit the label.
- **HTML font size.** A font size of `0` in `html` removes the label, and `Dns1d::html` does the same.
- **Raster labels.** The bitmap font is 7 by 13 px and differs from PHP's. PNG and JPEG labels are not the SVG text.
- **HTML bars.** `html` draws one `<div>` per bar, with absolute positions. It is large for long codes and is not a good choice for print.
- **Matrix logo.** A logo covers modules in the middle of the PNG. Use level `H` for a QR Code and scan the result. SVG and HTML have no logo.
- **File names.** A stored barcode is named from its code (and, for 2D, the type string) as a lowercase slug. Two codes can give the same slug, and the second write replaces the first. Pass a name you generate, such as the order number, and keep the barcode's data out of the name.

## Features and Oxblade templates {#features}

`laravel-rust-barcode-core` has no feature flags. The `laravel-rust-barcode` adapter exposes two template features:

- `minijinja` (enabled by default): registers `barcode_svg`, `barcode_html` and `barcode_2d_svg` on MiniJinja. With `default-features = false`, those functions are not registered.
- `oxblade` (optional): registers `barcode_svg`, `barcode_html`, `barcode_2d_svg` and `<x-barcode />` automatically when `BarcodeServiceProvider` runs alongside `BladeServiceProvider`, or via `laravel_rust_barcode::blade::register(...)` in a standalone Oxblade environment.

Common `<x-barcode />` and Blade helper errors:

- **`barcode format must be svg or html`:** `<x-barcode />` renders inline markup only (`svg` or `html`). Use `Dns1d::png` / `Dns2d::png` for raster images.
- **`matrix barcode dimensions must be whole numbers from 1 to 100`:** For `QRCODE`, `DATAMATRIX` and `PDF417`, `width` and `height` must be integers in `1..=100` (fractional values such as `width="1.5"` fail).
- **Extra attributes ignored or invalid props fail:** `<x-barcode />` requires `code`, rejects invalid `kind`/`color` values with an Oxblade render error, and does not forward arbitrary HTML attributes (`class`, `style`, event handlers) onto the generated markup. Wrap the component in a container element to style its layout.
- **No automatic quiet zone:** `<x-barcode />` adds no padding. Add surrounding space in CSS or use `GridStyle::padding` from Rust when scanners require a quiet zone.

The adapter requires `laravel-rust` 0.3 with its default features off; your application chooses its own.

## Next steps

- [Getting started](getting-started.md) — standalone encoding, rendering, and `Store`.
- [Laravel integration](laravel.md) — `BarcodeServiceProvider`, `Dns1d`/`Dns2d`, MiniJinja, and Oxblade `<x-barcode />`.
- [Cookbook](cookbook.md) — tested recipes for retail labels, shipping labels, 2D symbols, and templates.
- [Migrating from PHP](migrating-from-php.md) — map `milon/barcode` calls to Rust.
