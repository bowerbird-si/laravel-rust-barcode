//! Compare Code 39 markup with the PHP fixtures.
#![allow(clippy::unwrap_used)]
use laravel_rust_barcode_core::{Linear, LinearRenderOptions};
use serde_json::Value;

#[test]
fn svg_and_html_match_shared_code39_fixtures() {
    check_fixtures(
        include_str!("../../../conformance/fixtures/cases/1d_core.json"),
        &["C39", "C39+", "C39E", "C39E+"],
        10,
    );
}

#[test]
fn svg_and_html_match_industrial_fixtures() {
    check_fixtures(
        include_str!("../../../conformance/fixtures/cases/1d_industrial_retail.json"),
        &["S25", "S25+", "I25", "I25+", "MSI", "MSI+"],
        10,
    );
}

#[test]
fn svg_matches_code93_and_codabar_fixtures() {
    check_fixtures(
        include_str!("../../../conformance/fixtures/cases/1d_industrial_retail.json"),
        &["CODABAR", "C93"],
        3,
    );
}

fn check_fixtures(source: &str, kinds: &[&str], minimum: usize) {
    let fixtures: Vec<Value> = serde_json::from_str(source).unwrap();
    let mut matched = 0;
    for fixture in fixtures {
        let id = fixture["id"].as_str().unwrap();
        let Some(expected) = fixture["expected"]["output"].as_str() else {
            continue;
        };
        let input = &fixture["input"];
        let symbology = input["type"].as_str().unwrap();
        if !kinds.contains(&symbology) {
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
        if fixture["notes"]
            .as_str()
            .is_some_and(|notes| notes.contains("ADR 0001"))
        {
            continue; // ADR 0001.
        }
        let result = symbology.parse::<Linear>().unwrap().encode(&data);
        if matches!(
            id,
            "ean2-svg-overlong-parity"
                | "ean8-svg-longer-keeps-first-8"
                | "ean13-svg-longer-keeps-first-13"
                | "upca-svg-longer-keeps-first-12"
                | "upce-svg-long-rightmost-6"
        ) {
            assert_eq!(
                result,
                Err(laravel_rust_barcode_core::EncodeError::InvalidPayload),
                "{id}"
            );
            matched += 1;
            continue;
        }
        let symbol = result.unwrap();
        let data = std::str::from_utf8(&data).unwrap_or_default();
        let svg = fixture["method"] == "getBarcodeSVG";
        let options = LinearRenderOptions::new()
            .module_width(input["w"].as_f64().unwrap_or(2.0))
            .height(input["h"].as_f64().unwrap_or(30.0))
            .padding(input["padding"].as_f64().unwrap_or(0.0))
            .color(input["color"].as_str().unwrap_or("black"));
        let actual = if svg {
            symbol.svg(
                input["showCode"].as_bool().unwrap_or(true).then_some(data),
                input["inline"].as_bool().unwrap_or(false),
                options,
            )
        } else {
            let font = input["showCode"]
                .as_u64()
                .unwrap_or(if input["showCode"] == true { 12 } else { 0 });
            symbol.html((font != 0).then_some((data, font as u16)), options)
        };
        if id == "c39-svg-negative-padding" {
            assert_eq!(
                actual,
                Err(laravel_rust_barcode_core::RenderError::NegativePadding),
                "{id}"
            );
        } else {
            assert!(actual.unwrap() == expected, "{id}");
        }
        matched += 1;
    }
    assert!(matched >= minimum);
}

#[test]
fn rejects_bounded_input_before_encoding_or_rendering() {
    use laravel_rust_barcode_core::{EncodeError, RenderError};

    assert_eq!(
        Linear::Code39.encode(vec![b'A'; 4097]),
        Err(EncodeError::PayloadTooLong),
    );
    let symbol = Linear::Code39.encode("A").unwrap();
    for width in [f64::INFINITY, f64::NAN, -1.0, 100.001] {
        assert_eq!(
            symbol.svg(None, true, LinearRenderOptions::new().module_width(width)),
            Err(RenderError::Bounds),
        );
    }
    assert_eq!(
        symbol.html(None, LinearRenderOptions::new().padding(5000.0)),
        Err(RenderError::Bounds),
    );
}

#[test]
fn markup_escapes_text_and_rejects_color_injection() {
    use laravel_rust_barcode_core::RenderError;

    let symbol = Linear::Code39Full.encode("<&>").unwrap();
    let svg = symbol.svg(Some("<&>"), true, Default::default()).unwrap();
    let html = symbol.html(Some(("<&>", 12)), Default::default()).unwrap();
    assert!(svg.contains("&lt;&amp;&gt;</text>"));
    assert!(html.contains("&lt;&amp;&gt;</div>"));
    let options = LinearRenderOptions::new().color("red;background:url(https://example.test)");
    assert_eq!(symbol.svg(None, true, options), Err(RenderError::Color));
    assert_eq!(symbol.html(None, options), Err(RenderError::Color));
}

#[test]
fn rejects_empty_two_of_five_payloads() {
    let source = include_str!("../../../conformance/fixtures/cases/1d_deliberate_differences.json");
    let fixtures: Vec<Value> = serde_json::from_str(source).unwrap();
    let mut matched = 0;
    for fixture in fixtures {
        let input = &fixture["input"];
        let id = fixture["id"].as_str().unwrap();
        if matches!(
            id,
            "s25-svg-guards-only" | "s25-plus-svg-empty" | "i25-svg-guards-only" | "i25-plus-svg-empty"
        ) {
            let kind = input["type"].as_str().unwrap().parse::<Linear>().unwrap();
            let code = input["code"].as_str().unwrap();
            assert_eq!(
                kind.encode(code),
                Err(laravel_rust_barcode_core::EncodeError::InvalidPayload),
                "{id}"
            );
            matched += 1;
        }
    }
    assert_eq!(matched, 4);
}

#[test]
fn retail_markup_matches_fixtures_and_overlong_payloads_fail() {
    check_fixtures(
        include_str!("../../../conformance/fixtures/cases/1d_industrial_retail.json"),
        &["EAN2", "EAN5"],
        5,
    );
    check_fixtures(
        include_str!("../../../conformance/fixtures/cases/1d_core.json"),
        &["EAN8", "EAN13", "UPCA", "UPCE"],
        10,
    );
}

#[test]
fn retail_reports_computed_and_supplied_check_digits() {
    use laravel_rust_barcode_core::EncodeError;
    let fixtures: Vec<Value> = serde_json::from_str(include_str!(
        "../../../conformance/fixtures/cases/files_and_errors.json"
    ))
    .unwrap();
    let mut matched = 0;
    for fixture in fixtures {
        let supplied = match fixture["id"].as_str().unwrap() {
            "err-wrong-check-digit-nonzero" => 1,
            "err-wrong-check-digit-zero" => 0,
            _ => continue,
        };
        let input = &fixture["input"];
        let kind = input["type"].as_str().unwrap().parse::<Linear>().unwrap();
        assert_eq!(
            kind.encode(input["code"].as_str().unwrap()),
            Err(EncodeError::WrongCheckDigit {
                expected: 7,
                supplied
            }),
        );
        matched += 1;
    }
    assert_eq!(matched, 2);
}

#[test]
fn code11_matches_both_checksum_lengths_and_trailing_gap() {
    check_fixtures(
        include_str!("../../../conformance/fixtures/cases/1d_industrial_retail.json"),
        &["CODE11"],
        3,
    );
    let kind = "code11".parse::<Linear>().unwrap();
    assert_eq!(
        kind.encode(b"ABC"),
        Err(laravel_rust_barcode_core::EncodeError::InvalidPayload)
    );
}

#[test]
fn postal_and_pharma_svg_match_reference_geometry() {
    check_fixtures(
        include_str!("../../../conformance/fixtures/cases/1d_postal.json"),
        &["POSTNET", "PLANET", "RMS4CC", "KIX"],
        5,
    );
    check_fixtures(
        include_str!("../../../conformance/fixtures/cases/1d_industrial_retail.json"),
        &["PHARMA", "PHARMA2T"],
        5,
    );
    assert!(Linear::PharmaTwoTrack.encode("0").is_err());
    assert!(Linear::Rm4scc.encode("?").is_err());
}

#[test]
fn shared_code128_and_gs1_markup_matches_the_fixtures() {
    check_fixtures(
        include_str!("../../../conformance/fixtures/cases/1d_core.json"),
        &["C128", "C128A", "C128B", "C128C"],
        13,
    );
    check_fixtures(
        include_str!("../../../conformance/fixtures/cases/1d_industrial_retail.json"),
        &["GS1-128"],
        3,
    );
}

#[test]
fn intelligent_mail_matches_tracking_and_all_routing_lengths() {
    check_fixtures(
        include_str!("../../../conformance/fixtures/cases/1d_postal.json"),
        &["IMB"],
        4,
    );
    for code in [
        "",
        "01234567094987654321-123",
        "09234567094987654321",
        "a1234567094987654321",
    ] {
        assert!(Linear::Imb.encode(code).is_err());
    }
}
