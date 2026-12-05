use std::{
    fmt::{self, Write as _},
    io::{self, Write as _},
    path::{Path, PathBuf},
};

use unicode_normalization::char::decompose_canonical;

use crate::RasterImage;

/// A barcode file could not be named or stored.
#[derive(Debug)]
#[non_exhaustive]
pub enum StoreError {
    /// The derived or custom basename cannot be used safely.
    Filename,
    /// The filesystem could not write or replace the file.
    Io(io::Error),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Filename => f.write_str("invalid barcode filename"),
            Self::Io(error) => write!(f, "could not store barcode: {error}"),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Filename => None,
            Self::Io(error) => Some(error),
        }
    }
}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// A configured barcode store, corresponding to PHP's `setStorPath`.
#[derive(Clone, Debug)]
pub struct Store {
    dir: PathBuf,
}

impl Store {
    /// Set the directory in which barcode files are created. It must already exist.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// Use the system temporary directory, the fallback when PHP has no configured store path.
    pub fn temporary() -> Self {
        Self::new(std::env::temp_dir())
    }

    /// Atomically store a PNG or JPEG under its PHP-compatible basename.
    ///
    /// For a two-dimensional symbol, include the full PHP type in `matrix_type`. Pass
    /// `None` for a linear symbol. The caller may supply a custom filename.
    pub fn write(
        &self,
        image: &RasterImage,
        code: &str,
        matrix_type: Option<&str>,
        filename: Option<&str>,
    ) -> Result<StoredBarcode, StoreError> {
        let extension = if image.mime_type() == "image/jpeg" {
            "jpg"
        } else {
            "png"
        };
        let name = name_for(code, matrix_type, filename, extension)?;
        let path = self.dir.join(&name);
        let mut temporary = tempfile::NamedTempFile::new_in(&self.dir)?;
        temporary.write_all(image.bytes())?;
        temporary.as_file().sync_all()?;
        temporary.persist(&path).map_err(|error| error.error)?;
        Ok(StoredBarcode { path, name })
    }
}

/// A written barcode file. Its public path and URL use caller-supplied prefixes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoredBarcode {
    path: PathBuf,
    name: String,
}

impl StoredBarcode {
    /// The path of the file on disk.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The basename, with the rendered format's extension.
    pub fn filename(&self) -> &str {
        &self.name
    }

    /// Join the basename to the configured public path, corresponding to PHP's `*Path`.
    pub fn public_path(&self, prefix: &str) -> String {
        format!("{}/{}", prefix.trim_end_matches('/'), self.name)
    }

    /// Join the percent-encoded basename to the configured URL, corresponding to PHP's `*Uri`.
    pub fn uri(&self, prefix: &str) -> String {
        let mut result = prefix.trim_end_matches('/').to_owned();
        result.push('/');
        for byte in self.name.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                result.push(char::from(byte));
            } else {
                let _ = write!(result, "%{byte:02X}");
            }
        }
        result
    }
}

fn name_for(
    code: &str,
    matrix_type: Option<&str>,
    custom: Option<&str>,
    extension: &str,
) -> Result<String, StoreError> {
    let custom = custom.unwrap_or_default();
    if custom.len() > 4096 || custom.chars().any(|c| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')) {
        return Err(StoreError::Filename);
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
    let default;
    let stem = if stem.is_empty() {
        let matrix_type = matrix_type.unwrap_or_default();
        if code.len().saturating_add(matrix_type.len()) > 8192 {
            return Err(StoreError::Filename);
        }
        default = slug(code.chars().chain(matrix_type.chars()));
        default.as_str()
    } else {
        stem
    };
    if stem.is_empty()
        || stem.len() > 251
        || stem.ends_with(['.', ' '])
        || stem
            .chars()
            .any(|c| matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        || is_reserved_name(stem)
    {
        return Err(StoreError::Filename);
    }
    Ok(format!("{stem}.{extension}"))
}

fn is_reserved_name(stem: &str) -> bool {
    let name = stem.split('.').next().unwrap_or_default().to_ascii_uppercase();
    matches!(name.as_str(), "CON" | "AUX" | "PRN" | "NUL")
        || matches!(
            name.as_bytes(),
            [b'C', b'O', b'M', b'1'..=b'9'] | [b'L', b'P', b'T', b'1'..=b'9']
        )
}

fn slug(chars: impl Iterator<Item = char>) -> String {
    let mut slug = String::new();
    let mut separator = false;
    for ch in chars {
        if ch.is_ascii_alphanumeric() {
            push_slug(&mut slug, &mut separator, &ch.to_ascii_lowercase().to_string());
        } else if ch.is_ascii_whitespace() || matches!(ch, '-' | '_') {
            separator = true;
        } else if ch == '@' {
            separator = true;
            push_slug(&mut slug, &mut separator, "at");
            separator = true;
        } else if ('\u{00c0}'..='\u{017f}').contains(&ch) && ch.is_alphabetic() {
            let ascii = match ch {
                'Æ' | 'æ' => "ae",
                'Ð' | 'ð' | 'Đ' | 'đ' => "d",
                'Ø' | 'ø' => "o",
                'Þ' | 'þ' => "th",
                'ß' => "ss",
                'Ħ' | 'ħ' => "h",
                'ı' => "i",
                'Ĳ' | 'ĳ' => "ij",
                'ĸ' => "k",
                'Ŀ' | 'ŀ' | 'Ł' | 'ł' => "l",
                'ŉ' | 'Ŋ' | 'ŋ' => "n",
                'Œ' | 'œ' => "oe",
                'Ŧ' | 'ŧ' => "t",
                'ſ' => "s",
                _ => "",
            };
            if ascii.is_empty() {
                decompose_canonical(ch, |part| {
                    if part.is_ascii_alphabetic() {
                        push_slug(&mut slug, &mut separator, &part.to_ascii_lowercase().to_string());
                    }
                });
            } else {
                push_slug(&mut slug, &mut separator, ascii);
            }
        }
    }
    slug
}

fn push_slug(slug: &mut String, separator: &mut bool, part: &str) {
    if *separator && !slug.is_empty() {
        slug.push('-');
    }
    *separator = false;
    slug.push_str(part);
}
