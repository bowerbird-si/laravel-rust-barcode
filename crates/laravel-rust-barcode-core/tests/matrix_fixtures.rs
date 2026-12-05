//! Test markup using the committed PHP module grids.
#![allow(clippy::unwrap_used)]

use laravel_rust_barcode_core::{Grid, GridStyle};
use serde_json::Value;

#[test]
fn svg_and_html_match_reference_grids() {
    let source = include_str!("../../../conformance/fixtures/cases/2d.json");
    let fixtures: Vec<Value> = serde_json::from_str(source).unwrap();
    let mut matched = 0;
    for fixture in fixtures {
        let Some(expected) = fixture["expected"]["output"].as_str() else {
            continue;
        };
        let grid = &fixture["expected"]["grid"];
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
        let input = &fixture["input"];
        let style = GridStyle::new()
            .module(
                input["w"].as_u64().unwrap() as u16,
                input["h"].as_u64().unwrap() as u16,
            )
            .padding(input["padding"].as_i64().unwrap_or(0) as i32)
            .color(input["color"].as_str().unwrap());
        let rendered = if fixture["method"] == "getBarcodeSVG" {
            symbol.svg(style)
        } else {
            symbol.html(style)
        };
        assert!(rendered.unwrap() == expected, "{}", fixture["id"]);
        matched += 1;
    }
    assert_eq!(matched, 27);
}

#[test]
fn qr_decodes_to_the_original_bytes_at_the_requested_level() {
    use laravel_rust_barcode_core::QrLevel;
    use quircs::EccLevel;

    let source = include_str!("../../../conformance/fixtures/cases/2d.json");
    let fixtures: Vec<Value> = serde_json::from_str(source).unwrap();
    let mut matched = 0;
    for fixture in fixtures {
        let input = &fixture["input"];
        let Some(kind) = input["type"].as_str() else {
            continue;
        };
        let (name, level) = kind.split_once(',').unwrap_or((kind, "L"));
        if !name.eq_ignore_ascii_case("QRCODE") {
            continue;
        }
        let data = if let Some(text) = input["code"].as_str() {
            text.as_bytes().to_vec()
        } else {
            let hex = input["code_hex"].as_str().unwrap();
            (0..hex.len())
                .step_by(2)
                .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
                .collect()
        };
        let level = level.parse::<QrLevel>();
        if fixture["expected"]["error_message"].is_string() || level.is_err() {
            assert!(
                level.and_then(|level| level.encode(&data)).is_err(),
                "{}",
                fixture["id"]
            );
            continue;
        }
        let level = level.unwrap();
        let symbol = level.encode(&data).unwrap();
        let decoded = decode_qr(&symbol);
        let expected_level = match level {
            QrLevel::L => EccLevel::L,
            QrLevel::M => EccLevel::M,
            QrLevel::Q => EccLevel::Q,
            QrLevel::H => EccLevel::H,
        };
        assert_eq!(decoded.payload, data, "{}", fixture["id"]);
        assert_eq!(decoded.ecc_level, expected_level, "{}", fixture["id"]);
        assert_eq!(level.encode(&data).unwrap(), symbol);
        matched += 1;
    }
    assert!(matched >= 12);
    let errors: Vec<Value> = serde_json::from_str(include_str!(
        "../../../conformance/fixtures/cases/files_and_errors.json"
    ))
    .unwrap();
    let literal = errors
        .iter()
        .find(|case| case["id"] == "err-qr-literal-backslash-zero")
        .unwrap();
    let text = literal["input"]["code"].as_str().unwrap();
    assert_eq!(decode_qr(&QrLevel::L.encode(text).unwrap()).payload, [0x5c, 0x30]);

    let bytes = [0xff, 0x00, 0x1b, 0x80];
    let decoded = decode_qr(&QrLevel::Q.encode(bytes).unwrap());
    assert_eq!(decoded.payload, bytes);
    assert_eq!(decoded.data_type, Some(quircs::DataType::Byte));
}

fn decode_qr(grid: &Grid) -> quircs::Data {
    let (cols, rows) = grid.dimensions();
    let margin = 4;
    let scale = 4;
    let width = usize::from(cols + 2 * margin) * scale;
    let height = usize::from(rows + 2 * margin) * scale;
    let mut pixels = vec![255; width * height];
    for y in 0..rows {
        for x in 0..cols {
            if grid.module(x, y) == Some(true) {
                let x = usize::from(x + margin) * scale;
                let y = usize::from(y + margin) * scale;
                for line in pixels.chunks_exact_mut(width).skip(y).take(scale) {
                    line[x..x + scale].fill(0);
                }
            }
        }
    }
    quircs::Quirc::default()
        .identify(width, height, &pixels)
        .next()
        .unwrap()
        .unwrap()
        .decode()
        .unwrap()
}

#[test]
fn data_matrix_decodes_the_fixture_payloads() {
    use laravel_rust_barcode_core::encode_data_matrix;
    use rxing::datamatrix::decoder::Decoder;

    let source = include_str!("../../../conformance/fixtures/cases/2d.json");
    let fixtures: Vec<Value> = serde_json::from_str(source).unwrap();
    let mut matched = 0;
    for fixture in fixtures {
        let input = &fixture["input"];
        if input["type"] != "DATAMATRIX" {
            continue;
        }
        let Some(text) = input["code"].as_str() else {
            continue;
        };
        let encoded = encode_data_matrix(text);
        if fixture["expected"]["error_message"].is_string() {
            assert!(encoded.is_err(), "{}", fixture["id"]);
            continue;
        }
        let encoded = encoded.unwrap();
        let bits = square_bits(&encoded);
        let decoded = Decoder::new().decode_bools(&bits).unwrap();
        assert_eq!(decoded.getText().as_bytes(), text.as_bytes(), "{}", fixture["id"]);
        matched += 1;
    }
    assert_eq!(matched, 7);

    let data = [0x80, 0x81, 0xff, 0x00, 0xfe, 0xfd, 0xfc, 0xfb, 0xfa];
    let bits = square_bits(&encode_data_matrix(data).unwrap());
    let decoded = Decoder::new().decode_bools(&bits).unwrap();
    assert_eq!(
        decoded
            .getByteSegments()
            .iter()
            .flatten()
            .copied()
            .collect::<Vec<_>>(),
        data,
    );
    assert!(encode_data_matrix(b"").is_err());
    assert!(encode_data_matrix(vec![0xff; 3117]).is_err());
}

fn square_bits(encoded: &Grid) -> Vec<Vec<bool>> {
    let (cols, rows) = encoded.dimensions();
    assert_eq!(cols, rows);
    (0..rows)
        .map(|y| (0..cols).map(|x| encoded.module(x, y).unwrap()).collect())
        .collect()
}

#[test]
fn grid_rejects_negative_padding() {
    use laravel_rust_barcode_core::RenderError;
    let grid = Grid::from_packed(1, 1, &[0x80]).unwrap();
    let style = GridStyle::new().padding(-1);
    assert_eq!(grid.svg(style), Err(RenderError::NegativePadding));
    assert_eq!(grid.html(style), Err(RenderError::NegativePadding));
}

#[test]
fn pdf417_independent_decode_preserves_payload_and_macro_fields() {
    use laravel_rust_barcode_core::{EncodeError, Pdf417Options};
    use rxing::{RXingResultMetadataType, RXingResultMetadataValue};

    let fixtures: Vec<Value> =
        serde_json::from_str(include_str!("../../../conformance/fixtures/cases/2d.json")).unwrap();
    let mut matched = 0;
    for fixture in fixtures {
        let input = &fixture["input"];
        let kind = if let Some(kind) = input["type"].as_str() {
            kind.as_bytes().to_vec()
        } else {
            decode_hex(input["type_hex"].as_str().unwrap())
        };
        if !kind.starts_with(b"PDF417") {
            continue;
        }
        let id = fixture["id"].as_str().unwrap();
        let options = Pdf417Options::from_type_bytes(&kind);
        if id == "pdf417-macro-svg-comma-escape-0xff" {
            assert!(matches!(options, Err(EncodeError::InvalidOption)));
            continue;
        }
        let data = if let Some(text) = input["code"].as_str() {
            text.as_bytes().to_vec()
        } else {
            decode_hex(input["code_hex"].as_str().unwrap())
        };
        let grid = options.unwrap().encode(&data).unwrap();
        let result = decode_pdf417(&grid);
        assert_eq!(result.getText().as_bytes(), data, "{id}");
        let metadata = result.getRXingResultMetadata();
        if let Some(level) = kind.split(|&byte| byte == b',').nth(2) {
            assert_eq!(
                metadata.get(&RXingResultMetadataType::ERROR_CORRECTION_LEVEL),
                Some(&RXingResultMetadataValue::ErrorCorrectionLevel(
                    std::str::from_utf8(level).unwrap().to_owned()
                )),
                "{id}",
            );
        }
        if id.starts_with("pdf417-macro-") {
            let Some(RXingResultMetadataValue::Pdf417ExtraMetadata(fields)) =
                metadata.get(&RXingResultMetadataType::PDF417_EXTRA_METADATA)
            else {
                panic!("{id} has no macro metadata");
            };
            assert_eq!(fields.getFileId(), "001");
            if id == "pdf417-macro-svg-segment-0" {
                assert_eq!(fields.getSegmentIndex(), 0);
                assert!(!fields.isLastSegment());
                assert_eq!(fields.getSegmentCount(), 2);
                assert_eq!(fields.getFileName(), "doc.txt");
                assert_eq!(fields.getTimestamp(), 1700000000);
                assert_eq!(fields.getSender(), "Alice");
                assert_eq!(fields.getAddressee(), "Bob");
                assert_eq!(fields.getFileSize(), 512);
                assert_eq!(fields.getChecksum(), 99);
            } else {
                assert_eq!(fields.getSegmentIndex(), 1);
                assert!(fields.isLastSegment());
            }
        }
        matched += 1;
    }
    assert_eq!(matched, 8);

    let grid = Pdf417Options::from_type_bytes(b"PDF417,2,2,2,0,001,file\xff1.txt")
        .unwrap()
        .encode(b"WITH COMMA")
        .unwrap();
    let result = decode_pdf417(&grid);
    let Some(RXingResultMetadataValue::Pdf417ExtraMetadata(fields)) = result
        .getRXingResultMetadata()
        .get(&RXingResultMetadataType::PDF417_EXTRA_METADATA)
    else {
        panic!("no macro metadata")
    };
    assert_eq!(fields.getFileName(), "file,1.txt");
}

fn decode_hex(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
        .collect()
}

fn decode_pdf417(grid: &Grid) -> rxing::RXingResult {
    use rxing::{BinaryBitmap, RGBLuminanceSource, Reader, common::HybridBinarizer, pdf417::PDF417Reader};
    let (cols, rows) = grid.dimensions();
    let scale = 2;
    let width = usize::from(cols) * scale + 16;
    let height = usize::from(rows) * scale + 16;
    let mut pixels = vec![0xffffff; width * height];
    for y in 0..rows {
        for x in 0..cols {
            if grid.module(x, y) == Some(true) {
                let x = usize::from(x) * scale + 8;
                let y = usize::from(y) * scale + 8;
                for line in pixels.chunks_exact_mut(width).skip(y).take(scale) {
                    line[x..x + scale].fill(0);
                }
            }
        }
    }
    let source = RGBLuminanceSource::new_with_width_height_pixels(width, height, &pixels).unwrap();
    PDF417Reader::new()
        .decode(&mut BinaryBitmap::new(HybridBinarizer::new(source)))
        .unwrap()
}
