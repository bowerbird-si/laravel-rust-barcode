# Migrating from PHP

This page lists each milon/barcode call and its Rust equivalent, for code moving from PHP.

| PHP | Rust |
| --- | --- |

## Data encoding differences

- Codabar keeps start and stop letters you supply. It uses `A` for a missing letter at either end
  and rejects letters `A` through `D` inside the data.
- Code 39 Full ASCII (`C39E`, `C39E+`) and Code 93 (`C93`) preserve lowercase letters and encode
  the vertical tab (`0x0B`).
