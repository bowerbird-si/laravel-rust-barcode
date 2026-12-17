# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.3.0] - 2026-12-17

Requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Migration from 0.2

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.6"
laravel-rust = "0.3"
laravel-rust-barcode = "0.2"
```

After:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
laravel-rust-barcode = "0.3"
```

If you use only `laravel-rust-barcode-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-11

### Changed

- **Breaking:** the Laravel adapter requires `laravel-rust` 0.3 and the optional Blade integration requires `oxblade` 0.6 and `oxblade-laravel` 0.6. The core crate remains framework-free.

### Migration from 0.1

Update your adapter dependency and Laravel version together. If your application declares Blade dependencies directly, update those to 0.6 as well. If you depend directly on `laravel-rust-barcode-core`, use version 0.2.

Before:

```toml
[dependencies]
laravel-rust-barcode = "0.1"
laravel-rust = "0.2"
oxblade = ">=0.3.4, <0.4"
oxblade-laravel = ">=0.3.4, <0.4"
```

After:

```toml
[dependencies]
laravel-rust-barcode = "0.2"
laravel-rust = "0.3"
oxblade = "0.6"
oxblade-laravel = "0.6"
```

Keep `features = ["oxblade"]` on the adapter if you use Blade. MiniJinja remains the default.

## [0.1.1] - 2026-12-06

### Added

- Opt-in `oxblade` feature with `barcode_svg`, `barcode_html`, and `barcode_2d_svg` Blade helpers
  and a `<x-barcode />` component. The Laravel adapter registers them when the Blade provider is
  present. The default MiniJinja integration is unchanged.

## [0.1.0] - 2026-12-05

### Added

- Framework-free linear barcode encoders plus QR Code, Data Matrix, and PDF417.
- SVG, HTML, and PNG rendering, with JPEG for linear barcodes and optional logos for matrix PNGs.
- Atomic image storage and Laravel services, configuration, and MiniJinja helpers.
- Conformance tests against the PHP reference corpus and independent 2D decode tests.

### Differences from PHP

- Preserve caller data where PHP changes it, reject invalid inputs explicitly, and report typed
  check-digit mismatches. The migration guide documents the differences.
