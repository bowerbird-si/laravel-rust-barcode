# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.5.0] - 2026-12-27

Requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Migration from 0.4
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
laravel-rust-barcode = "0.4"
```

After:

```toml
[dependencies]
oxblade = "0.9"
laravel-rust = "0.7"
laravel-rust-barcode = "0.5"
```

If you use only `laravel-rust-barcode-core`, update it to `"0.5"`. The core crate remains independent of Laravel.

## [0.4.0] - 2026-12-22

Requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.3

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
laravel-rust-barcode = "0.3"
```

After:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
laravel-rust-barcode = "0.4"
```

If you use only `laravel-rust-barcode-core`, update it to `"0.4"`. The core crate remains independent of Laravel.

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
