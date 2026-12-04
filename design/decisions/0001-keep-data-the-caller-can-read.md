# 0001: keep the data the caller can read

- **Status:** accepted
- **Date:** 2026-12-04
- **Decision by:** the OSS Orchestrator, on behalf of the maintainers
- **Shared with:** the Go port (`laravel-go-barcode`), which made the same decision first and wrote the
  first version of this record. Both ports use the same rule and the same PHP fixtures, so they do not
  diverge from each other.

## Context

Four encoders in the PHP package change or refuse data that a caller passes in good faith:

1. **Codabar** always adds an `A` at both ends of the code. A caller who supplies the start and stop
   letters that Codabar requires gets them doubled: `A1234B` is encoded as `AA1234BB`. Letters inside the
   code are accepted as ordinary characters, although Codabar defines `A` to `D` as start and stop only.
2. **Code 39 Full ASCII** (`C39E`, `C39E+`) uppercases the code before expanding it. Lowercase letters
   therefore encode as uppercase: `a` and `A` give the same bars, and a scanner reads `A`.
3. **Code 93** (`C93`) does the same, although Code 93 has lowercase letters of its own.
4. All three **reject byte `0x0B`** (vertical tab), which both standards define, because one entry of
   PHP's expansion table is broken.

In each case the barcode PHP draws does not carry what the caller wrote. Plain Code 39 (`C39`, `C39+`)
also uppercases, but Code 39 has no lowercase, so there PHP is right and this decision leaves it alone.

## Decision

1. **Codabar:** a letter `A` to `D` in the first position is the start character, and in the last
   position the stop character. `A` is added at an end only when the code does not supply one there. A
   letter `A` to `D` anywhere else is an error.
2. **Code 39 Full ASCII:** the code is not uppercased. Lowercase letters use the `+` shift pair of
   ISO/IEC 16388 Annex A.
3. **Code 93:** the code is not uppercased. Lowercase letters are native Code 93 characters.
4. **Byte `0x0B`:** encoded as the standards define it, with the `$K` shift pair.
5. **Plain Code 39:** unchanged. PHP's uppercasing is kept, because Code 39 has no lowercase letters.

| Input | PHP draws | This port draws |
| --- | --- | --- |
| `1234` | `A1234A` | `A1234A` (same bars) |
| `A1234B` | `AA1234BB` | `A1234B` |
| `B1234` | `AB1234A` | `B1234A` |
| `1234D` | `A1234DA` | `A1234D` |
| `A12B34C` | encoded | error |
| `E1234` | error | error |
| `C39E` with `a` | `A` | `a` |
| `C93` with `a` | `A` | `a` |
| `C39E` or `C93` with byte `0x0B` | error | encoded |

## Consequences

- These are deliberate differences from PHP. Each is a `diverged` ability in `parity.toml`, and the
  README's "Differences from PHP" section lists them.
- The PHP fixtures still record PHP's output for every input above. The port's tests compare against them
  and assert the difference, so a change in either direction is caught.
- A symbol that PHP produced with doubled Codabar letters still scans the same as this port's, because a
  Codabar scanner ignores everything outside the first start and the last stop.
- Nothing is reported to the PHP package for now.

## Evidence

The fixtures named by the four `diverged` abilities in `parity.toml`:
`codabar-svg-caller-start-stop-b`, `codabar-svg-caller-start-only`, `codabar-svg-caller-stop-only`,
`codabar-svg-interior-letters`, `err-codabar-invalid-letter-e`, `c39e-svg-lowercase-vs-upper`,
`c39e-svg-hello`, `c39e-svg-shift-and-symbol`, `c39e-plus-svg-lowercase`, `c39e-plus-svg-hello`,
`c93-svg-lowercase-vs-upper`, `c93-svg-hello`, `err-c39e-vt-byte`, `err-c93-vt-byte`.
