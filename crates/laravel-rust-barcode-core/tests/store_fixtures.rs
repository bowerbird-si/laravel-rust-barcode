//! Test committed file and URL verdicts with freshly rendered images.
#![allow(clippy::unwrap_used)]

use std::fs;

use laravel_rust_barcode_core::{Grid, Linear, RasterOptions, Store, StoreError};
use serde_json::Value;

#[test]
fn stored_files_match_safe_names_uris_and_in_memory_bytes() {
    let source = include_str!("../../../conformance/fixtures/cases/files_and_errors.json");
    let fixtures: Vec<Value> = serde_json::from_str(source).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    let mut matched = 0;
    for fixture in fixtures {
        let id = fixture["id"].as_str().unwrap();
        if !id.starts_with("file-") {
            continue;
        }
        let input = &fixture["input"];
        let expected = &fixture["expected"];
        let code = input["code"].as_str().unwrap();
        let kind = input["type"].as_str().unwrap();
        let mut options = RasterOptions::default()
            .dimensions(input["w"].as_f64().unwrap(), input["h"].as_f64().unwrap())
            .padding(input["padding"].as_f64().unwrap_or_default());
        if let Ok(color) = serde_json::from_value(input["color"].clone()) {
            options = options.color(color);
        }
        if let Ok(bg) = serde_json::from_value(input["bgcolor"].clone()) {
            options = options.background(bg);
        }
        let is_matrix = fixture["surface"] == "2d";
        let image = if is_matrix {
            let grid = &expected["grid"];
            let cols = grid["cols"].as_u64().unwrap() as u16;
            let rows = grid["rows"].as_u64().unwrap() as u16;
            let packed: Vec<u8> = grid["rows_hex"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|row| {
                    let hex = row.as_str().unwrap();
                    (0..hex.len())
                        .step_by(2)
                        .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
                })
                .collect();
            let symbol = Grid::from_packed(cols, rows, &packed).unwrap();
            let image = symbol.png(options, None).unwrap();
            let decoded = image::load_from_memory(image.bytes()).unwrap().into_rgba8();
            let (w, h) = (
                input["w"].as_u64().unwrap() as u32,
                input["h"].as_u64().unwrap() as u32,
            );
            let pad = input["padding"].as_u64().unwrap_or_default() as u32;
            assert_eq!(
                decoded.dimensions(),
                (u32::from(cols) * w + pad * 2, u32::from(rows) * h + pad * 2)
            );
            for (x, y, pixel) in decoded.enumerate_pixels() {
                let dark = x >= pad
                    && y >= pad
                    && (x - pad) / w < u32::from(cols)
                    && (y - pad) / h < u32::from(rows)
                    && symbol.module(((x - pad) / w) as u16, ((y - pad) / h) as u16) == Some(true);
                assert_eq!(*pixel == image::Rgba([0, 0, 0, 255]), dark, "{id} ({x}, {y})");
            }
            image
        } else {
            let symbol = kind.parse::<Linear>().unwrap().encode(code).unwrap();
            if fixture["method"].as_str().unwrap().contains("JPG") {
                symbol.jpeg(options, None).unwrap()
            } else {
                symbol.png(options, None).unwrap()
            }
        };
        let stored = store
            .write(
                &image,
                code,
                is_matrix.then_some(kind),
                input["filename"].as_str(),
            )
            .unwrap();
        assert_eq!(fs::read(stored.path()).unwrap(), image.bytes(), "{id}");
        assert_eq!(stored.path().parent(), Some(dir.path()));
        if let Some(path) = expected["path"].as_str() {
            assert_eq!(stored.public_path("/barcodes"), path, "{id}");
        }
        if let Some(uri) = expected["uri"].as_str() {
            assert_eq!(stored.uri("https://example.test/barcodes/"), uri, "{id}");
        }
        matched += 1;
    }
    assert_eq!(matched, 9);
}

#[test]
fn filenames_transliterate_latin_and_preserve_safe_custom_names() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    let image = Linear::Code39
        .encode("TEST")
        .unwrap()
        .png(RasterOptions::default(), None)
        .unwrap();
    let stored = store
        .write(&image, "Straße_Øresund Łódź 東京", None, None)
        .unwrap();
    assert_eq!(stored.filename(), "strasse-oresund-lodz.png");
    let custom = store
        .write(&image, "TEST", None, Some("dir\\Name à.jpeg"))
        .unwrap();
    assert_eq!(custom.filename(), "Name à.png");
    assert_eq!(custom.uri("/barcodes/"), "/barcodes/Name%20%C3%A0.png");
    assert!(matches!(
        store.write(&image, "東京", None, None),
        Err(StoreError::Filename)
    ));
    assert!(matches!(
        store.write(&image, "TEST", None, Some("..")),
        Err(StoreError::Filename)
    ));
    assert!(matches!(
        store.write(&image, "TEST", None, Some("a\0b")),
        Err(StoreError::Filename)
    ));
    let missing = Store::new(dir.path().join("missing"));
    assert!(matches!(
        missing.write(&image, "TEST", None, None),
        Err(StoreError::Io(_))
    ));
}

#[test]
fn storing_the_same_name_replaces_the_complete_image() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(dir.path());
    let symbol = Linear::Code39.encode("TEST").unwrap();
    let first = symbol.png(RasterOptions::default(), None).unwrap();
    let second = symbol
        .png(RasterOptions::default().color([15, 20, 35]), None)
        .unwrap();
    let previous = store.write(&first, "TEST", None, None).unwrap();
    let current = store.write(&second, "TEST", None, None).unwrap();
    assert_eq!(previous, current);
    assert_eq!(fs::read(current.path()).unwrap(), second.bytes());
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn temporary_store_writes_to_the_system_temp_directory() {
    let image = Linear::Code39
        .encode("A")
        .unwrap()
        .png(RasterOptions::default(), None)
        .unwrap();
    let reservation = tempfile::Builder::new()
        .prefix("barcode-test-")
        .suffix(".png")
        .tempfile()
        .unwrap();
    let name = reservation.path().file_name().unwrap().to_str().unwrap();
    let file = Store::temporary().write(&image, "A", None, Some(name)).unwrap();
    assert_eq!(file.path(), reservation.path());
    assert_eq!(std::fs::read(file.path()).unwrap(), image.bytes());
}

#[cfg(unix)]
#[test]
fn stored_images_remain_private_on_unix() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let image = Linear::Code39
        .encode("A")
        .unwrap()
        .png(RasterOptions::default(), None)
        .unwrap();
    let file = Store::new(dir.path()).write(&image, "A", None, None).unwrap();
    let mode = std::fs::metadata(file.path()).unwrap().permissions().mode();
    assert_eq!(mode & 0o077, 0);
}
