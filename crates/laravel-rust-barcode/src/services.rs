use crate::core::{
    EncodeError, Grid, GridStyle, Linear, LinearRenderOptions, LinearSymbol, Logo, Pdf417Options, QrLevel,
    RasterImage, RasterOptions, RenderError, Store, StoreError, StoredBarcode, encode_data_matrix,
};

/// Encoding, rendering or storage failed in a DNS1D or DNS2D service.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BarcodeError {
    /// The string did not identify a supported type.
    #[error("Unsupported barcode type: {0}")]
    UnsupportedType(String),
    /// A payload was rejected by the requested symbology.
    #[error("Unable to encode barcode of type {kind} for the given code.{hint}")]
    InvalidBarcode {
        /// The canonical name of the requested symbology.
        kind: &'static str,
        /// Additional detail, with a leading space when present.
        hint: String,
    },
    /// The requested symbology could not encode the supplied payload.
    #[error(transparent)]
    Encode(#[from] EncodeError),
    /// The requested image could not be rendered.
    #[error(transparent)]
    Render(#[from] RenderError),
    /// The rendered image could not be written.
    #[error(transparent)]
    Store(#[from] StoreError),
}

#[derive(Clone, Debug)]
pub(crate) struct Location {
    pub(crate) store: Store,
    pub(crate) public_path: String,
    pub(crate) public_url: String,
}

/// Linear barcode service, corresponding to PHP's DNS1D.
#[derive(Clone, Debug)]
pub struct Dns1d(pub(crate) Location);

impl Dns1d {
    /// Encode a linear symbol using its PHP type name.
    pub fn encode(&self, code: impl AsRef<[u8]>, kind: &str) -> Result<LinearSymbol, BarcodeError> {
        encode_linear(code.as_ref(), kind)
    }

    /// Render SVG, corresponding to PHP's `getBarcodeSVG`.
    pub fn svg(
        &self,
        code: &str,
        kind: &str,
        label: bool,
        inline: bool,
        options: LinearRenderOptions<'_>,
    ) -> Result<String, BarcodeError> {
        Ok(self
            .encode(code, kind)?
            .svg(label.then_some(code), inline, options)?)
    }

    /// Render HTML, corresponding to PHP's `getBarcodeHTML`.
    pub fn html(
        &self,
        code: &str,
        kind: &str,
        font: u16,
        options: LinearRenderOptions<'_>,
    ) -> Result<String, BarcodeError> {
        Ok(self
            .encode(code, kind)?
            .html((font != 0).then_some((code, font)), options)?)
    }

    /// Render a PNG, corresponding to PHP's `getBarcodePNG`.
    pub fn png(
        &self,
        code: &str,
        kind: &str,
        label: bool,
        options: RasterOptions,
    ) -> Result<RasterImage, BarcodeError> {
        Ok(self.encode(code, kind)?.png(options, label.then_some(code))?)
    }

    /// Render a JPEG, corresponding to PHP's `getBarcodeJPG`.
    pub fn jpeg(
        &self,
        code: &str,
        kind: &str,
        label: bool,
        options: RasterOptions,
    ) -> Result<RasterImage, BarcodeError> {
        Ok(self.encode(code, kind)?.jpeg(options, label.then_some(code))?)
    }

    /// Store the rendered file in the configured directory.
    pub fn store(
        &self,
        image: &RasterImage,
        code: &str,
        filename: Option<&str>,
    ) -> Result<StoredBarcode, BarcodeError> {
        Ok(self.0.store.write(image, code, None, filename)?)
    }

    /// Get a stored file's public path, corresponding to PHP's `*Path` methods.
    pub fn public_path(&self, file: &StoredBarcode) -> String {
        file.public_path(&self.0.public_path)
    }

    /// Get a stored file's public URL, corresponding to PHP's `*Uri` methods.
    pub fn uri(&self, file: &StoredBarcode) -> String {
        file.uri(&self.0.public_url)
    }
}

/// Matrix barcode service, corresponding to PHP's DNS2D.
#[derive(Clone, Debug)]
pub struct Dns2d(pub(crate) Location);

impl Dns2d {
    /// Encode a grid using its PHP type name and optional parameters.
    pub fn encode(&self, code: impl AsRef<[u8]>, kind: &str) -> Result<Grid, BarcodeError> {
        encode_matrix(code.as_ref(), kind)
    }

    /// Render SVG, corresponding to PHP's 2D `getBarcodeSVG`.
    pub fn svg(
        &self,
        code: impl AsRef<[u8]>,
        kind: &str,
        options: GridStyle<'_>,
    ) -> Result<String, BarcodeError> {
        Ok(self.encode(code, kind)?.svg(options)?)
    }

    /// Render HTML, corresponding to PHP's 2D `getBarcodeHTML`.
    pub fn html(
        &self,
        code: impl AsRef<[u8]>,
        kind: &str,
        options: GridStyle<'_>,
    ) -> Result<String, BarcodeError> {
        Ok(self.encode(code, kind)?.html(options)?)
    }

    /// Render a PNG with an optional logo, corresponding to PHP's 2D `getBarcodePNG`.
    pub fn png(
        &self,
        code: impl AsRef<[u8]>,
        kind: &str,
        options: RasterOptions,
        logo: Option<&Logo>,
    ) -> Result<RasterImage, BarcodeError> {
        Ok(self.encode(code, kind)?.png(options, logo)?)
    }

    /// Store the rendered file using the full type string in its default slug.
    pub fn store(
        &self,
        image: &RasterImage,
        code: &str,
        kind: &str,
        filename: Option<&str>,
    ) -> Result<StoredBarcode, BarcodeError> {
        Ok(self.0.store.write(image, code, Some(kind), filename)?)
    }

    /// Get a stored file's public path, corresponding to PHP's 2D `*Path` method.
    pub fn public_path(&self, file: &StoredBarcode) -> String {
        file.public_path(&self.0.public_path)
    }

    /// Get a stored file's public URL, corresponding to PHP's 2D `*Uri` method.
    pub fn uri(&self, file: &StoredBarcode) -> String {
        file.uri(&self.0.public_url)
    }
}

pub(crate) fn encode_linear(data: &[u8], kind: &str) -> Result<LinearSymbol, BarcodeError> {
    let kind = kind.parse::<Linear>().map_err(|_| unsupported_type(kind))?;
    kind.encode(data)
        .map_err(|error| contextualize(kind.as_str(), error))
}

pub(crate) fn encode_matrix(data: &[u8], kind: &str) -> Result<Grid, BarcodeError> {
    let (name, args) = kind
        .split_once(',')
        .map_or((kind, None), |(name, rest)| (name, Some(rest)));
    let (canonical, result) = if name.eq_ignore_ascii_case("QRCODE") {
        let level = match args {
            Some(level) => level.parse::<QrLevel>().map_err(|_| EncodeError::InvalidOption)?,
            None => QrLevel::L,
        };
        ("QRCODE", level.encode(data))
    } else if name.eq_ignore_ascii_case("DATAMATRIX") {
        if args.is_some() {
            return Err(EncodeError::InvalidOption.into());
        }
        ("DATAMATRIX", encode_data_matrix(data))
    } else if name.eq_ignore_ascii_case("PDF417") {
        ("PDF417", kind.parse::<Pdf417Options>()?.encode(data))
    } else {
        return Err(unsupported_type(kind));
    };
    result.map_err(|error| contextualize(canonical, error))
}

fn unsupported_type(kind: &str) -> BarcodeError {
    let end = kind.floor_char_boundary(256.min(kind.len()));
    BarcodeError::UnsupportedType(
        kind[..end]
            .chars()
            .map(|c| if c.is_control() { '\u{fffd}' } else { c })
            .collect(),
    )
}

fn contextualize(kind: &'static str, error: EncodeError) -> BarcodeError {
    let hint = match error {
        EncodeError::OddCode128Digits | EncodeError::Gs1Parentheses
        | EncodeError::UnknownGs1 { .. } | EncodeError::Gs1Length { .. } => error.to_string(),
        EncodeError::InvalidPayload | EncodeError::PayloadTooLong => match kind {
            "C39" | "C39+" => "CODE 39 supports digits, uppercase letters A-Z, and - . $ / + % space. Use C39E for extended characters.",
            "C128A" => "C128A supports uppercase letters, digits, symbols, and control characters; lowercase letters are not allowed. Use C128B or C128 for mixed case.",
            "C128B" => "C128B supports ASCII characters 32-127 (letters, digits, and symbols).",
            "C128C" => "C128C supports digits only (0-9), encoded in pairs. Use C128 or C128B for alphanumeric codes.",
            "C128" => "A character cannot be represented in Code 128.",
            "S25" | "S25+" | "I25" | "I25+" | "MSI" | "MSI+" | "EAN2" | "EAN5" | "EAN8" | "EAN13" | "UPCA" | "UPCE" | "PHARMA" | "PHARMA2T" | "POSTNET" | "PLANET" => "This barcode type requires a numeric code (digits only).",
            "DATAMATRIX" | "PDF417" | "QRCODE" => "The payload may be empty or exceed the maximum capacity for this symbology.",
            _ => "",
        }.to_owned(),
        _ => return error.into(),
    };
    let hint = if hint.is_empty() { hint } else { format!(" {hint}") };
    BarcodeError::InvalidBarcode { kind, hint }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    #[test]
    fn supported_error_fixtures_match_php_messages() {
        let fixtures: Vec<Value> = serde_json::from_str(include_str!(
            "../../../conformance/fixtures/cases/files_and_errors.json"
        ))
        .unwrap();
        let mut matched = 0;
        for fixture in fixtures {
            let Some(message) = fixture["expected"]["error_message"].as_str() else {
                continue;
            };
            let id = fixture["id"].as_str().unwrap();
            if matches!(
                id,
                "err-c39e-vt-byte"
                    | "err-c39e-plus-vt-byte"
                    | "err-c93-vt-byte"
                    | "err-wrong-check-digit-nonzero"
                    | "err-wrong-check-digit-zero"
                    | "err-qr-literal-backslash-zero"
            ) {
                continue;
            }
            let input = &fixture["input"];
            let kind = input["type"].as_str().unwrap();
            let bytes = if let Some(text) = input["code"].as_str() {
                text.as_bytes().to_vec()
            } else {
                let hex = input["code_hex"].as_str().unwrap();
                (0..hex.len())
                    .step_by(2)
                    .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
                    .collect()
            };
            let error = if fixture["surface"] == "1d" {
                encode_linear(&bytes, kind).unwrap_err()
            } else {
                encode_matrix(&bytes, kind).unwrap_err()
            };
            assert_eq!(error.to_string(), message, "{id}");
            matched += 1;
        }
        assert_eq!(matched, 31);
    }
}
