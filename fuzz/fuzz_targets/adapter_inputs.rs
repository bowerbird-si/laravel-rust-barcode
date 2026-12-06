#![no_main]

use std::sync::OnceLock;

use laravel_rust_barcode::blade;
use libfuzzer_sys::fuzz_target;
use oxblade::{
    engine::Environment,
    loader::MemoryLoader,
    value::{Value, ValueMap},
};

fn env() -> &'static Environment<MemoryLoader> {
    static ENV: OnceLock<Environment<MemoryLoader>> = OnceLock::new();
    ENV.get_or_init(|| {
        let loader = MemoryLoader::new()
            .view("barcode_2d_svg", "{{ barcode_2d_svg(code, kind) }}")
            .view("barcode_svg", "{{ barcode_svg(code, kind) }}")
            .view("barcode_html", "{{ barcode_html(code, kind) }}")
            .view(
                "component",
                r#"<x-barcode :code="code" :kind="kind" :format="format" :color="color" :onload="extra" :style="extra" />"#,
            )
            .view(
                "component_dims",
                r#"<x-barcode :code="code" :kind="kind" :format="format" :width="width" :height="height" :color="color" :onload="extra" />"#,
            );
        blade::register(Environment::builder(loader)).build()
    })
}

fn is_valid_color(color: &str) -> bool {
    if let Some(digits) = color.strip_prefix('#') {
        matches!(digits.len(), 3 | 6) && digits.bytes().all(|b| b.is_ascii_hexdigit())
    } else {
        (1..=24).contains(&color.len()) && color.bytes().all(|b| b.is_ascii_alphabetic())
    }
}

fn is_valid_qr_level(level: &str) -> bool {
    matches!(
        level.as_bytes(),
        [b'L' | b'l' | b'M' | b'm' | b'Q' | b'q' | b'H' | b'h']
    )
}

fn assert_no_markup_breakout(markup: &str) {
    let mut rest = markup;
    while let Some(open) = rest.find('<') {
        let text_before = &rest[..open];
        assert!(!text_before.contains('>'), "unescaped > in text node");
        rest = &rest[open + 1..];
        let Some(close) = rest.find('>') else {
            panic!("unclosed < tag in markup");
        };
        let tag = &rest[..close];
        assert!(!tag.contains('<'), "nested < inside tag");
        let lower = tag.to_ascii_lowercase();
        assert!(!lower.contains("onload="), "onload= inside tag: <{tag}>");
        assert!(!lower.contains("onerror="), "onerror= inside tag: <{tag}>");
        assert!(!lower.contains("javascript:"), "javascript: inside tag: <{tag}>");
        let name = tag.split_whitespace().next().unwrap_or_default();
        assert!(
            matches!(
                name,
                "svg" | "/svg" | "g" | "/g" | "rect" | "text" | "/text" | "div" | "/div"
            ),
            "unexpected tag in inline barcode markup: <{tag}>"
        );
        if name == "svg" {
            assert!(!lower.contains("style="), "forwarded style= on <svg>");
        }
        assert_eq!(
            tag.bytes().filter(|&b| b == b'"').count() % 2,
            0,
            "unbalanced quotes in tag: <{tag}>"
        );
        rest = &rest[close + 1..];
    }
    assert!(!rest.contains('>'), "unescaped > in trailing text");
}

fn assert_safe_output(markup: &str, color: Option<&str>) {
    assert!(
        (markup.starts_with("<svg ") && markup.ends_with("</svg>\n"))
            || (markup.starts_with("<div ") && markup.ends_with("</div>\n")),
        "unexpected outer markup"
    );
    assert_no_markup_breakout(markup);
    if let Some(color) = color {
        assert!(is_valid_color(color), "accepted invalid color: {color:?}");
    }
}

fn wrap_value<'a>(text: &'a str, as_html: bool) -> Value<'a> {
    if as_html {
        Value::html(text)
    } else {
        Value::string(text)
    }
}

fuzz_target!(|input: &[u8]| {
    let Some((&flags, rest)) = input.split_first() else {
        return;
    };
    let as_html = (flags & 1) != 0;
    let mut parts = rest.split(|&b| b == 0);
    let Some(code) = parts.next().and_then(|b| std::str::from_utf8(b).ok()) else {
        return;
    };
    let kind = parts
        .next()
        .and_then(|b| std::str::from_utf8(b).ok())
        .unwrap_or("QRCODE,L");
    let format = parts
        .next()
        .and_then(|b| std::str::from_utf8(b).ok())
        .unwrap_or("svg");
    let color = parts
        .next()
        .and_then(|b| std::str::from_utf8(b).ok())
        .unwrap_or("black");
    let extra = parts
        .next()
        .and_then(|b| std::str::from_utf8(b).ok())
        .unwrap_or("alert(1)");

    let env = env();

    // 1. Matrix helper: exercises services::encode_matrix (including QR level text parser).
    let mut data_2d = ValueMap::new();
    data_2d.insert("code".into(), wrap_value(code, as_html));
    data_2d.insert("kind".into(), wrap_value(kind, as_html));
    let res_2d = env.render("barcode_2d_svg", data_2d);
    if let Some((name, arg)) = kind.split_once(',')
        && name.eq_ignore_ascii_case("QRCODE")
        && !is_valid_qr_level(arg)
    {
        assert!(
            res_2d.is_err(),
            "invalid QR level option must be rejected: {kind:?}"
        );
    }
    if let Ok(markup) = res_2d {
        assert_safe_output(&markup, None);
    }

    // 2. Linear helpers: exercises services::encode_linear and SVG/HTML escaping.
    let mut data_1d = ValueMap::new();
    data_1d.insert("code".into(), wrap_value(code, as_html));
    data_1d.insert("kind".into(), wrap_value(kind, as_html));
    if let Ok(markup) = env.render("barcode_svg", data_1d.clone()) {
        assert_safe_output(&markup, None);
    }
    if let Ok(markup) = env.render("barcode_html", data_1d) {
        assert_safe_output(&markup, None);
    }

    // 3. <x-barcode /> component: exercises format, kind, QR options, color grammar, and extra attrs.
    let mut comp = ValueMap::new();
    comp.insert("code".into(), wrap_value(code, as_html));
    comp.insert("kind".into(), wrap_value(kind, as_html));
    comp.insert("format".into(), wrap_value(format, as_html));
    comp.insert("color".into(), wrap_value(color, as_html));
    comp.insert("extra".into(), wrap_value(extra, as_html));
    let res_comp = env.render("component", comp.clone());
    if !is_valid_color(color) {
        assert!(
            res_comp.is_err(),
            "component must reject invalid color: {color:?}"
        );
    }
    if let Ok(markup) = res_comp {
        assert_safe_output(&markup, Some(color));
    }

    // 4. <x-barcode /> with fuzz-controlled numeric dimensions.
    if let Some(dim_bytes) = parts.next()
        && dim_bytes.len() >= 16
    {
        let w = f64::from_le_bytes(dim_bytes[0..8].try_into().unwrap());
        let h = f64::from_le_bytes(dim_bytes[8..16].try_into().unwrap());
        comp.insert("width".into(), Value::Float(w));
        comp.insert("height".into(), Value::Float(h));
        if let Ok(markup) = env.render("component_dims", comp) {
            assert_safe_output(&markup, Some(color));
        }
    }
});
