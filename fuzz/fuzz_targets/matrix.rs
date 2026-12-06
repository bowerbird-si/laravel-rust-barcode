#![no_main]

use std::sync::OnceLock;

use laravel_rust_barcode_core::{Grid, GridStyle, Pdf417Options, QrLevel, RenderError, encode_data_matrix};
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
                "svg" | "/svg" | "g" | "/g" | "rect" | "div" | "/div" | "?xml" | "!DOCTYPE"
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
        assert!(markup.ends_with("</svg>\n"));
        assert!(markup.contains(&format!("fill=\"{color}\"")));
    } else {
        assert!(markup.starts_with("<div ") && markup.ends_with("</div>\n"));
        if markup.contains("background-color:") {
            assert!(markup.contains(&format!("background-color:{color};")));
        }
    }
}

fn check_color(grid: &Grid, color: &str) {
    let style = GridStyle::new().color(color);
    let svg = grid.svg(style);
    let inline = grid.svg_inline(style);
    let html = grid.html(style);
    match svg {
        Ok(markup) => assert_safe_markup(&markup, color, true),
        Err(RenderError::Color) => assert!(!is_valid_color(color)),
        Err(_) => {}
    }
    match inline {
        Ok(markup) => {
            assert!(markup.starts_with("<svg "));
            assert_safe_markup(&markup, color, true);
        }
        Err(RenderError::Color) => assert!(!is_valid_color(color)),
        Err(_) => {}
    }
    match html {
        Ok(markup) => assert_safe_markup(&markup, color, false),
        Err(RenderError::Color) => assert!(!is_valid_color(color)),
        Err(_) => {}
    }
}

fn fallback_grid() -> &'static Grid {
    static GRID: OnceLock<Grid> = OnceLock::new();
    GRID.get_or_init(|| Grid::from_packed(1, 1, &[0x80]).expect("valid 1x1 grid"))
}

fuzz_target!(|input: &[u8]| {
    let Some((&selector, bytes)) = input.split_first() else {
        return;
    };
    let grid = if selector < 4 {
        [QrLevel::L, QrLevel::M, QrLevel::Q, QrLevel::H][usize::from(selector)]
            .encode(bytes)
            .ok()
    } else if selector == 4 {
        let split = bytes.iter().position(|&byte| byte == 0).unwrap_or(bytes.len());
        let (level, data) = bytes.split_at(split);
        std::str::from_utf8(level)
            .ok()
            .and_then(|text| text.parse::<QrLevel>().ok())
            .and_then(|qr| qr.encode(data.get(1..).unwrap_or_default()).ok())
    } else if selector == 5 {
        encode_data_matrix(bytes).ok()
    } else if selector == 6 {
        let split = bytes.iter().position(|&byte| byte == 0).unwrap_or(bytes.len());
        let (kind, data) = bytes.split_at(split);
        Pdf417Options::from_type_bytes(kind)
            .and_then(|options| options.encode(data.get(1..).unwrap_or_default()))
            .ok()
    } else if let Some(([x0, x1, y0, y1], packed)) = bytes.split_first_chunk::<4>() {
        Grid::from_packed(
            u16::from_le_bytes([*x0, *x1]),
            u16::from_le_bytes([*y0, *y1]),
            packed,
        )
        .ok()
    } else {
        None
    };

    if let Some(grid) = &grid {
        check_color(grid, "black");
    }

    let target = grid.as_ref().unwrap_or_else(|| fallback_grid());
    if let Some(split) = bytes.iter().position(|&byte| byte == 0) {
        if let Ok(color) = std::str::from_utf8(&bytes[split + 1..]) {
            check_color(target, color);
        }
        if let Ok(level) = std::str::from_utf8(&bytes[..split]) {
            let _ = level.parse::<QrLevel>();
        }
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        let _ = text.parse::<QrLevel>();
        check_color(target, text);
    }
});
