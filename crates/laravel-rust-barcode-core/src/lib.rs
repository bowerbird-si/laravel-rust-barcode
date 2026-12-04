//! Framework-free barcode encoders and renderers.
mod codabar;
mod code39;
mod code93;
mod data_matrix;
mod grid;
mod industrial;
mod markup;
mod qr;

pub use data_matrix::encode_data_matrix;
pub use grid::{Grid, GridStyle};
pub use markup::{LinearRenderOptions, RenderError};
pub use qr::QrLevel;

use std::fmt;

/// The input payload could not be encoded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum EncodeError {
    /// A type name does not identify a supported linear symbology.
    UnsupportedType,
    /// A payload byte is outside the chosen symbology's alphabet.
    InvalidPayload,
    /// The input exceeds the encoder's payload length limit.
    PayloadTooLong,
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::UnsupportedType => "unsupported barcode type",
            Self::InvalidPayload => "invalid barcode payload",
            Self::PayloadTooLong => "barcode payload exceeds its length limit",
        })
    }
}

impl std::error::Error for EncodeError {}

/// The bars in a symbol returned by the linear encoder.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LinearSymbol {
    width: u32,
    widths: Vec<u8>,
}

impl LinearSymbol {
    fn from_widths(widths: Vec<u8>) -> Self {
        let width = widths.iter().map(|&run| u32::from(run)).sum();
        Self { width, widths }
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
        ]
        .into_iter()
        .find(|kind| name.eq_ignore_ascii_case(kind.as_str()))
        .ok_or(EncodeError::UnsupportedType)
    }
}
