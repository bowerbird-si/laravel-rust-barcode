#![no_main]

use std::{
    ffi::OsStr,
    path::{Component, Path},
    sync::OnceLock,
};

use laravel_rust_barcode_core::{Linear, RasterImage, RasterOptions, Store, StoreError};
use libfuzzer_sys::fuzz_target;
use tempfile::TempDir;

struct Fixture {
    dir: TempDir,
    store: Store,
    png: RasterImage,
    jpeg: RasterImage,
}

fn fixture() -> &'static Fixture {
    static FIXTURE: OnceLock<Fixture> = OnceLock::new();
    FIXTURE.get_or_init(|| {
        let dir = tempfile::tempdir_in("/tmp")
            .or_else(|_| tempfile::tempdir())
            .expect("create fuzz store tempdir");
        let store = Store::new(dir.path());
        let symbol = Linear::Code39.encode(b"A").expect("valid fallback symbol");
        let png = symbol.png(RasterOptions::default(), None).expect("render png");
        let jpeg = symbol.jpeg(RasterOptions::default(), None).expect("render jpeg");
        Fixture {
            dir,
            store,
            png,
            jpeg,
        }
    })
}

fn is_forbidden_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}'
        )
}

fn is_reserved_name(stem: &str) -> bool {
    let name = stem.split('.').next().unwrap_or_default().to_ascii_uppercase();
    matches!(name.as_str(), "CON" | "AUX" | "PRN" | "NUL")
        || matches!(
            name.as_bytes(),
            [b'C', b'O', b'M', b'1'..=b'9'] | [b'L', b'P', b'T', b'1'..=b'9']
        )
}

fn check_store(f: &Fixture, use_jpeg: bool, code: &str, matrix_type: Option<&str>, filename: Option<&str>) {
    let image = if use_jpeg { &f.jpeg } else { &f.png };
    let expected_ext = if use_jpeg { ".jpg" } else { ".png" };
    let result = f.store.write(image, code, matrix_type, filename);

    if let Some(custom) = filename {
        if custom.len() > 4096 || custom.chars().any(is_forbidden_char) {
            assert!(
                matches!(result, Err(StoreError::Filename)),
                "must reject control/bidi/overlong filename: {custom:?}"
            );
            return;
        }
        let base = custom.rsplit(['/', '\\']).next().unwrap_or_default();
        let stem = match base.rsplit_once('.') {
            Some((stem, ext))
                if ["png", "jpg", "jpeg"]
                    .iter()
                    .any(|kind| ext.eq_ignore_ascii_case(kind)) =>
            {
                stem
            }
            _ => base,
        };
        if !stem.is_empty()
            && (stem.ends_with(['.', ' '])
                || stem.len() > 251
                || stem
                    .chars()
                    .any(|c| matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
                || is_reserved_name(stem))
        {
            assert!(
                matches!(result, Err(StoreError::Filename)),
                "must reject unsafe stem {stem:?} from {custom:?}"
            );
            return;
        }
    }

    if let Ok(stored) = result {
        let _ = std::fs::remove_file(stored.path());
        assert_eq!(stored.path().parent(), Some(f.dir.path()));
        let name = stored.filename();
        assert!(!name.is_empty() && name.len() <= 255);
        assert!(
            name.ends_with(expected_ext),
            "filename must keep image extension {expected_ext}: {name:?}"
        );
        assert!(!name.contains(['/', '\\', '\0']));
        assert!(!name.chars().any(is_forbidden_char));
        let comps: Vec<_> = Path::new(name).components().collect();
        assert_eq!(comps, vec![Component::Normal(OsStr::new(name))]);
        let stem = &name[..name.len() - expected_ext.len()];
        assert!(!stem.is_empty() && stem.len() <= 251);
        assert!(!stem.ends_with(['.', ' ']));
        assert!(
            !stem
                .chars()
                .any(|c| matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        );
        assert!(!is_reserved_name(stem));

        let public_path = stored.public_path("/barcodes");
        assert_eq!(public_path, format!("/barcodes/{name}"));
        let uri = stored.uri("https://example.test/barcodes/");
        let suffix = uri
            .strip_prefix("https://example.test/barcodes/")
            .expect("uri prefix");
        assert!(
            suffix
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~' | b'%')),
            "unsafe byte in URI: {uri:?}"
        );
    }
}

fuzz_target!(|input: &[u8]| {
    let Some((&flags, rest)) = input.split_first() else {
        return;
    };
    let f = fixture();
    let use_jpeg = (flags & 1) != 0;
    let with_matrix = (flags & 2) != 0;
    let use_split_mode = (flags & 4) != 0;

    if !use_split_mode {
        // Direct filename mode: preserves embedded NULs, slashes, control chars, etc.
        if let Ok(custom) = std::str::from_utf8(rest) {
            check_store(
                f,
                use_jpeg,
                "CODE",
                with_matrix.then_some("QRCODE,H"),
                Some(custom),
            );
        }
        return;
    }

    if rest.len() < 2 {
        return;
    }
    let code_len = usize::from(rest[0]).min(rest.len() - 2);
    let after_code = &rest[2 + code_len..];
    let matrix_len = usize::from(rest[1]).min(after_code.len());
    let code_bytes = &rest[2..2 + code_len];
    let matrix_bytes = &after_code[..matrix_len];
    let custom_bytes = &after_code[matrix_len..];

    let (Ok(code), Ok(matrix_str), Ok(custom_str)) = (
        std::str::from_utf8(code_bytes),
        std::str::from_utf8(matrix_bytes),
        std::str::from_utf8(custom_bytes),
    ) else {
        return;
    };
    let matrix_type = with_matrix.then_some(matrix_str);
    let custom = ((flags & 8) != 0).then_some(custom_str);
    check_store(f, use_jpeg, code, matrix_type, custom);
});
