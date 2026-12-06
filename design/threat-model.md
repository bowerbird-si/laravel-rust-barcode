# Barcode threat model

An application may accept arbitrary payload bytes, symbology names and rendering options from a request, then display or store the generated barcode. The library treats each input as untrusted.

- Encoders check payload length before allocating. Numeric parsing uses bounded types and reports overflow. Every encoding loop must make progress or terminate with a typed error.
- SVG and HTML escape human-readable text and accept colours through a closed grammar. The library never interprets payloads as markup, paths or executable content.
- The optional Blade helpers treat template values as text, even when marked as HTML. The `<x-barcode />` component validates its rendering options and does not forward extra attributes. Only the renderer's output is emitted as raw markup.
- Raster dimensions and area must be limited before image allocation. Logo decoding must bound both source dimensions and decoded bytes.
- The application chooses the output directory. Caller-supplied filenames contribute one basename only. Writing a symbol must avoid following a destination symlink and prevent partial files from being visible.
- Symbols and human-readable labels reproduce caller data. The library does not log it or make network requests.

Fixture claims track rendered output and decoded bytes. Fuzz corpora exercise each encoder and inputs at the parser, renderer, adapter and storage filename boundaries.

## Fuzz verification

Verified on 2026-12-06 with `cargo +nightly-2026-11-15 fuzz run <target> -- -max_total_time=10` and committed-corpus `-runs=0` replay across all 5 targets (460,304 total executions, 79 committed seeds, 0 crashes):

| Target | Boundary covered | Committed seeds | Executions (`-max_total_time=10`) | Duration | Crashes |
| --- | --- | ---: | ---: | ---: | ---: |
| `linear` | All 31 linear encoders, `Linear::from_str`, SVG/HTML label escaping and colour grammar | 35 | 11,783 | 11 s | 0 |
| `matrix` | QR Code (levels + `QrLevel::from_str`), Data Matrix, PDF417 options, packed grids, SVG/HTML colour grammar | 12 | 1,024 | 11 s | 0 |
| `logo` | Logo decoding (dimension/byte limits) and PNG raster compositing | 1 | 187,260 | 11 s | 0 |
| `adapter_inputs` | Adapter `encode_matrix` QR option text parsing, `encode_linear`, Blade helpers (`Value::string` / `Value::html`), `<x-barcode />` props, colour grammar, extra-attribute isolation | 14 | 2,466 | 11 s | 0 |
| `store_filename` | `Store::write` basename extraction, path separators, `..`, NUL/control/bidi chars, extensions, reserved names, default slug generation, public path and URI encoding | 17 | 257,771 | 11 s | 0 |
