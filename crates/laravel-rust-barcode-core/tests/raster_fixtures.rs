//! Test raster geometry using the fixture payloads and grids.
#![allow(clippy::unwrap_used)]

use image::{Rgba, RgbaImage};
use laravel_rust_barcode_core::{Grid, Linear, Logo, QrLevel, RasterImage, RasterOptions, RenderError};
use serde_json::Value;

#[test]
fn raster_fixtures_preserve_dimensions_colors_and_bar_geometry() {
    let groups = [
        include_str!("../../../conformance/fixtures/cases/1d_core.json"),
        include_str!("../../../conformance/fixtures/cases/1d_industrial_retail.json"),
        include_str!("../../../conformance/fixtures/cases/1d_postal.json"),
        include_str!("../../../conformance/fixtures/cases/2d.json"),
    ];
    let mut matched = 0;
    for group in groups {
        for fixture in serde_json::from_str::<Vec<Value>>(group).unwrap() {
            let input = &fixture["input"];
            let expected = &fixture["expected"];
            let id = fixture["id"].as_str().unwrap();
            let Some(mime) = expected["mime"].as_str() else {
                continue;
            };
            if input["logo"] == true {
                assert_logo_fixture(input, expected);
                matched += 1;
                continue;
            }

            let options = raster_options(input);
            let image = if expected["grid"].is_object() {
                fixture_grid(&expected["grid"]).png(options, None)
            } else {
                let Ok(kind) = input["type"].as_str().unwrap().parse::<Linear>() else {
                    continue;
                };
                let bytes = payload(input);
                let label = if input["showCode"] == true {
                    Some(std::str::from_utf8(&bytes).unwrap())
                } else {
                    None
                };
                let symbol = kind.encode(&bytes).unwrap();
                if mime == "image/jpeg" {
                    symbol.jpeg(options, label)
                } else {
                    symbol.png(options, label)
                }
            }
            .unwrap();
            assert_eq!(image.mime_type(), mime, "{id}");
            let decoded = decoded(&image);
            let width = expected["width"].as_u64().unwrap() as u32;
            let height = expected["height"].as_u64().unwrap() as u32;
            assert_eq!(decoded.dimensions(), (width, height), "{id}");
            assert_eq!(image.dimensions(), (width, height), "{id}");
            if mime == "image/png" {
                assert_png_geometry(&decoded, expected, id);
            } else if id == "upca-jpg-showcode-non-retail" {
                let hri = &expected["hri_band"];
                assert_eq!(hri, &serde_json::json!([31, 43]));
                let dark_in_band: Vec<_> = decoded
                    .enumerate_pixels()
                    .filter(|&(_, y, p)| y >= 33 && p[0] < 128)
                    .map(|(x, _, _)| x)
                    .collect();
                assert!(!dark_in_band.is_empty());
                assert!(dark_in_band.iter().all(|&x| (53..137).contains(&x)));
            }
            if mime == "image/jpeg" {
                for row in expected["scanlines"].as_object().unwrap().values() {
                    let y = row["y"].as_u64().unwrap() as u32;
                    let runs: Vec<[u32; 2]> = serde_json::from_value(row["runs"].clone()).unwrap();
                    let reference = runs
                        .into_iter()
                        .flat_map(|[dark, width]| std::iter::repeat_n(dark == 1, width as usize));
                    assert!(
                        (0..width).map(|x| decoded.get_pixel(x, y)[0] < 128).eq(reference),
                        "{id} row {y}"
                    );
                }
            }
            matched += 1;
        }
    }
    assert!(matched >= 12);
}

fn assert_logo_fixture(input: &Value, expected: &Value) {
    let grid = QrLevel::H.encode(payload(input)).unwrap();
    let options = raster_options(input);
    let plain = decoded(&grid.png(options, None).unwrap());
    // Supply a square white logo independently of PHP's generated source image.
    let mut image = std::io::Cursor::new(Vec::new());
    RgbaImage::from_pixel(8, 8, Rgba([255; 4]))
        .write_to(&mut image, image::ImageFormat::Png)
        .unwrap();
    let logo = Logo::decode(image.get_ref())
        .unwrap()
        .ratio(input["logo_width_percent"].as_f64().unwrap())
        .unwrap();
    let actual = decoded(&grid.png(options, Some(&logo)).unwrap());
    assert_eq!(actual.width() as u64, expected["width"].as_u64().unwrap());
    assert_eq!(actual.height() as u64, expected["height"].as_u64().unwrap());
    let quiet = 4 * input["w"].as_u64().unwrap() as usize;
    let width = actual.width() as usize + 2 * quiet;
    let height = actual.height() as usize + 2 * quiet;
    let mut pixels = vec![255; width * height];
    for (x, y, pixel) in actual.enumerate_pixels() {
        pixels[(y as usize + quiet) * width + x as usize + quiet] = pixel[0];
    }
    let data = quircs::Quirc::default()
        .identify(width, height, &pixels)
        .next()
        .unwrap()
        .unwrap()
        .decode()
        .unwrap();
    assert_eq!(data.payload, payload(input));
    let bounds = &expected["logo_box"];
    let left = bounds["left"].as_u64().unwrap() as u32;
    let top = bounds["top"].as_u64().unwrap() as u32;
    let width = bounds["width"].as_u64().unwrap() as u32;
    for (x, y, pixel) in actual.enumerate_pixels() {
        let in_logo = (left..left + width).contains(&x) && (top..top + width).contains(&y);
        if in_logo {
            assert_eq!(*pixel, Rgba([255; 4]));
        } else {
            assert_eq!(pixel, plain.get_pixel(x, y));
        }
    }
}

fn assert_png_geometry(decoded: &RgbaImage, expected: &Value, id: &str) {
    let color = rgba(&expected["bar_rgba"]);
    let transparent = decoded.pixels().filter(|pixel| pixel[3] == 0).count();
    if expected["hri_band"].is_null() {
        assert_eq!(
            transparent,
            expected["clear_pixel_count"].as_u64().unwrap() as usize,
            "{id}"
        );
        let mut min = [decoded.width(), decoded.height()];
        let mut max = [0, 0];
        let mut count = 0;
        for (x, y, pixel) in decoded.enumerate_pixels() {
            if *pixel == color {
                count += 1;
                min[0] = min[0].min(x);
                min[1] = min[1].min(y);
                max[0] = max[0].max(x);
                max[1] = max[1].max(y);
            }
        }
        let bbox: Vec<u32> = serde_json::from_value(expected["bar_bbox"].clone()).unwrap();
        assert_eq!([min[0], min[1], max[0], max[1]].as_slice(), bbox, "{id}");
        assert_eq!(count, expected["bar_pixel_count"].as_u64().unwrap(), "{id}");
    }
    if let Some(scanlines) = expected["scanlines"].as_object() {
        for scanline in scanlines.values() {
            let y = scanline["y"].as_u64().unwrap() as u32;
            let runs: Vec<[u8; 2]> = serde_json::from_value(scanline["runs"].clone()).unwrap();
            let expected = runs
                .into_iter()
                .flat_map(|[dark, width]| std::iter::repeat_n(dark == 1, usize::from(width)));
            let actual = (0..decoded.width()).map(|x| *decoded.get_pixel(x, y) == color);
            assert!(actual.eq(expected), "{id} row {y}");
        }
    }
}

#[test]
fn raster_handles_logo_bounds_and_linear_labels() {
    let grid = Grid::from_packed(16, 16, &[0xff; 32]).unwrap();
    let options = RasterOptions::default();
    let plain = grid.png(options, None).unwrap();
    let logo = Logo::decode(plain.bytes()).unwrap().ratio(1.0).unwrap();
    let overlaid = decoded(&grid.png(options, Some(&logo)).unwrap());
    assert_eq!(*overlaid.get_pixel(24, 24), Rgba([0, 0, 0, 255]));
    assert_eq!(*overlaid.get_pixel(14, 15), Rgba([255, 255, 255, 255]));
    assert!(matches!(Logo::decode(b"bad"), Err(RenderError::Logo)));
    assert_eq!(
        grid.png(options.dimensions(10.0, 4096.0), None),
        Err(RenderError::Bounds)
    );

    let code = Linear::Code39.encode("A").unwrap();
    let rendered = decoded(&code.png(options.background([255; 3]), Some("A")).unwrap());
    let label_band: Vec<(u32, u32)> = rendered
        .enumerate_pixels()
        .filter(|&(_, y, p)| y >= 18 && p[0] == 0)
        .map(|(x, y, _)| (x, y))
        .collect();
    assert_eq!(label_band.iter().map(|&(x, _)| x).min(), Some(44));
    assert_eq!(label_band.iter().map(|&(x, _)| x).max(), Some(49));
}

fn raster_options(input: &Value) -> RasterOptions {
    let mut options = RasterOptions::default().padding(input["padding"].as_f64().unwrap_or(0.0));
    if let (Some(w), Some(h)) = (input["w"].as_f64(), input["h"].as_f64()) {
        options = options.dimensions(w, h);
    }
    if input["color"].is_array() {
        options = options.color(serde_json::from_value(input["color"].clone()).unwrap());
    }
    if input["bgcolor"].is_array() {
        options = options.background(serde_json::from_value(input["bgcolor"].clone()).unwrap());
    }
    options
}

fn fixture_grid(grid: &Value) -> Grid {
    let cols = grid["cols"].as_u64().unwrap() as u16;
    let rows = grid["rows"].as_u64().unwrap() as u16;
    let bytes: Vec<u8> = grid["rows_hex"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|row| hex(row.as_str().unwrap()))
        .collect();
    Grid::from_packed(cols, rows, &bytes).unwrap()
}

fn payload(input: &Value) -> Vec<u8> {
    input["code"].as_str().map_or_else(
        || hex(input["code_hex"].as_str().unwrap()),
        |text| text.as_bytes().to_vec(),
    )
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&text[index..index + 2], 16).unwrap())
        .collect()
}

fn decoded(image: &RasterImage) -> RgbaImage {
    image::load_from_memory(image.bytes()).unwrap().into_rgba8()
}

fn rgba(value: &Value) -> Rgba<u8> {
    Rgba(serde_json::from_value(value.clone()).unwrap())
}
