#![no_main]

use std::sync::OnceLock;

use laravel_rust_barcode_core::{Linear, LinearRenderOptions, LinearSymbol, RenderError};
use libfuzzer_sys::fuzz_target;

fn is_valid_color(color: &str) -> bool {
    if let Some(digits) = color.strip_prefix('#') {
        matches!(digits.len(), 3 | 6) && digits.bytes().all(|b| b.is_ascii_hexdigit())
    } else {
        (1..=24).contains(&color.len()) && color.bytes().all(|b| b.is_ascii_alphabetic())
    }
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
                "svg"
                    | "/svg"
                    | "g"
                    | "/g"
                    | "rect"
                    | "text"
                    | "/text"
                    | "div"
                    | "/div"
                    | "?xml"
                    | "!DOCTYPE"
            ),
            "unexpected tag in barcode markup: <{tag}>"
        );
        assert_eq!(
            tag.bytes().filter(|&b| b == b'"').count() % 2,
            0,
            "unbalanced quotes in tag: <{tag}>"
        );
        rest = &rest[close + 1..];
    }
    assert!(!rest.contains('>'), "unescaped > in trailing text");
}

fn assert_safe_markup(markup: &str, color: &str, is_svg: bool) {
    assert!(is_valid_color(color), "accepted invalid color: {color:?}");
    assert_no_markup_breakout(markup);
    if is_svg {
        assert!(markup.starts_with("<svg ") && markup.ends_with("</svg>\n"));
        assert!(markup.contains(&format!("fill=\"{color}\"")));
    } else {
        assert!(markup.starts_with("<div ") && markup.ends_with("</div>\n"));
        if markup.contains("background-color:") {
            assert!(markup.contains(&format!("background-color:{color};")));
        }
    }
}

fn check_color(symbol: &LinearSymbol, label: Option<&str>, color: &str) {
    let options = LinearRenderOptions::new().color(color);
    let svg = symbol.svg(label, true, options);
    let html = symbol.html(label.map(|text| (text, 12)), options);
    match svg {
        Ok(markup) => assert_safe_markup(&markup, color, true),
        Err(RenderError::Color) => assert!(!is_valid_color(color)),
        Err(_) => {}
    }
    match html {
        Ok(markup) => assert_safe_markup(&markup, color, false),
        Err(RenderError::Color) => assert!(!is_valid_color(color)),
        Err(_) => {}
    }
    if label.is_none() && !is_valid_color(color) {
        assert_eq!(
            symbol.svg(None, true, options),
            Err(RenderError::Color),
            "invalid color must be rejected in SVG: {color:?}"
        );
        assert_eq!(
            symbol.html(None, options),
            Err(RenderError::Color),
            "invalid color must be rejected in HTML: {color:?}"
        );
    }
}

fn fallback_symbol() -> &'static LinearSymbol {
    static SYMBOL: OnceLock<LinearSymbol> = OnceLock::new();
    SYMBOL.get_or_init(|| Linear::Code39.encode(b"A").expect("valid fallback symbol"))
}

fuzz_target!(|input: &[u8]| {
    const KINDS: [Linear; 31] = [
        Linear::Code39,
        Linear::Code39Check,
        Linear::Code39Full,
        Linear::Code39FullCheck,
        Linear::Industrial25,
        Linear::Industrial25Check,
        Linear::Interleaved25,
        Linear::Interleaved25Check,
        Linear::Msi,
        Linear::MsiCheck,
        Linear::Code93,
        Linear::Codabar,
        Linear::Ean2,
        Linear::Ean5,
        Linear::Ean8,
        Linear::Ean13,
        Linear::UpcA,
        Linear::UpcE,
        Linear::Code11,
        Linear::Postnet,
        Linear::Planet,
        Linear::Rm4scc,
        Linear::Kix,
        Linear::Pharma,
        Linear::PharmaTwoTrack,
        Linear::Code128,
        Linear::Code128A,
        Linear::Code128B,
        Linear::Code128C,
        Linear::Gs1128,
        Linear::Imb,
    ];
    if let Some((&selector, data)) = input.split_first() {
        let kind = KINDS[usize::from(selector) % KINDS.len()];
        if let Ok(symbol) = kind.encode(data) {
            let label = std::str::from_utf8(data).ok();
            check_color(&symbol, label, "black");
            if let Some(color) = label {
                check_color(&symbol, label, color);
            }
        }
        if let Some(split) = data.iter().position(|&b| b == 0) {
            let payload = &data[..split];
            if let Ok(color) = std::str::from_utf8(&data[split + 1..]) {
                let symbol = kind.encode(payload);
                let target = symbol.as_ref().unwrap_or_else(|_| fallback_symbol());
                let label = std::str::from_utf8(payload).ok();
                check_color(target, label, color);
                check_color(target, None, color);
            }
        } else if let Ok(color) = std::str::from_utf8(data) {
            check_color(fallback_symbol(), None, color);
        }
    }
    if let Ok(name) = std::str::from_utf8(input) {
        let _ = name.parse::<Linear>();
        check_color(fallback_symbol(), None, name);
    }
});
