//! Generate linear and matrix barcodes in Laravel for Rust. The package follows
//! milon/barcode and provides immutable equivalents of its DNS1D and DNS2D services.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(feature = "oxblade")]
pub mod blade;
mod provider;
mod services;
#[cfg(feature = "minijinja")]
mod views;

/// Framework-free encoders, image data and rendering options.
pub use laravel_rust_barcode_core as core;
pub use provider::{BarcodeConfig, BarcodeServiceProvider};
pub use services::{BarcodeError, Dns1d, Dns2d};

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_barcode::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
