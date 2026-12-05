# Behavioural specification: `laravel-rust-barcode`

Independent MIT implementation of the behaviour of [`milon/barcode`](https://github.com/milon/barcode)
`v13.6.0` (commit `aff97c2d830c826313a2c435d3485479249b8747`, LGPL-3.0) for Laravel for Rust
(`laravel-rust-barcode` and framework-free `laravel-rust-barcode-core`).

This document is written from public barcode standards, upstream documentation, and observed behaviour of
the PHP package. It contains no source code, no private internal identifiers, and no encoding tables or
data copied from the upstream project. Implementers work strictly from this specification, the public
specifications named below, permissive third-party crates where appropriate, and the PHP-generated
conformance fixtures in `conformance/fixtures/`.

---

## 1. Symbologies and public specifications

### 1.1 1D symbologies (31 types)

Type names are matched ASCII case-insensitively without trimming whitespace (e.g. `"c39"` matches `C39`;
`"C39 "` is rejected). Any unknown type name fails with an unsupported-type error.

The table describes PHP behaviour unless it names a port rule. The accepted differences in section 3.2 and ADR 0001 take precedence for the port.

Every 1D symbol is a row of bars and spaces on a vertical grid of 1, 2, 3 or 11 units; the bar's height and its offset from the top are given in those units. Most symbologies use a single-unit grid, so every bar is full height; only the rows that differ say so. "Leading zero" means PHP puts a `0` in front of a short digit string.

| Type | Symbology and public specification | Accepted input, normalisation and check digits | Bar geometry and PHP behaviour |
| --- | --- | --- | --- |
| `C39` | Code 39, ISO/IEC 16388 | `0-9`, `A-Z`, `-`, `.`, space, `$`, `/`, `+`, `%`. Lowercase ASCII is uppercased first. Star start and stop symbols are added. Empty input gives just the two stars. | 16 modules per character: 9 elements (5 bars, 4 spaces), narrow 1 and wide 3, plus a 1-module gap after every character, the stop star included. Any other character fails with the Code 39 hint. |
| `C39+` | Code 39 with check digit, ISO/IEC 16388 | As `C39`. The check character (sum of the 43 character values, mod 43) is appended before the stop star. | As `C39`. |
| `C39E` | Code 39 Full ASCII, ISO/IEC 16388 Annex A | ASCII `0x00` to `0x7F`. Annex A defines the expansion into Code 39 symbols, including the four shift characters when they occur as data. PHP uppercases first. The port keeps lowercase and encodes it with the plus shift (ADR 0001). | As `C39`. Bytes `0x80` and above fail. PHP rejects byte `0x0B`. The port encodes it as the dollar shift followed by K. |
| `C39E+` | Code 39 Full ASCII with check digit | As `C39E`; the mod-43 check character is computed over the expanded string. | As `C39`. |
| `C93` | Code 93, ANSI/AIM BC5 | ASCII `0x00` to `0x7F`. Full ASCII uses four dedicated shift symbols. PHP uppercases first. The port encodes lowercase with the dedicated plus shift followed by the corresponding uppercase letter (ADR 0001). Two check characters follow: `C` (values weighted 1 to 20 from the right, mod 47) and `K` (weighted 1 to 15, mod 47, computed over the data and `C`). Star start and stop symbols. | 9 modules per symbol: 6 elements (3 bars) with widths 1 to 4. One extra 1-module bar follows the stop. Bytes `0x80` and above fail. PHP rejects byte `0x0B`. The port encodes it as the dedicated dollar shift followed by K. |
| `S25` | Industrial 2 of 5, ANSI/AIM BC2 | Digits only; anything else fails with the numeric hint. A leading zero makes the length even. PHP renders only the start and stop patterns for empty input (section 1.3). | 14 modules per digit: 5 bars (widths 1 and 3) separated by 1-module spaces. 8 modules of start pattern and 7 of stop. See section 2.6 for the exact runs. |
| `S25+` | Industrial 2 of 5 with check digit | Digits as in `S25`. Compute the mod-10 check digit on the original input, with weights 3 and 1 alternating from the left (weight 3 on the first digit). Append the digit, then add a leading zero if the result has odd length. | As `S25`. |
| `I25` | Interleaved 2 of 5, ISO/IEC 16390 | Digits only; anything else fails with the numeric hint. A leading zero makes the length even, then each digit pair is encoded as interleaved bars and spaces. PHP renders only the start and stop patterns for empty input (section 1.3). | 14 modules per pair: 5 bars from the first digit and 5 interleaved spaces from the second. Each group of 5 has three narrow (1) and two wide (2) elements. 4 modules of start pattern and 5 of stop, including the final blank. See section 2.6 for the exact runs. |
| `I25+` | Interleaved 2 of 5 with check digit | Digits as in `I25`. Append the same mod-10 check digit as `S25+` before adding any leading zero. | As `I25`. |
| `C128` | Code 128, automatic code sets, ISO/IEC 15417 | Bytes `0x00` to `0x7F`, plus bytes `0xF1` to `0xF4` for FNC1 to FNC4. PHP divides the input into runs: 4 or more consecutive digits form a Code C run of the largest even length at the start of the run, control bytes `0x00` to `0x1F` form Code A runs, and everything else forms Code B runs. The start code matches the first run, except that a lone FNC byte at the very start is encoded in the code set of the run that follows. Between an A run and a B run the Shift symbol is used for a single-character run, but PHP sometimes emits it for a longer run (section 2.7). The check value is the start code value plus a weighted sum modulo 103, with weights increasing from 1 after the start. Include shift, switch and FNC symbols in the sum. The stop pattern follows the check character. | 11 modules per symbol, 6 elements, plus the 13-module stop. Empty input is accepted and yields start, check and stop only. |
| `C128A` | Code 128, code set A | Bytes `0x00` to `0x5F` and FNC bytes `0xF1` to `0xF4`. Bytes `0x60` to `0x7F` and anything else fail with the Code A hint. | As `C128`. |
| `C128B` | Code 128, code set B | Bytes `0x20` to `0x7F` and FNC bytes `0xF1` to `0xF4`. Control bytes and anything else fail with the Code B hint. | As `C128`. |
| `C128C` | Code 128, code set C | An even number of digits, encoded in pairs. A single leading `0xF1` byte is allowed before them. An odd count fails with the even-length hint; any other character fails with the digits-only hint. | As `C128`. |
| `GS1-128` | GS1-128, GS1 General Specifications section 7.8 (fixed lengths in section 3.2) | A string of Application Identifiers in parentheses, each followed by its value, for example `(01)09501101530003(17)261231(10)BATCH42`. PHP reads each identifier, checks that it knows it and that the value has the length that identifier requires (exactly for fixed-length identifiers, and from 1 byte to the maximum for variable-length ones), and separates a variable-length element from the next one with FNC1. The barcode starts with Start C and FNC1. | As `C128`. Empty input fails. An input that does not start with `(` fails with the parentheses hint. The [observed identifier registry](gs1-ai-registry.md) gives the supported IDs and lengths. PHP reports others as `Unknown application identifier <id>`. |
| `EAN2` | EAN-2 add-on, ISO/IEC 15420 | A two-digit supplement, left-padded with zeros. Select parity from the numeric input modulo 4. Reject more than 2 digits. PHP draws only the first two digits even when the parity calculation includes later digits. | 20 modules. |
| `EAN5` | EAN-5 add-on, ISO/IEC 15420 | A five-digit supplement, left-padded with zeros. Reject more than 5 digits. PHP draws only the first five digits. Parity pattern chosen by `3 × (d1 + d3 + d5) + 9 × (d2 + d4)`, mod 10. | 47 modules. |
| `EAN8` | EAN-8, ISO/IEC 15420 | Digits only; empty or non-digit input fails with the numeric hint. Fewer than 7 digits get leading zeros. Fewer than 8: the mod-10 check digit is appended. 8 digits: the last must equal the computed check digit, else the wrong-check-digit error. Reject more than 8 digits. PHP uses the first 8. | 67 modules. Guard bars at both ends and in the middle are 11 units high, the 8 digit bars 7 units. The human-readable digits are split 4 and 4. |
| `EAN13` | EAN-13, ISO/IEC 15420 | Digits only; empty or non-digit input fails with the numeric hint. Fewer than 12 digits get leading zeros. Fewer than 13: the mod-10 check digit is appended. 13 digits: the last must match. Reject more than 13 digits. PHP uses the first 13. | 95 modules. Guards 11 units high, digit bars 7 units. Digits split 1, 6 and 6. |
| `UPCA` | UPC-A, ISO/IEC 15420 | Digits only. Fewer than 11 digits get leading zeros, then the check digit is appended; 12 digits are checked. Reject more than 12 digits. PHP uses the first 12. The bars are those of the EAN-13 number with a `0` in front. | 95 modules, guards 11 units high, digit bars 7 units. Digits split 1, 5, 5 and 1 (the last is the check digit). |
| `UPCE` | UPC-E, ISO/IEC 15420 | Digits only, at most 6. Reject longer input. PHP keeps the last 6 digits of longer input. For shorter input, pad with leading zeros to 6. PHP expands the digits to an 11-digit UPC-A number with number system `0` by the standard rule for the last digit, computes its mod-10 check digit, then compresses the number back to 6 digits. The compressed digits need not equal the input (for example `123` compresses back to `000120`). | 51 modules. Guards 11 units high, digit bars 7 units. Digits split 1, 6 and 1. |
| `MSI` | MSI (Plessey) | Digits and uppercase `A-F`. Lowercase letters and anything else fail with the numeric hint. Empty input gives the guards only. | 12 modules per character: four bar and space pairs, each narrow (1) or wide (2). A 3-module start guard and a 4-module stop. |
| `MSI+` | MSI with check digit | As `MSI`, then one check character: the character values are weighted 2, 3, 4, 5, 6, 7, 2, 3, ... from the right, summed mod 11, and the remainder is subtracted from 11, with zero remainder yielding check value 0. A value of 10 is written as the two characters `1` and `0`. | As `MSI`. |
| `POSTNET` | POSTNET, USPS Publication 25 | Digits, with hyphens and spaces removed first. A mod-10 check digit is appended. | 5 bars per digit, each 1 module wide with a 1-module space, plus full-height frame bars at both ends: 10 modules per digit and 3 for the frame. Tall bars are 2 units high from the top, short bars 1 unit high at the bottom. Other characters make PHP fail with a division error. |
| `PLANET` | PLANET, USPS | Input as `POSTNET`. | As `POSTNET`, with the tall and short pattern of each digit reversed. |
| `RMS4CC` | Royal Mail 4-State Code | Uppercase letters and digits; lowercase is uppercased. A check character follows: the row and column sums of the character values, each mod 6. | 4 bars per character, each 1 module wide with a 1-module space: 8 modules per character, plus 3 for the start and stop bars. The four bar types are: full height (3 units), ascending (top 2 units), descending (bottom 2 units) and tracker (the middle unit). Other characters make PHP emit warnings and draw undefined bars instead of failing. |
| `KIX` | KIX, PostNL | Input as `RMS4CC`, without check character, start or stop. | As `RMS4CC` without start and stop: 8 modules per character, including a space after the last bar (section 2.8). Empty input gives a symbol of width 0. |
| `IMB` | Intelligent Mail barcode, USPS-B-3200 | A 20-digit tracking number, optionally a hyphen and a routing code of 0, 5, 9 or 11 digits. PHP converts the two parts to a 102-bit number, computes the 11-bit frame check sequence, and maps the result to 10 codewords and 65 bars as the standard describes. | 65 bars, each 1 module wide and separated by a 1-module space, of the same four types as `RMS4CC`. A routing code of another length fails. PHP does not check the tracking number's length or digits: non-digits make it throw a `ValueError`, and an empty or short number still produces bars. |
| `CODABAR` | Codabar, ANSI/AIM BC3-1995 | Digits, `-`, `$`, `:`, `/`, `.`, `+` and the letters `A-D`; lowercase is uppercased. PHP adds `A` at both ends unconditionally. The port uses caller-supplied boundary letters and rejects interior letters (ADR 0001). | Each character has 4 bars and 3 spaces from the standard's patterns. PHP includes a one-module gap after every character, including the stop. |
| `CODE11` | Code 11, Interdec | Digits and `-`. One check character always follows: character values (dash is 10) weighted 1 to 10 from the right, mod 11. When the input has at least 11 characters, the second check character uses the original data and first check character, weighted 1 to 9 from the right, modulo 11. A check value of 10 is written as a dash. Start and stop patterns are added. | 3 bars per character with narrow (1) or wide (2) elements and a one-module gap. The stop and its trailing gap are specified in section 2.8. |
| `PHARMA` | Pharmacode, Laetus | The value is the sum of bar weights, counted from the right starting at position 0. A narrow bar contributes 2 raised to its position and a wide bar contributes twice that value. Narrow bars are 1 module, wide bars 3 modules. The 2-module gap appears only between bars. | PHP does not check a range: any positive number encodes, and zero, a negative number or non-numeric input gives a symbol of width 0. |
| `PHARMA2T` | Pharmacode Two-Track, Laetus | A bijective base-3 value uses digits 1, 2 and 3, with the highest place value at the left. A lower-half bar represents 1, an upper-half bar 2, and a full-height bar 3. | 1-module bars with 1-module gaps on a 2-unit grid. Zero, empty or non-numeric input makes PHP loop forever: a port must reject it. |

For EAN-8, EAN-13, UPC-A and UPC-E, compute the retail check digit over the data digits.
Multiply the rightmost data digit by 3, then alternate weights 1 and 3 moving left. The check digit
is the smallest digit that makes the resulting sum divisible by 10.

In GS1-128, the parentheses delimit fields and are absent from the encoded data. Each field's
identifier and value are processed together in two-character groups, with a final singleton if needed.
PHP uses Code C for digit pairs, Code B for printable single characters, and Code A for control
characters it can encode. The active code set carries across field separators and changes only when
needed. Treat malformed fields and unsupported bytes as typed errors. The length rules do not
validate field contents such as dates or a GTIN's own check digit.

Code 93 can use base symbols for dollar, percent, plus and slash. To match PHP for these four
data characters, use their Full ASCII shift pairs and include the expanded symbols in both
checksums. The `c93-svg-shifted-punctuation` fixture pins this choice.

### 1.2 2D symbologies (3 families)

Type strings are split on `,`. Slot 0 is uppercased and dispatched. `RAW`, `RAW2`, and `TEST` appear in
upstream docblocks but are **not** dispatched and throw an unsupported-type error.

| Type syntax | Symbology | Public specification | Parameters, defaults & input rules |
| --- | --- | --- | --- |
| `QRCODE` or `QRCODE,<ec>` | QR Code Model 2 | ISO/IEC 18004 | `<ec>` is `L` (default), `M`, `Q`, or `H`. Rejects empty input. Accepts arbitrary bytes up to v40 capacity, including the two literal bytes `0x5C 0x30` (backslash and zero), a single zero digit, and a raw NUL byte. PHP rejects the literal pair. **PHP quirks:** `<ec>` is checked case-sensitively before uppercasing, so `QRCODE,h` and unknown values like `QRCODE,X` silently fall back to `L`. **PHP nondeterminism:** PHP randomly discards 6 of the 8 ISO mask patterns and evaluates only 2, so unseeded PHP calls are nondeterministic across runs. |
| `DATAMATRIX` | Data Matrix ECC 200 | ISO/IEC 16022 | No comma parameters. Square-first symbol sizing (up to 144×144), ASCII/C40/Text/X12/EDIFACT/Base256 compaction, Reed-Solomon ECC. Rejects empty input, literal `\0`, and oversized payloads (`> 1558` data codewords). |
| `PDF417` or `PDF417,<a>,<e>` | PDF417 | ISO/IEC 15438 | `<a>`: aspect ratio width/height (float, default `2`). `<e>`: error correction level `0..=8`, or `-1`/empty for automatic selection. Rejects empty input, literal `\0`, and payloads exceeding 925 data codewords. Each logical row is expanded vertically by 4 grid rows with a 2-module blank border on all sides in the rendered grid. |
| `PDF417,<a>,<e>,<t>,<s>,<f>,<o0>..,<o6>` | Macro PDF417 | ISO/IEC 15438:2015 Annex H | Validates the complete Macro tuple and optional fields as described below. |

**Macro PDF417.** ISO/IEC 15438:2015 Annex H defines the control block. Total, index and file ID
must be either all absent or all present. Total is 1 to 99999, index is 0 to total minus 1, and
the single-codeword file ID is 0 to 899. These parameters use ASCII decimal digits. A segment
starts its control block with codeword 928 and a two-codeword index in numeric compaction. The
next codeword is the file ID’s integer value directly. For example, codeword 1 decodes as `001`.
Standard decoders such as [ZXing’s PDF417 decoder][macro-decoder] read the file ID in this form.

Optional fields in order are file name, segment count, timestamp, sender, addressee, file size
and checksum. Empty fields are absent. Codeword 923 and the field number introduce each field.
Text fields use text compaction and accept 1 to 255 printable ASCII bytes. The other fields use
numeric compaction and accept ASCII digits, with at most 5 digits for the segment count, 10 for the
timestamp and 18 for file size and checksum. The count must equal the total when supplied. The
total is reported by the decoder only through this optional field. Add codeword 922 exactly on
the final segment.

In the comma-separated form, raw byte `0xFF` represents a comma in the file ID and optional fields.
Unescape before validation. Only text fields can contain a comma. Reject a partial Macro tuple,
optional fields without a Macro tuple and invalid field values as invalid options. PHP accepts
a text-compacted file ID, which changes the ID read by standard decoders.

[macro-decoder]: https://github.com/zxing/zxing/blob/zxing-3.5.3/core/src/main/java/com/google/zxing/pdf417/decoder/DecodedBitStreamParser.java

### 1.3 Empty input for 2 of 5

The ports must reject empty input as an invalid payload for `S25`, `S25+`, `I25` and `I25+`.
Section 2.6 records what PHP renders for those inputs.

---

## 2. Output formats and rendering contract

### 2.1 Units, defaults, and float formatting

- **1D:** `w` = width of a single narrow bar module in pixels (float or int); `h` = total barcode height in pixels (float or int).
- **2D:** `w` = width of a single module cell in pixels (int); `h` = height of a single module cell in pixels (int).
- **Padding:** a margin in pixels on all four sides. The default is 0. Reject negative padding
  as an invalid option. PHP clamps it to 0. Rendering adds the requested pixels without expanding the logical grid. The PDF417 grid
  already carries its own border. Retail text margins reserve space for digits. To provide the
  required quiet zone around the QR Code grid, leave four module widths on each side. For Data Matrix
  leave one module width on each side. [GS1 guidance on quiet zones](https://ref.gs1.org/guidelines/2d-in-retail/1.1.0/GS1-2DRetailPOS-Guideline-i1.1-r-2025-12-15#page=42)
- **Bar geometry:** A 1D symbol is a sequence of bars and spaces, each with a width in modules. Every symbol has a total width in modules, and a vertical extent of 1, 2, 3 or 11 units depending on the symbology (see the tables above). A bar's drawn height is `bar height × h ÷ vertical extent` and a bar's vertical offset is `offset × h ÷ vertical extent`.
- **Float rounding & formatting:** 1D SVG, HTML, PNG and JPEG round every bar width (modules × `w`), bar height and vertical offset to 3 decimal places, rounding halves away from zero, and print numbers without a trailing `.0` (PHP's `precision = 14`). The `x` position of a bar is the running sum of the rounded widths before it.

| Surface | Format | Default `w` | Default `h` | Default `color` | Default `showCode` | Default `bgcolor` | Extra defaults |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1D | SVG | `2` | `30` | `'black'` | `true` (12px) | transparent | `inline = false` |
| 1D | HTML | `2` | `30` | `'black'` | `0` (hidden; `true` = 12px; int = px) | transparent | — |
| 1D | PNG | `2` | `30` | `[0, 0, 0]` | `false` | `null` (transparent) | base64 PNG |
| 1D | JPG | `2` | `30` | `[0, 0, 0]` | `false` | white (`[255,255,255]`) | base64 JPEG; no retail HRI |
| 2D | SVG | `3` | `3` | `'black'` | N/A | transparent | always full XML+DOCTYPE |
| 2D | HTML | `10` | `10` | `'black'` | N/A | transparent | — |
| 2D | PNG | `3` | `3` | `[0, 0, 0]` | N/A | `null` (transparent) | base64 PNG; optional logo |

### 2.2 SVG output

- **1D SVG (`inline = false`):** Begins with `<?xml version="1.0" standalone="no"?>\n` and SVG 1.1 `<!DOCTYPE svg ...>\n`. When `inline = true`, omits those two lines.
- **Root `<svg>`:** `<svg width="<W>" height="<H>" version="1.1" xmlns="http://www.w3.org/2000/svg" shape-rendering="crispEdges">\n`.
  - 1D: `contentWidth = round(total modules × w, 3)`; `labelMargin = max(10, 6 × w)` when the code text is shown on a retail EAN/UPC symbol, else `0`; `W = contentWidth + 2 × pad + 2 × labelMargin`; `H = h + 2 × pad`.
  - 2D: `W = round(columns × w + 2 × pad, 3)` and `H = round(rows × h + 2 × pad, 3)`, for a symbol of `columns × rows` modules.
- **Bars & elements:**
  - 1D uses `\t<g id="bars" fill="<color>" stroke="none">\n`, emitting one `\t\t<rect x="..." y="..." width="..." height="..." />\n` per dark bar run. When `showCode` is true and NOT retail EAN/UPC, each bar height is reduced by `12`, and a centered `<text x="..." text-anchor="middle"  y="..." id="code" fill="<color>" font-size ="12px" >...</text>` is emitted. When retail EAN/UPC (`EAN8`, `EAN13`, `UPCA`, `UPCE`), guard bars remain full height (`h`), data bars are `round(7 * h / 11, 3)`, and split `<text>` elements are placed left, centered under left/right data zones (or single middle zone for UPC-E), and right.
  - 2D uses `\t<g id="elements" fill="<color>" stroke="none">\n`, emitting one `\t\t<rect x="..." y="..." width="<w>" height="<h>" />\n` per dark cell in row-major order (no run merging).

### 2.3 HTML output

- Root `<div style="font-size:0;position:relative;width:<W>px;height:<H>px;">\n`.
- Each dark bar (1D) or dark cell (2D) emits `<div style="background-color:<color>;width:<bw>px;height:<bh>px;position:absolute;left:<x>px;top:<y>px;">&nbsp;</div>\n`.
- For 1D non-retail `showCode`: `fontSize` is `12` when `showCode` is `true`, else `(int) showCode`. When it is not `0`, every bar's height is reduced by `fontSize + 12`, and a centred text `<div>` is placed at `bottom:<pad>px;left:<pad>px;` with width `contentWidth` and that font size.
- For 1D retail EAN/UPC `showCode`: adds `labelMargin = max(10, 6 × w)` on both sides, and emits positioned split `<div>` elements at `bottom:<pad>px` with `line-height:1`.
- 2D padding: the dark cells are offset by `pad` on both axes.

### 2.4 PNG and JPEG output

PNG and JPEG methods return base64-encoded image bytes, without a `data:` prefix.

- **Background:** PNG is transparent when `bgcolor` is `null` and filled with `bgcolor` otherwise. JPEG has no transparency and ignores `bgcolor`: the image is drawn on white.
- **Raster coordinates:** PHP's GD path truncates the canvas dimensions to integer pixels. For 1D PNG,
  truncate the scaled bar position for the left and top pixels. For the inclusive right pixel, take
  the horizontal position plus bar width minus one, then truncate. For the inclusive bottom pixel,
  take the vertical position plus bar height, then truncate. Clip edges to the canvas.
- **Text font:** The human-readable code is drawn with a built-in 7×13 bitmap font, 13 px high.
- **1D PNG with `showCode`, non-retail symbol:** Every bar is shortened by 13 px and the code is centred along the bottom.
- **Retail text:** EAN-8 has two groups of four digits. EAN-13 has a leading digit and two groups of six. UPC-A has the two outside digits and two groups of five. UPC-E has the two outside digits and one centred group of six. Formats without the retail layout print the original input.
- **1D PNG with `showCode`, retail EAN/UPC symbol:** The image gains `labelMargin = (int) max(10, 6 × w)` on both sides. Guard bars keep their full height; data bars keep the `7/11` height. The digits are drawn in the bottom 13 rows, centred under the left and right data groups, with the leading digit to the left of the bars and the check digit to the right.
- **1D JPEG:** Use PHP’s single-label layout with a zero `labelMargin` for all symbologies. With `showCode`, every bar is shortened by 13 px and the whole code is drawn as one centred string (so a UPC-A at `w = 2, h = 30, showCode = true` is 214 px wide as PNG and 190 px wide as JPEG).
- **2D PNG:** One filled rectangle per dark module. In memory the rectangle covers exactly `w × h` pixels. Its inclusive far corner is `w − 1` pixels right and `h − 1` pixels down from the first pixel. A 1 × 1 module still draws one pixel. See section 3.2 for the PHP file variant.
- **2D logo (`setLogo`):** Only 2D PNG output composites a logo. The logo's width is a fraction of the image width: `0.2` by default, clamped to `[0.05, 0.35]`. Its height keeps the source aspect ratio. PHP draws a white rectangle behind it, `pad = max(2, round(logoWidth × 0.12))` larger on each side, centred on the symbol, then the resampled logo (PNG, JPEG or GIF) on top. A logo that is missing, unreadable or undecodable is silently skipped.

### 2.5 File output (`*Path`) and URL helpers (`*Uri`)

- **Store path:** Use the configured directory. PHP uses `setStorPath()`, then
  `config('barcode.store_path')`, then the system temp directory.
- **Filename:** Default to the Laravel slug of the code for 1D or the code immediately followed
  by the full type string for 2D. Use Laravel’s lowercase, transliteration and punctuation
  conventions with `-` as the separator. For a custom name, treat both slash styles as separators,
  keep the basename and strip one trailing `.png`, `.jpg` or `.jpeg` case-insensitively. An empty
  custom name after stripping uses the default slug. Preserve safe custom stems and append the
  output format’s extension (`.png` or `.jpg`). Reject an unsafe or unusable resulting name,
  including an empty default slug, a dot segment, or a name with control characters. Shared slugs
  and basenames intentionally address the same file.
- **Writing:** Confine all writes to the configured store directory. Generate the same bytes as
  the in-memory renderer for the same symbol and options. Atomically replace the target file with
  the complete result. Return a file error if the operation fails.
- **Public location:** Join the configured public path or URL prefix and the filename, with one
  forward slash between them. Encode the filename as one URL path segment for a URI. For example,
  the fixture store has public path `/barcodes` and public URL `https://example.test/barcodes`.
  PHP’s `*Path` surface returns the public path. A filesystem path returned by a native
  storage API identifies the same file on disk.

### 2.6 Standard and Interleaved 2 of 5 runs

The sequences below give widths in modules, from left to right, alternating bar and space
and starting with a bar. They were measured from the SVG rectangle widths and positions and
the overall SVG width at one pixel per module. All bars are full height.

**S25 and S25+.** The start is `2, 1, 2, 1, 1, 1` (8 modules). The stop is
`2, 1, 1, 1, 2` (7 modules) and ends at the right edge of the symbol. Each digit takes
14 modules and has three 1-module bars and two 3-module bars. Each bar is followed by a
1-module space, including the last bar of each digit. That final space is the entire gap
before the next digit or the stop. The narrow-to-wide ratio is 1:3 in the data and 1:2 in
the guards. All ten digit patterns and their spacing match Zint's Industrial 2 of 5.
Zint uses 3-module bars in the corresponding guard positions, giving 10-module start and
9-module stop patterns. [Zint Industrial 2 of 5 reference][zint-industrial]

**I25 and I25+.** The start is `1, 1, 1, 1` (4 modules). The stop is `2, 1, 1, 1`
(5 modules). The visible stop consists of a 2-module bar, a 1-module space and a 1-module
bar. The final 1-module blank is part of the stop and counts toward the symbol width even
with zero padding. Each digit pair has 14 modules. The first digit gives five bars and the
second gives the five alternating spaces, with three narrow and two wide elements per digit.
The wide data bars, wide data spaces and first stop bar all measure 2 modules, so the
narrow-to-wide ratio is 1:2 throughout. The wide positions for each digit match Zint's
Interleaved 2 of 5, which uses a 1:3 ratio. The pairs are consecutive with no extra gap.
[Zint Interleaved 2 of 5 reference][zint-interleaved]

In PHP, empty input produces only the start and stop for `S25` and `I25`, for widths of 15
and 9 modules respectively. For `S25+` and `I25+`, PHP encodes `00` between the guards.
The check digit is zero and the leading zero makes the digit count even. The ports deliberately
reject all four inputs as invalid payloads (sections 1.3 and 3.2).

PHP dispatches only `S25`, `S25+`, `I25` and `I25+` in this family. Matrix, IATA, Data
Logic, ITF-14, Leitcode and Identcode have no separate types. The unsupported-type fixtures
also pin rejection of Zint's separate Industrial name `C25IND` and the shorthand `ITF`.

[zint-industrial]: https://github.com/zint/zint/blob/0ae2739546f26b93eb292930e83fe3d2a45f6326/backend/2of5.c
[zint-interleaved]: https://github.com/zint/zint/blob/0ae2739546f26b93eb292930e83fe3d2a45f6326/backend/2of5inter.c

### 2.7 Code 128 automatic subset switching

In automatic `C128`, track the active subset after each codeword. `SHIFT` selects the other
alphabet (A or B) for exactly the next data codeword, then the active subset resumes. Use one
`SHIFT` for an isolated byte that needs the other alphabet. If the run contains two or more bytes
that need the other alphabet, use one Code A or Code B latch for the run. Subset A is needed for
`0x00`–`0x1F` and Subset B for `0x60`–`0x7F`. In a corrected run, encode bytes shared by A and B
in the latched subset. Stay there until another byte or a Subset C digit run requires a change.
Keep the existing selection for cases that already decode correctly, and the same checksum and
stop rules for all cases.

In particular, while B is active, PHP can emit one `SHIFT` before a run of control bytes
(`0x00`–`0x1F`) and then write the rest of the run as if A remained active. For fixture
`c128-auto-svg-two-controls` the three-control run `03 04 04` becomes `03 64 64`. Both ports latch
to A for the run and encode the final `42`, which is available in A, without switching back.
The bytes recovered must be `41 42 03 04 04 42` (section 9, ADR 0001).

### 2.8 Code 11 stop and trailing spaces

The Code 11 stop has five alternating runs in modules, starting with a bar:
`1, 1, 2, 2, 1` (7 modules). PHP then leaves a 1-module blank after the last bar.
Include this gap in the symbol width even when padding is zero, for 8 modules total
from the start of the stop to the right edge. All three SVG fixtures show this layout.

KIX has no stop bar. Its one-module spaces follow each bar, including the final
data bar, for 8 modules per character. The last space is part of the symbol width,
separate from any renderer padding.

---

## 3. Errors, defects in PHP, and how a port differs

### 3.1 Errors

PHP reports unsupported types and ordinary encoding failures with `InvalidBarcodeException`.
Retail check-digit mismatches throw `WrongCheckDigitException`. Section 3.2 covers failures that
do not use these exceptions.

- **Unsupported type:** `Unsupported barcode type: <type>`, with the type exactly as given.
- **Encoding failure:** `Unable to encode barcode of type <TYPE> for the given code.` with the type uppercased, followed by one of these hints:
  - `C128A`: uppercase letters, digits, symbols and control characters are allowed, lowercase are not; use `C128B` or `C128`.
  - `C128B`: ASCII 32 to 127.
  - `C128C`: digits only in pairs; a separate hint when the count is odd.
  - `C128`: a character cannot be represented.
  - `GS1-128`: application identifiers go in parentheses (only when the code does not start with `(`), an unknown identifier, or the field's own length rule.
  - `C39`, `C39+`: the Code 39 character set; use `C39E` for extended characters.
  - `S25`, `S25+`, `I25`, `I25+`, `MSI`, `MSI+`, `EAN2`, `EAN5`, `EAN8`, `EAN13`, `UPCA`, `UPCE`, `PHARMA`, `PHARMA2T`, `POSTNET`, `PLANET`: a numeric code is required.
  - `DATAMATRIX`, `PDF417`, `QRCODE`: the payload may be empty or too long.
  - `C39E`, `C39E+`, `C93`, `CODABAR`, `CODE11`, `IMB`: no hint.

  The exact text of every hint is in the `err-*` fixtures.
- **Wrong check digit:** thrown by `EAN8`, `EAN13` and `UPCA` when the given check digit differs from the computed one.
  Both ports return a typed mismatch with the computed digit as expected and the caller’s digit as
  supplied, including zero.

### 3.2 Defects in PHP, and how a port differs

Each item is a behaviour a port should not reproduce. Record each one as a `diverged` ability in `parity.toml`, with a test showing the port's behaviour. Four of them are already decided and recorded in [`decisions/0001`](decisions/0001-keep-data-the-caller-can-read.md); the corresponding `diverged` abilities in `parity.toml` name their fixtures. Section 9 records the shared verdicts for the marked cases.

1. **Unescaped markup (`common.security.markup_escape`).** The code text and the colour go into SVG and HTML unescaped, so a code such as `<script>` or a colour such as `red;background:url(...)` injects markup. A port validates the colour against a closed grammar and escapes the code text. For ordinary codes and colours the output stays byte-identical to PHP.
2. **Unbounded sizes (`common.security.bounds`).** `w`, `h`, `padding`, the payload and the logo are not limited, so a large value can exhaust memory. A port returns an error above documented limits.
3. **Crashes instead of errors.** Several rejected inputs make PHP warn, throw a `TypeError`, `DivisionByZeroError` or `ValueError`, or (two-track Pharmacode at `0`, empty or non-numeric input) loop forever. A port returns a typed error for every invalid input.
4. **Silent failures.** An unreadable logo is skipped, a failed file write returns the payload string, and `QRCODE,X` quietly means level `L`. The port returns errors for these cases. The port accepts lowercase spelling for known QR levels, so `QRCODE,h` selects `H`.
5. **Wrong-check-digit message.** PHP prints `Expected <given> get <computed>`, with the two digits the wrong way round, and prints nothing when either digit is `0`. A port reports both digits correctly.
6. **Overdraw in written 2D PNG files.** PHP places each module at the same origin as in memory and overdraws one pixel at the right and bottom edges. This can leave dark pixels in the quiet zone or clip the extended edge at the canvas boundary. The matching Data Matrix fixtures have the same size and dark-pixel origin, with a far edge one pixel further out in the file. The port writes the same image it returns in memory.
7. **Mutable generators.** `setPadding`, `setLogo` and `setStorPath` change a shared singleton for the rest of the request. A port takes these as per-call or per-instance options.
8. **Random QR masks.** PHP draws random numbers to choose two of the eight mask patterns to score, so the same payload gives different symbols. A port scores every mask, as ISO/IEC 18004 describes.
9. **Config file and magic methods.** PHP publishes a config file and reaches its protected methods through `__call` and `__callStatic`. A port configures itself the way its framework does and exposes only typed public APIs.
10. **Codabar start and stop letters (decided).** PHP always adds an `A` at both ends and accepts letters anywhere. A port treats a letter `A` to `D` in the first or last position as that end's start or stop character, adds `A` only where it is missing, and rejects `A` to `D` anywhere else.
11. **Lowercase in Code 39 Full ASCII and Code 93 (decided).** PHP uppercases the code first, so `a` and `A` give the same bars. A port does not uppercase: it encodes lowercase with the `+` shift pair of ISO/IEC 16388 Annex A, and with the dedicated plus shift in Code 93. Plain Code 39 (`C39`, `C39+`) keeps PHP's uppercasing, because Code 39 has no lowercase.
12. **Vertical tab (decided).** PHP rejects byte `0x0B` in Code 39 Full ASCII and Code 93 because of a broken table entry. A port encodes it with the dollar shift followed by K, using Code 93's dedicated shift symbol in that symbology.
13. **Empty 2-of-5 input (decided).** Both ports must reject empty input for `S25`, `S25+`,
    `I25` and `I25+` (section 1.3). The cases in `1d_deliberate_differences.json` preserve
    the PHP SVG output described in section 2.6.

### 3.3 What "the same" means for 2D symbols

The ISO standards allow several valid symbols for one payload: QR leaves the mask to the encoder, Data Matrix leaves the choice between ASCII, C40, Text, X12, EDIFACT and Base 256, and PDF417 leaves the compaction and the error-correction level. PHP's choices are its own, and item 8 above means its QR choice is not even stable. PHP's QR encoder also picks a larger version than the standard's minimum for some payloads: 25 uppercase characters at level `L` fit version 1 by the ISO/IEC 18004 capacity table, and PHP puts them in version 2. So a 2D ability is tested on three separate claims:

1. **Renderer parity.** Given the same module grid and options, the port's SVG and HTML are byte-identical to PHP's for the shared rendering behaviour. Every successful 2D fixture carries the reference grid as `expected.grid`: `cols`, `rows`, and `rows_hex`, one string per row with the modules bit-packed from the leftmost column, most significant bit first, zero-padded to a byte.
2. **Decode parity.** An independent decoder recovers exactly the payload bytes from the port's symbol, with the requested error-correction level and parameters. Every 2D ability needs this.
3. **Matrix parity.** The port's grid equals PHP's `grid` for the same input. Optional: claim it only for the inputs where it holds.

A port whose QR mask differs from the fixtures still satisfies 1 and 2, and should not claim 3.

---

## 4. Laravel integration in PHP

- **Config:** One key, `barcode.store_path`. The published config file defaults it to the application's
  public directory. Outside Laravel the generators fall back to the system temp directory.
- **Service provider:** `register()` binds two singletons, `DNS1D` and `DNS2D`; `boot()` publishes the
  config file; `provides()` lists both bindings. Composer's Laravel auto-discovery registers the
  provider and the two facade aliases `DNS1D` and `DNS2D`.
- **Facades:** Each facade forwards to its singleton, so `setPadding`, `setLogo` and `setStorPath` called
  through a facade change that singleton for the rest of the request.
- **Documented template use:** The README shows the SVG and HTML output printed unescaped
  (`{!! ... !!}`), and the PNG and JPEG base64 strings placed in a `data:` URL.

How a Laravel for Rust package registers services and config is the implementer's design choice: follow
the framework's conventions and the `port-package` skill. This section only states what PHP does.

---

## 5. Conformance fixtures (`format_version: 1`)

The fixtures are PHP's answers to the cases in `conformance/cases/`. The format is documented in
[`conformance/README.md`](../conformance/README.md); what matters for implementation:

- **SVG and HTML** fixtures hold the exact string PHP returned. Byte-for-byte equality with these strings
  is the test of the renderers and, for 1D, of the encoders where the behaviour is shared. For a
  deliberate difference, assert the port verdict in the case notes and the linked specification.
- **PNG and JPEG** fixtures hold facts about the decoded image, not bytes: size, clear-pixel count,
  background and bar colours, bar-pixel count and bounding box, three horizontal scanlines (1D) and a
  one-sample-per-module grid (2D). Rows that cross the human-readable text are reported as `hri_band`
  and are excluded from the scanlines, because they depend on PHP's bitmap font.
- **File output** fixtures hold the public path or URL PHP built and the raster facts for the file.
  Check the stored basename, confinement and configured public location as described in section 2.5.
  Assert exact module bounds for the stored matrix PNGs in section 9.
- **Error** fixtures hold the PHP exception class and message. A case whose notes cite ADR 0001 uses
  the port expectation in the ADR. For example, each vertical-tab fixture contains a PHP exception
  and requires the port's symbol to decode to the original bytes.
- Every QR case records the random `seed` that makes PHP's mask choice reproducible. A port that selects
  a mask by the standard's scoring rule will produce a different but equally valid symbol for those
  cases: the 2D contract in section 3.3 says which comparison applies.

The generator calls only the public API of `milon/barcode` `v13.6.0` and records outputs only.

---

## 9. Deliberate differences from PHP

Sections 1–3 define the behaviour. The table covers deliberate differences and retained PHP
conventions marked in this fixture set. Retail length checks, rejection of negative padding and
Macro validation surface invalid inputs explicitly. Code 128 and QR preserve the caller’s bytes.
Storage uses safe PHP names and public locations and draws exact matrix module bounds. These
cases have no language-specific verdicts.

**Code 128 automatic mode (ADR 0001).** When one Shift would cover only the first byte of a
run that needs another subset, use the latch rule in section 2.7. For cases marked with this verdict,
verify the rendered symbol with an independent decoder and compare the payload bytes with the input.
The PHP bars remain in the fixture as evidence and are not the port’s expected bars.

### 9.1 Shared fixture verdicts

These verdicts are requirements for both ports. An invalid payload maps to Go’s
`ErrInvalidCode`, and an invalid option maps to Go’s `ErrInvalidOption`. Rust exposes
the corresponding typed errors. For stored files, the verdict gives the basename or
public URI and any raster requirement. The oracle’s `expected` values record PHP’s
observable output.

| Case | Port verdict | Reason |
| --- | --- | --- |
| `c128-auto-svg-two-controls` | Independently decode to `41 42 03 04 04 42` | PHP uses one SHIFT for three controls and decodes to `41 42 03 64 64 42`. The ports latch to A. |
| `s25-svg-guards-only` | Reject invalid payload | Empty input carries no digits. PHP emits only the 15-module guard pattern. |
| `s25-plus-svg-empty` | Reject invalid payload | A check digit cannot supply the missing payload. PHP encodes `00`. |
| `i25-svg-guards-only` | Reject invalid payload | Empty input carries no digits. PHP emits only the 9-module guard pattern. |
| `i25-plus-svg-empty` | Reject invalid payload | A check digit cannot supply the missing payload. PHP encodes `00`. |
| `ean2-svg-overlong-parity` | Reject invalid payload | EAN-2 allows at most 2 digits. PHP draws the first two but uses the whole input for parity. |
| `ean8-svg-longer-keeps-first-8` | Reject invalid payload | EAN-8 allows at most 8 digits including the check digit. PHP drops the suffix. |
| `ean13-svg-longer-keeps-first-13` | Reject invalid payload | EAN-13 allows at most 13 digits including the check digit. PHP drops the suffix. |
| `upca-svg-longer-keeps-first-12` | Reject invalid payload | UPC-A allows at most 12 digits including the check digit. PHP drops the suffix. |
| `upce-svg-long-rightmost-6` | Reject invalid payload | UPC-E accepts at most 6 data digits. PHP drops the prefix. |
| `upca-jpg-showcode-non-retail` | Match the 190 × 44 JPEG layout with one centred label | PHP’s JPEG convention keeps the full supplied code in a single text band without retail margins. |
| `c39-svg-negative-padding` | Reject invalid option | A negative margin is invalid. PHP silently clamps it to zero. |
| `pdf417-macro-svg-segment-0` | Encode file ID `001`, segment 0 of 2 and all seven supplied optional fields | One direct file-ID codeword preserves the ID across decoders. This segment has no final marker. |
| `pdf417-macro-svg-final-segment` | Encode file ID `001`, segment index 1 and the final marker | The last index requires the final marker. No optional segment count was supplied. |
| `pdf417-macro-svg-comma-escape-0xff` | Reject invalid option | The unescaped file ID `01,02` is nonnumeric. A comma in the optional filename is valid. |
| `file-1d-png-path-default-slug` | Store as `sku-1042.png` | The lowercase slug matches PHP and stays inside the store. |
| `file-1d-png-path-custom-sanitized` | Store as `label-42.png` | Discarding the directory segments confines the write and preserves the safe basename. |
| `file-1d-jpg-path-custom-jpeg-ext` | Store as `card-9.jpg` | Backslash is a directory separator for this input and JPEG supplies the final extension. |
| `file-1d-png-uri` | Return `https://example.test/barcodes/uri-1d-1.png` | The configured public prefix and PHP-compatible slug give the same URL. |
| `file-1d-jpg-uri` | Return `https://example.test/barcodes/uri-1d-2.jpg` | The configured public prefix and PHP-compatible slug give the same URL. |
| `file-2d-png-path-default-slug` | Store as `httpsexampletestitem7qrcode.png` with exact module bounds | PHP slugs the concatenated code and type. The stored raster uses the in-memory renderer. |
| `file-2d-png-path-custom-filename` | Store as `item-7.png` with exact module bounds | The safe custom basename matches PHP. The stored raster uses the in-memory renderer. |
| `file-2d-png-uri` | Return `https://example.test/barcodes/dm-uri-1datamatrix.png` with exact module bounds in the file | The PHP slug and public URL are safe. The stored raster uses the in-memory renderer. |
| `file-2d-png-path-same-symbol-in-memory` | Store as `dm-sample-12345datamatrix.png` with exact module bounds | The PHP basename is safe. Drawing exactly each module preserves the quiet zone. |
| `err-wrong-check-digit-nonzero` | Return a typed mismatch with expected 7 and supplied 1 | Separate fields put the computed and supplied digits in their correct roles. |
| `err-wrong-check-digit-zero` | Return a typed mismatch with expected 7 and supplied 0 | Zero is a supplied digit and must be reported. |
| `err-qr-literal-backslash-zero` | Encode and recover bytes `0x5C 0x30` | Backslash and zero belong to the payload. PHP rejects the pair. |

## Provenance and handover log

- **2026-12-05 — Spec writer:** Reconciled the 26 shared case verdicts with the Go specification.
  Regenerated the fixture notes and verified that all PHP results were preserved.

- **2026-12-04 — Spec writer (Session 1):** Read `milon/barcode` `v13.6.0` (commit `aff97c2d830c826313a2c435d3485479249b8747`, LGPL-3.0) to author this specification (`design/SPEC.md`), the shared Linear document `"Barcode: behaviour spec"` (`18ea8eea0fd5`), `parity.toml` (68 abilities, all `planned`), and `conformance/` (independently authored cases, public-API-only PHP generator, and PHP-generated fixtures). Wrote no implementation code and copied no upstream code or encoding tables.
- **2026-12-04 — Spec writer handoff:** Checked the linear encoding rules, rendering geometry and error cases against the pinned PHP oracle. Updated ADR 0001 in both ports and extended the shared fixture set.
- **2026-12-04 — Spec writer follow-up:** Measured the 2-of-5 runs from public PHP SVG output and pinned them in the shared fixtures.
- **Handover to Session 2 (Implementer):** Fresh session with zero exposure to `milon/barcode` PHP source or tests. Implement `laravel-rust-barcode-core` and `laravel-rust-barcode` strictly from this document, the cited public standards, permissive third-party crates, and `conformance/fixtures/`.
- **2026-12-04 — Implementer (Session 2):** Started from spec commit `4977fae`. Implementation inputs are this specification, ADR 0001, public symbology standards, permissively licensed dependencies and the supplied public API output fixtures. No upstream PHP source, tests or bundled libraries were read.
