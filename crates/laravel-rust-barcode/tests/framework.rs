//! Exercise the package in a real Laravel container.
#![allow(clippy::unwrap_used)]

use laravel::Application;
use laravel_rust_barcode::{
    BarcodeConfig, BarcodeServiceProvider, Dns1d, Dns2d,
    core::{GridStyle, LinearRenderOptions, RasterOptions},
};

#[tokio::test]
async fn provider_resolves_linear_and_matrix_services_and_configured_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_owned();
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(BarcodeServiceProvider);
        })
        .with_config(move |config, _| {
            config.app.url = "https://example.test/".to_owned();
            let barcode = config.section_mut::<BarcodeConfig>();
            barcode.store_path = Some(path);
            barcode.public_path = "/barcodes".to_owned();
        })
        .create();
    let linear = app.resolve::<Dns1d>().await;
    let raw = linear.encode(b"ABC\xF1123", "C128").unwrap();
    assert!(
        raw.svg(None, true, LinearRenderOptions::default())
            .unwrap()
            .starts_with("<svg ")
    );
    let matrix = app.resolve::<Dns2d>().await;
    let svg = linear
        .svg("ITEM-7", "c39", true, true, LinearRenderOptions::default())
        .unwrap();
    assert!(svg.starts_with("<svg "));
    let image = linear
        .png("ITEM-7", "C39", false, RasterOptions::default())
        .unwrap();
    let stored = linear.store(&image, "ITEM-7", None).unwrap();
    assert_eq!(stored.path(), dir.path().join("item-7.png"));
    assert_eq!(linear.public_path(&stored), "/barcodes/item-7.png");
    assert_eq!(linear.uri(&stored), "https://example.test/barcodes/item-7.png");
    let html = matrix.html("ITEM-7", "qrcode,H", GridStyle::default()).unwrap();
    assert!(html.contains("background-color:black"));
    let image = matrix
        .png("ITEM-7", "DATAMATRIX", RasterOptions::default(), None)
        .unwrap();
    let stored = matrix.store(&image, "ITEM-7", "DATAMATRIX", None).unwrap();
    assert_eq!(matrix.public_path(&stored), "/barcodes/item-7datamatrix.png");
    assert_eq!(std::fs::read(stored.path()).unwrap(), image.bytes());
}
