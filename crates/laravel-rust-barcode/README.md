# laravel-rust-barcode

Linear barcodes, QR Code, Data Matrix, and PDF417 for Laravel for Rust. Community package, not affiliated with Laravel.

Register `BarcodeServiceProvider` to resolve the `Dns1d` and `Dns2d` services and enable the
default MiniJinja helpers. Enable the optional `oxblade` feature for the same helpers and
`<x-barcode />` in Blade. Use `laravel-rust-barcode-core` for the encoders and renderers without
the framework.

An independent MIT implementation of the behaviour of `milon/barcode` v13.6.0. The reference
corpus has 205 cases, including documented differences. The 2D markup tests render the PHP
reference grids, and separate decoder tests verify the Rust-generated symbols.

[Integration guide](https://github.com/bowerbird-si/laravel-rust-barcode/blob/main/docs/laravel.md) ·
[Examples and compatibility](https://github.com/bowerbird-si/laravel-rust-barcode#quick-start)
