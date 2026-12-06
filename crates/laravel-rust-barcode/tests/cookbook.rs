//! The recipes of `docs/cookbook.md`, compiled and run. Each test is the code of one recipe, with the
//! assertions that show what it does.
#![allow(clippy::unwrap_used)]

use laravel::Application;
use laravel::container::Inject;
use laravel::http::{IntoResponse, Response};
use laravel::routing::Params;
use laravel::testing::MakesHttpRequests;
use laravel_rust_barcode::{BarcodeServiceProvider, Dns1d};
use laravel_rust_barcode_core::{
    EncodeError, GridStyle, Linear, LinearRenderOptions, Pdf417Options, QrLevel, RasterOptions, RenderError,
    encode_data_matrix,
};

type BoxResult<T> = Result<T, Box<dyn std::error::Error>>;

// Recipe 1: retail labels as SVG and PNG.

/// The SVG and PNG of a shelf label. The label shows the digits the symbol encodes, check digit included.
fn shelf_label(code: &str) -> BoxResult<(String, Vec<u8>)> {
    let symbol = Linear::Ean13.encode(code)?;
    let svg = symbol.svg(
        Some(code),
        true,
        LinearRenderOptions::new().height(60.0).padding(10.0),
    )?;
    let png = symbol.png(
        RasterOptions::default().dimensions(2.0, 60.0).padding(10.0),
        Some(code),
    )?;
    Ok((svg, png.bytes().to_vec()))
}

#[test]
fn recipe_1_ean13_and_upc_a_shelf_labels() {
    // Twelve digits: the encoder adds the check digit, so this is the label of 4006381333931.
    let (svg, png) = shelf_label("400638133393").unwrap();
    assert!(svg.starts_with("<svg width=\"234\" height=\"80\" "), "{svg}");
    assert!(svg.contains(">4</text>"));
    assert!(svg.contains(">006381</text>"));
    assert!(svg.contains(">333931</text>"));
    assert_eq!(&png[..4], b"\x89PNG");

    // Thirteen digits that include the right check digit make the same symbol.
    assert_eq!(
        Linear::Ean13.encode("4006381333931").unwrap(),
        Linear::Ean13.encode("400638133393").unwrap()
    );

    // The PNG is 190 px of bars, a 12 px label margin on each side and 10 px of padding.
    let png = Linear::Ean13
        .encode("400638133393")
        .unwrap()
        .png(
            RasterOptions::default().dimensions(2.0, 60.0).padding(10.0),
            Some("400638133393"),
        )
        .unwrap();
    assert_eq!(png.dimensions(), (234, 80));
    assert_eq!(png.mime_type(), "image/png");

    // UPC-A takes eleven or twelve digits and prints the number-system digit outside the bars.
    let upc = Linear::UpcA.encode("03600029145").unwrap();
    let svg = upc
        .svg(Some("03600029145"), true, LinearRenderOptions::new().height(60.0))
        .unwrap();
    assert!(svg.contains(">36000</text>"));
    assert!(svg.contains(">29145</text>"));
    assert_eq!(upc.width(), 95);
}

// Recipe 2: a Code 128 shipping label with its own size and colour.

fn shipping_label(reference: &str) -> BoxResult<(String, String)> {
    let symbol = Linear::Code128.encode(reference)?;
    let options = LinearRenderOptions::new()
        .module_width(1.5)
        .height(80.0)
        .padding(6.0)
        .color("#1a1a1a");
    // `false` makes a standalone file: it starts with the XML declaration.
    let svg = symbol.svg(Some(reference), false, options)?;
    let html = symbol.html(Some((reference, 14)), options)?;
    Ok((svg, html))
}

#[test]
fn recipe_2_code_128_shipping_label() {
    let (svg, html) = shipping_label("SHIP-1042").unwrap();
    let symbol = Linear::Code128.encode("SHIP-1042").unwrap();
    let width = f64::from(symbol.width()) * 1.5 + 12.0;
    assert!(svg.starts_with("<?xml version=\"1.0\" standalone=\"no\"?>"));
    assert!(
        svg.contains(&format!("<svg width=\"{width}\" height=\"92\" ")),
        "{svg}"
    );
    assert!(svg.contains("fill=\"#1a1a1a\""));
    assert!(svg.contains(">SHIP-1042</text>"));
    assert!(html.contains("background-color:#1a1a1a"));
    assert!(html.contains("font-size: 14px;"));

    // A PNG and a JPEG take pixel sizes and RGB colours. JPEG always has a white background.
    let options = RasterOptions::default()
        .dimensions(2.0, 80.0)
        .padding(10.0)
        .color([0x1a, 0x1a, 0x1a])
        .background([0xff, 0xff, 0xff]);
    let png = symbol.png(options, Some("SHIP-1042")).unwrap();
    assert_eq!(png.dimensions(), (symbol.width() * 2 + 20, 100));
    assert_eq!(png.mime_type(), "image/png");
    let jpeg = symbol.jpeg(options, Some("SHIP-1042")).unwrap();
    assert_eq!(jpeg.mime_type(), "image/jpeg");
    assert_eq!(&jpeg.bytes()[..2], b"\xff\xd8");

    // The options are checked when rendering, not when building them.
    let svg = |options: LinearRenderOptions<'_>| symbol.svg(None, true, options);
    assert_eq!(
        svg(LinearRenderOptions::new().color("rgb(0,0,0)")),
        Err(RenderError::Color)
    );
    assert_eq!(
        svg(LinearRenderOptions::new().module_width(0.0)),
        Err(RenderError::Bounds)
    );
    assert_eq!(
        svg(LinearRenderOptions::new().padding(-1.0)),
        Err(RenderError::NegativePadding)
    );
}

// Recipe 3: QR Code, Data Matrix and PDF417.

fn qr_label(url: &str) -> BoxResult<String> {
    let grid = QrLevel::M.encode(url)?;
    // 4 px modules and 16 px of padding: a four-module quiet zone on every side.
    Ok(grid.svg(GridStyle::new().module(4, 4).padding(16))?)
}

#[test]
fn recipe_3_qr_data_matrix_and_pdf417() {
    let svg = qr_label("https://example.com").unwrap();
    let grid = QrLevel::M.encode("https://example.com").unwrap();
    let (cols, rows) = grid.dimensions();
    assert_eq!(cols, rows);
    let side = u32::from(cols) * 4 + 32;
    assert!(svg.starts_with("<?xml"));
    assert!(
        svg.contains(&format!("<svg width=\"{side}\" height=\"{side}\" ")),
        "{svg}"
    );
    // The finder pattern puts a dark module in the top-left corner; outside the grid there is nothing.
    assert_eq!(grid.module(0, 0), Some(true));
    assert_eq!(grid.module(cols, 0), None);

    // The same grid as a PNG, 4 px per module.
    let png = grid
        .png(RasterOptions::default().dimensions(4.0, 4.0).padding(16.0), None)
        .unwrap();
    assert_eq!(png.dimensions(), (side, side));

    // Data Matrix for a part label is always square.
    let matrix = encode_data_matrix("LOT-2026-12-A").unwrap();
    let (cols, rows) = matrix.dimensions();
    assert_eq!(cols, rows);

    // PDF417 takes its aspect ratio and error-correction level from the PHP type string.
    let options: Pdf417Options = "PDF417,3,5".parse().unwrap();
    let manifest = options.encode("INV-2026-1042;ACME;3 PALLETS").unwrap();
    let (cols, rows) = manifest.dimensions();
    assert!(cols > 0 && rows > 0);
    assert!(manifest.svg(GridStyle::new().module(2, 2).padding(8)).is_ok());
    assert_eq!(
        "PDF417,0".parse::<Pdf417Options>().unwrap_err(),
        EncodeError::InvalidOption
    );
}

// Recipe 4: routes that return an SVG and a PNG.

async fn retail_svg(Params(code): Params<String>, barcodes: Inject<Dns1d>) -> laravel::Result<Response> {
    let svg = barcodes
        .svg(
            &code,
            "EAN13",
            true,
            false,
            LinearRenderOptions::new().height(60.0).padding(10.0),
        )
        .map_err(|_| laravel::abort(422))?;
    Ok(svg.with_headers([
        ("content-type", "image/svg+xml"),
        ("cache-control", "public, max-age=86400"),
    ]))
}

async fn shipping_png(
    Params(reference): Params<String>,
    barcodes: Inject<Dns1d>,
) -> laravel::Result<Response> {
    let image = barcodes
        .png(
            &reference,
            "C128",
            true,
            RasterOptions::default().dimensions(2.0, 80.0).padding(10.0),
        )
        .map_err(|_| laravel::abort(422))?;
    Ok(image.bytes().to_vec().with_headers([
        ("content-type", image.mime_type()),
        ("cache-control", "private, max-age=3600"),
    ]))
}

fn routed_app() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(BarcodeServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.routes(|route| {
                route.get("/retail/{code}/svg", retail_svg);
                route.get("/shipping/{reference}/png", shipping_png);
            });
        })
        .create()
}

#[tokio::test]
async fn recipe_4_serve_a_barcode_from_a_route() {
    let app = routed_app();

    let response = app.get("/retail/4006381333931/svg").await;
    response
        .assert_ok()
        .assert_header("content-type", "image/svg+xml")
        .assert_header("cache-control", "public, max-age=86400");
    assert!(response.text().starts_with("<?xml"));

    let response = app.get("/shipping/SHIP-1042/png").await;
    response
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header("cache-control", "private, max-age=3600");
    assert!(response.text().contains("PNG"));

    // A wrong check digit and a letter in an EAN-13 are both an invalid request.
    app.get("/retail/4006381333930/svg").await.assert_status(422);
    app.get("/retail/abc/svg").await.assert_status(422);

    // The service names the problem, so a handler can answer more precisely than 422.
    let barcodes = app.resolve::<Dns1d>().await;
    let error = barcodes.encode("4006381333930", "EAN13").unwrap_err();
    assert_eq!(error.to_string(), "expected check digit 1, supplied 0");
}

// Recipe 5: the template functions.

#[cfg(feature = "minijinja")]
mod templates {
    use super::*;
    use laravel::view::view;
    use serde_json::json;

    fn view_app() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_providers(|providers| {
                providers.add(BarcodeServiceProvider);
            })
            .with_views(|views, _| {
                views.namespace("cookbook", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/views"));
            })
            .create()
    }

    #[tokio::test]
    async fn recipe_5_barcodes_in_a_template() {
        view_app()
            .scope(async || {
                let order =
                    json!({ "order": { "reference": "SHIP-1042", "url": "https://example.com/o/1042" } });
                let html = view("cookbook::label", order).render().unwrap();
                let html = html.as_str();
                // One linear and one matrix symbol, as markup rather than escaped text.
                assert_eq!(html.matches("<svg ").count(), 2);
                assert!(!html.contains("&lt;svg"));
                assert!(html.contains(">SHIP-1042</text>"));
                assert!(html.contains("<p>SHIP-1042</p>"));

                // The label text is escaped before the markup is marked safe.
                let hostile = view("cookbook::reference", json!({ "reference": "<script>" }))
                    .render()
                    .unwrap();
                assert!(hostile.as_str().contains("&lt;script&gt;"));
                assert!(!hostile.as_str().contains("<script>"));

                // `barcode_html` has no label and draws divs; an invalid code is a template error.
                let retail = view("cookbook::retail", json!({ "sku": "4006381333931" }))
                    .render()
                    .unwrap();
                assert!(retail.as_str().contains("background-color:black"));
                assert!(
                    view("cookbook::retail", json!({ "sku": "abc" }))
                        .render()
                        .is_err()
                );
            })
            .await;
    }
}

// Recipe 6: inspect a symbol: its width, its grid and its check digit.

/// The check digit that completes a 12-digit EAN-13 payload.
fn ean13_check_digit(payload: &str) -> Result<u8, EncodeError> {
    if payload.len() != 12 {
        return Err(EncodeError::InvalidPayload);
    }
    // A zero in the check position is right for one payload in ten; for the others the encoder reports the digit it expected.
    match Linear::Ean13.encode(format!("{payload}0")) {
        Ok(_) => Ok(0),
        Err(EncodeError::WrongCheckDigit { expected, .. }) => Ok(expected),
        Err(other) => Err(other),
    }
}

/// Whether a scanned 13-digit value has a correct check digit.
fn is_valid_ean13(scan: &str) -> bool {
    scan.len() == 13 && Linear::Ean13.encode(scan).is_ok()
}

#[test]
fn recipe_6_inspect_widths_grids_and_check_digits() {
    assert_eq!(ean13_check_digit("400638133393"), Ok(1));
    assert_eq!(ean13_check_digit("590123412345"), Ok(7));
    assert_eq!(ean13_check_digit("4006381333"), Err(EncodeError::InvalidPayload));
    assert!(is_valid_ean13("4006381333931"));
    assert!(!is_valid_ean13("4006381333930"));

    // The encoder reports both digits.
    assert_eq!(
        Linear::Ean13.encode("4006381333930").unwrap_err(),
        EncodeError::WrongCheckDigit {
            expected: 1,
            supplied: 0
        }
    );

    // Width in narrow modules: EAN-13 and UPC-A are 95, Code 39 `A` is 48.
    assert_eq!(Linear::Ean13.encode("400638133393").unwrap().width(), 95);
    assert_eq!(Linear::Code39.encode(b"A").unwrap().width(), 48);
    assert_eq!(Linear::Code39Check.encode(b"HELLO").unwrap().width(), 128);

    // A grid's size in modules, and what it takes to print it at a given module size.
    let grid = QrLevel::M.encode(b"0123456789").unwrap();
    assert_eq!(grid.dimensions(), (21, 21));
    let (cols, rows) = grid.dimensions();
    let (module_px, quiet_modules) = (4_u32, 4_u32);
    let side = (u32::from(cols) + 2 * quiet_modules) * module_px;
    assert_eq!(side, 116);
    assert_eq!(u32::from(rows) * module_px + 2 * quiet_modules * module_px, side);
}

// The behaviour that docs/troubleshooting.md describes.

#[test]
fn the_troubleshooting_page() {
    // Short retail input is padded on the left; too long or non-digit input is rejected.
    assert_eq!(
        Linear::Ean13.encode("1").unwrap(),
        Linear::Ean13.encode("000000000001").unwrap()
    );
    assert_eq!(
        Linear::Ean13.encode("40063813339311").unwrap_err(),
        EncodeError::InvalidPayload
    );
    assert_eq!(
        Linear::Ean13.encode("40063813339A").unwrap_err(),
        EncodeError::InvalidPayload
    );

    // Names are matched without regard to ASCII case; an unknown name is `UnsupportedType`.
    assert_eq!("c128".parse::<Linear>().unwrap(), Linear::Code128);
    assert_eq!(
        "QRCODE".parse::<Linear>().unwrap_err(),
        EncodeError::UnsupportedType
    );

    // Code 39 uppercases plain letters; Code 11 takes digits and the dash.
    assert_eq!(
        Linear::Code39.encode("hello").unwrap(),
        Linear::Code39.encode("HELLO").unwrap()
    );
    assert_eq!(
        Linear::Code39.encode("a_b").unwrap_err(),
        EncodeError::InvalidPayload
    );
    assert_eq!(
        Linear::Code11.encode("12A").unwrap_err(),
        EncodeError::InvalidPayload
    );

    // Code 128 set C takes digit pairs only.
    assert_eq!(
        Linear::Code128C.encode("123").unwrap_err(),
        EncodeError::OddCode128Digits
    );
    assert!(Linear::Code128C.encode("1234").is_ok());

    // Two of five needs digits and Codabar rejects interior start and stop letters.
    assert_eq!(
        Linear::Interleaved25.encode("").unwrap_err(),
        EncodeError::InvalidPayload
    );
    assert!(Linear::Codabar.encode("A1234B").is_ok());
    assert_eq!(
        Linear::Codabar.encode("12A34").unwrap_err(),
        EncodeError::InvalidPayload
    );

    // Payload limits.
    assert_eq!(
        Linear::Code128.encode(vec![b'A'; 4097]).unwrap_err(),
        EncodeError::PayloadTooLong
    );
    assert_eq!(QrLevel::L.encode("").unwrap_err(), EncodeError::InvalidPayload);
    assert_eq!(
        QrLevel::L.encode(vec![b'1'; 7090]).unwrap_err(),
        EncodeError::PayloadTooLong
    );
    assert_eq!(
        encode_data_matrix(r"\0").unwrap_err(),
        EncodeError::InvalidPayload
    );

    // Rendering limits: a bar that would vanish under the label is `Bounds`.
    let code = Linear::Code39.encode("A").unwrap();
    assert_eq!(
        code.svg(Some("A"), true, LinearRenderOptions::new().height(10.0)),
        Err(RenderError::Bounds)
    );
    assert!(
        code.svg(None, true, LinearRenderOptions::new().height(10.0))
            .is_ok()
    );
}
