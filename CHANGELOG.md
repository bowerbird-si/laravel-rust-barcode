# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

### Added

- Optional `oxblade` feature with Blade template helpers, a `<x-barcode />` component, and automatic
  registration alongside the Laravel Blade provider.

## [0.1.0] - 2026-12-05

### Added

- Framework-free linear barcode encoders plus QR Code, Data Matrix, and PDF417.
- SVG, HTML, and PNG rendering, with JPEG for linear barcodes and optional logos for matrix PNGs.
- Atomic image storage and Laravel services, configuration, and MiniJinja helpers.
- Conformance tests against the PHP reference corpus and independent 2D decode tests.

### Differences from PHP

- Preserve caller data where PHP changes it, reject invalid inputs explicitly, and report typed
  check-digit mismatches. The migration guide documents the differences.
