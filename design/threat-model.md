# Barcode threat model

An application may accept arbitrary payload bytes, symbology names and rendering options from a request, then display or store the generated barcode. The library treats each input as untrusted.

- Encoders check payload length before allocating. Numeric parsing uses bounded types and reports overflow. Every encoding loop must make progress or terminate with a typed error.
- SVG and HTML escape human-readable text and accept colours through a closed grammar. The library never interprets payloads as markup, paths or executable content.
- The optional Blade helpers treat template values as text, even when marked as HTML. The `<x-barcode />` component validates its rendering options and does not forward extra attributes. Only the renderer's output is emitted as raw markup.
- Raster dimensions and area must be limited before image allocation. Logo decoding must bound both source dimensions and decoded bytes.
- The application chooses the output directory. Caller-supplied filenames contribute one basename only. Writing a symbol must avoid following a destination symlink and prevent partial files from being visible.
- Symbols and human-readable labels reproduce caller data. The library does not log it or make network requests.

Fixture claims track rendered output and decoded bytes. Fuzz corpora exercise each encoder and inputs at the parser and renderer boundaries.
