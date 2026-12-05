//! Framework-free barcode encoders and renderers.
mod codabar;
mod code11;
mod code128;
mod code39;
mod code93;
mod data_matrix;
mod grid;
mod imb;
mod industrial;
mod markup;
mod pdf417_code;
mod pdf417_patterns;
mod pharma;
mod postal;
mod qr;
mod raster;
mod retail;
mod store;

pub use data_matrix::encode_data_matrix;
pub use grid::{Grid, GridStyle};
pub use markup::{LinearRenderOptions, RenderError};
pub use pdf417_code::Pdf417Options;
pub use qr::QrLevel;
pub use raster::{Logo, RasterImage, RasterOptions};
pub use store::{Store, StoreError, StoredBarcode};

use std::fmt;

/// The input payload could not be encoded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum EncodeError {
    /// A type name does not identify a supported linear symbology.
    UnsupportedType,
    /// A supported symbology received an invalid parameter.
    InvalidOption,
    /// A payload byte is outside the chosen symbology's alphabet.
    InvalidPayload,
    /// The input exceeds the encoder's payload length limit.
    PayloadTooLong,
    /// Code 128 set C received an odd number of digits.
    OddCode128Digits,
    /// GS1 application identifiers must be enclosed in parentheses.
    Gs1Parentheses,
    /// GS1 does not recognize this numeric application identifier.
    UnknownGs1 {
        /// Identifier digits. Use only the prefix specified by `length`.
        digits: [u8; 4],
        /// Number of identifier digits.
        length: u8,
    },
    /// A GS1 value did not meet its field's length requirement.
    Gs1Length {
        /// Public GS1 data title.
        name: &'static str,
        /// Minimum field length in bytes.
        min: usize,
        /// Maximum field length in bytes.
        max: usize,
    },
    /// The caller supplied a retail check digit that did not match.
    WrongCheckDigit {
        /// Check digit computed from the payload.
        expected: u8,
        /// Check digit at the end of the input.
        supplied: u8,
    },
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedType => f.write_str("unsupported barcode type"),
            Self::InvalidOption => f.write_str("invalid barcode option"),
            Self::InvalidPayload => f.write_str("invalid barcode payload"),
            Self::PayloadTooLong => f.write_str("barcode payload exceeds its length limit"),
            Self::OddCode128Digits => f.write_str("C128C requires an even number of digits."),
            Self::Gs1Parentheses => f.write_str("GS1 Application Identifiers (AI) should be in parentheses."),
            Self::UnknownGs1 { digits, length } => {
                let digits = digits.get(..usize::from(*length)).unwrap_or_default();
                let text = std::str::from_utf8(digits).unwrap_or_default();
                write!(f, "Unknown application identifier {text}")
            }
            Self::Gs1Length { name, min, max } if min == max => {
                write!(f, "{name} must be exactly {min} characters.")
            }
            Self::Gs1Length { name, min, max } => {
                write!(f, "{name} must be between {min} and {max} characters.")
            }
            Self::WrongCheckDigit { expected, supplied } => {
                write!(f, "expected check digit {expected}, supplied {supplied}")
            }
        }
    }
}

impl std::error::Error for EncodeError {}

/// The bars in a symbol returned by the linear encoder.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LinearSymbol {
    width: u32,
    widths: Vec<u8>,
    bar_heights: Vec<u8>,
    tracks: Vec<(u8, u8)>,
    extent: u8,
    retail: Option<(Linear, Vec<u8>)>,
}

impl LinearSymbol {
    fn from_widths(widths: Vec<u8>) -> Self {
        let width = widths.iter().map(|&run| u32::from(run)).sum();
        Self {
            width,
            widths,
            bar_heights: Vec::new(),
            tracks: Vec::new(),
            extent: 1,
            retail: None,
        }
    }

    /// The total width in narrow-bar modules, including the final space when one is present.
    ///
    /// ```
    /// let symbol = laravel_rust_barcode_core::Linear::Code39.encode(b"A")?;
    /// assert_eq!(symbol.width(), 48);
    /// # Ok::<(), laravel_rust_barcode_core::EncodeError>(())
    /// ```
    pub fn width(&self) -> u32 {
        self.width
    }
}

/// A linear symbology selected by its PHP type name or a Rust enum variant.
///
/// ```
/// use laravel_rust_barcode_core::Linear;
/// let symbology: Linear = "c39+".parse()?;
/// assert_eq!(symbology, Linear::Code39Check);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Linear {
    /// PHP `C39`, ISO/IEC 16388 Code 39.
    #[doc(alias = "C39")]
    Code39,
    /// PHP `C39+`, Code 39 with a modulo 43 check character.
    #[doc(alias = "C39+")]
    Code39Check,
    /// PHP `C39E`, Code 39 Full ASCII.
    #[doc(alias = "C39E")]
    Code39Full,
    /// PHP `C39E+`, Code 39 Full ASCII with a modulo 43 check character.
    #[doc(alias = "C39E+")]
    Code39FullCheck,
    /// PHP `S25`, Industrial 2 of 5.
    #[doc(alias = "S25")]
    Industrial25,
    /// PHP `S25+`, Industrial 2 of 5 with a check digit.
    #[doc(alias = "S25+")]
    Industrial25Check,
    /// PHP `I25`, Interleaved 2 of 5.
    #[doc(alias = "I25")]
    Interleaved25,
    /// PHP `I25+`, Interleaved 2 of 5 with a check digit.
    #[doc(alias = "I25+")]
    Interleaved25Check,
    /// PHP `MSI`, MSI Plessey.
    #[doc(alias = "MSI")]
    Msi,
    /// PHP `MSI+`, MSI Plessey with a check digit.
    #[doc(alias = "MSI+")]
    MsiCheck,
    /// PHP `C93`, Code 93 Full ASCII.
    #[doc(alias = "C93")]
    Code93,
    /// PHP `CODABAR`, Codabar with caller-controlled start and stop letters.
    #[doc(alias = "CODABAR")]
    Codabar,
    /// PHP `EAN2`, a retail barcode symbology.
    #[doc(alias = "EAN2")]
    Ean2,
    /// PHP `EAN5`, a retail barcode symbology.
    #[doc(alias = "EAN5")]
    Ean5,
    /// PHP `EAN8`, a retail barcode symbology.
    #[doc(alias = "EAN8")]
    Ean8,
    /// PHP `EAN13`, a retail barcode symbology.
    #[doc(alias = "EAN13")]
    Ean13,
    /// PHP `UPCA`, a retail barcode symbology.
    #[doc(alias = "UPCA")]
    UpcA,
    /// PHP `UPCE`, a retail barcode symbology.
    #[doc(alias = "UPCE")]
    UpcE,
    /// PHP `CODE11`, Code 11 with one or two check characters.
    #[doc(alias = "CODE11")]
    Code11,
    /// PHP `POSTNET`, USPS POSTNET.
    #[doc(alias = "POSTNET")]
    Postnet,
    /// PHP `PLANET`, USPS PLANET.
    #[doc(alias = "PLANET")]
    Planet,
    /// PHP `RMS4CC`, Royal Mail 4-State.
    #[doc(alias = "RMS4CC")]
    Rm4scc,
    /// PHP `KIX`, PostNL KIX.
    #[doc(alias = "KIX")]
    Kix,
    /// PHP `PHARMA`, single-track Pharmacode.
    #[doc(alias = "PHARMA")]
    Pharma,
    /// PHP `PHARMA2T`, two-track Pharmacode.
    #[doc(alias = "PHARMA2T")]
    PharmaTwoTrack,
    /// PHP `C128`, a Code 128 mode.
    #[doc(alias = "C128")]
    Code128,
    /// PHP `C128A`, a Code 128 mode.
    #[doc(alias = "C128A")]
    Code128A,
    /// PHP `C128B`, a Code 128 mode.
    #[doc(alias = "C128B")]
    Code128B,
    /// PHP `C128C`, a Code 128 mode.
    #[doc(alias = "C128C")]
    Code128C,
    /// PHP `GS1-128`, a Code 128 mode.
    #[doc(alias = "GS1-128")]
    Gs1128,
    /// PHP `IMB`, USPS Intelligent Mail Barcode.
    #[doc(alias = "IMB")]
    Imb,
}

impl Linear {
    /// Encode a payload using the selected PHP type.
    ///
    /// ```
    /// use laravel_rust_barcode_core::Linear;
    /// let symbol = Linear::Code39Check.encode(b"HELLO")?;
    /// assert_eq!(symbol.width(), 128);
    /// # Ok::<(), laravel_rust_barcode_core::EncodeError>(())
    /// ```
    pub fn encode(self, data: impl AsRef<[u8]>) -> Result<LinearSymbol, EncodeError> {
        let data = data.as_ref();
        if data.len() > 4096 {
            return Err(EncodeError::PayloadTooLong);
        }
        match self {
            Self::Code39 => code39::symbol(data, false, false),
            Self::Code39Check => code39::symbol(data, false, true),
            Self::Code39Full => code39::symbol(data, true, false),
            Self::Code39FullCheck => code39::symbol(data, true, true),
            Self::Industrial25 => industrial::two_of_five(data, false, false),
            Self::Industrial25Check => industrial::two_of_five(data, false, true),
            Self::Interleaved25 => industrial::two_of_five(data, true, false),
            Self::Interleaved25Check => industrial::two_of_five(data, true, true),
            Self::Msi => industrial::msi(data, false),
            Self::MsiCheck => industrial::msi(data, true),
            Self::Code93 => code93::encode(data),
            Self::Codabar => codabar::encode(data),
            Self::Code11 => code11::encode(data),
            Self::Imb => imb::encode(data),
            Self::Postnet => postal::postnet(data, false),
            Self::Planet => postal::postnet(data, true),
            Self::Rm4scc => postal::royal_mail(data, false),
            Self::Kix => postal::royal_mail(data, true),
            Self::Pharma => pharma::encode(data, false),
            Self::PharmaTwoTrack => pharma::encode(data, true),
            Self::Code128 | Self::Code128A | Self::Code128B | Self::Code128C | Self::Gs1128 => {
                code128::encode(self, data)
            }
            Self::Ean2 | Self::Ean5 | Self::Ean8 | Self::Ean13 | Self::UpcA | Self::UpcE => {
                retail::encode(self, data)
            }
        }
    }

    /// The canonical name accepted as the PHP generator's type argument.
    ///
    /// ```
    /// assert_eq!(laravel_rust_barcode_core::Linear::Code39Full.as_str(), "C39E");
    /// ```
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Code39 => "C39",
            Self::Code39Check => "C39+",
            Self::Code39Full => "C39E",
            Self::Code39FullCheck => "C39E+",
            Self::Industrial25 => "S25",
            Self::Industrial25Check => "S25+",
            Self::Interleaved25 => "I25",
            Self::Interleaved25Check => "I25+",
            Self::Msi => "MSI",
            Self::MsiCheck => "MSI+",
            Self::Code93 => "C93",
            Self::Codabar => "CODABAR",
            Self::Ean2 => "EAN2",
            Self::Ean5 => "EAN5",
            Self::Ean8 => "EAN8",
            Self::Ean13 => "EAN13",
            Self::UpcA => "UPCA",
            Self::UpcE => "UPCE",
            Self::Code11 => "CODE11",
            Self::Postnet => "POSTNET",
            Self::Imb => "IMB",
            Self::Planet => "PLANET",
            Self::Rm4scc => "RMS4CC",
            Self::Kix => "KIX",
            Self::Pharma => "PHARMA",
            Self::PharmaTwoTrack => "PHARMA2T",
            Self::Code128 => "C128",
            Self::Code128A => "C128A",
            Self::Code128B => "C128B",
            Self::Code128C => "C128C",
            Self::Gs1128 => "GS1-128",
        }
    }
}

impl std::str::FromStr for Linear {
    type Err = EncodeError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        [
            Self::Code39,
            Self::Code39Check,
            Self::Code39Full,
            Self::Code39FullCheck,
            Self::Industrial25,
            Self::Industrial25Check,
            Self::Interleaved25,
            Self::Interleaved25Check,
            Self::Msi,
            Self::MsiCheck,
            Self::Code93,
            Self::Codabar,
            Self::Ean2,
            Self::Ean5,
            Self::Ean8,
            Self::Ean13,
            Self::UpcA,
            Self::UpcE,
            Self::Code11,
            Self::Postnet,
            Self::Planet,
            Self::Rm4scc,
            Self::Kix,
            Self::Pharma,
            Self::PharmaTwoTrack,
            Self::Code128,
            Self::Code128A,
            Self::Code128B,
            Self::Code128C,
            Self::Gs1128,
            Self::Imb,
        ]
        .into_iter()
        .find(|kind| name.eq_ignore_ascii_case(kind.as_str()))
        .ok_or(EncodeError::UnsupportedType)
    }
}
