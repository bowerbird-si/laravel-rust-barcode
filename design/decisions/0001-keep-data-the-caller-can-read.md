# 0001 Keep the data the caller can read

Accepted by the OSS Orchestrator on behalf of the maintainers on 4 December 2026.
This decision applies to both the Rust and Go ports.

## Context

PHP adds an `A` at each end of a Codabar symbol. For `A1234B`, it draws `AA1234BA`. It also accepts
letters `A` through `D` inside the data, where a scanner can interpret them as delimiters.

PHP uppercases the input to Code 39 Full ASCII (`C39E` and `C39E+`) and Code 93 (`C93`), so `a` and
`A` produce the same bars. PHP also rejects the vertical tab (`0x0B`) in all three modes.

In automatic Code 128, PHP sometimes uses one Shift to introduce a run of control bytes.
Code 128 applies a Shift to only the next codeword, so subsequent bytes can decode incorrectly.

## Decision

- Codabar uses a letter `A` through `D` at the first or last position as that end's delimiter. It adds
  `A` at an end without a delimiter and rejects a delimiter inside the data. A lone delimiter is
  the start character and gets an `A` stop.
- Code 39 Full ASCII keeps lowercase using the plus shift in ISO/IEC 16388 Annex A. `C39E+` computes
  its check character over the expanded sequence.
- Code 93 keeps lowercase using its dedicated plus shift followed by the corresponding uppercase
  letter. Both check characters use the expanded symbol sequence.
- For a vertical tab, both symbologies encode the dollar shift followed by `K`. Code 93 uses its
  dedicated dollar shift. Plain Code 39 (`C39` and `C39+`) retains its uppercase-only handling.

- Automatic Code 128 uses Shift only for one data codeword. A run that needs the other alphabet
  for multiple codewords uses a Code A or Code B latch and keeps the caller’s payload intact.

## Verification

The oracle fixtures record PHP's output. Cases that differ identify this decision in their notes.
Port tests verify the caller's data decodes as specified here. Use byte equality with PHP for inputs
where the contracts agree.

| Input | PHP | Ports |
| --- | --- | --- |
| Codabar `1234` | `A1234A` | `A1234A` |
| Codabar `A1234B` | `AA1234BA` | `A1234B` |
| Codabar `B1234` | `AB1234A` | `B1234A` |
| Codabar `1234D` | `A1234DA` | `A1234D` |
| Codabar `B` | `ABA` | `BA` |
| Codabar `A12B34C` | Encoded | Error |
| Code 39 Full ASCII or Code 93 with `a` | Encodes `A` | Encodes `a` |
| Code 39 Full ASCII or Code 93 with `0x0B` | Error | Encodes the vertical tab |
| Automatic Code 128 with hex `414203040442` | Decodes to `414203646442` | Decodes to `414203040442` |
