use qrcode::{Color, EcLevel, QrCode};

use crate::{EncodeError, Grid};

/// The QR Code Model 2 error correction level, as in PHP's `QRCODE,<level>`.
///
/// ```
/// use laravel_rust_barcode_core::QrLevel;
/// let grid = "h".parse::<QrLevel>()?.encode("HELLO")?;
/// assert!(grid.dimensions().0 >= 21);
/// # Ok::<(), laravel_rust_barcode_core::EncodeError>(())
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum QrLevel {
    /// Level L (approximately 7% error recovery), the PHP default.
    #[default]
    L,
    /// Level M (approximately 15% error recovery).
    M,
    /// Level Q (approximately 25% error recovery).
    Q,
    /// Level H (approximately 30% error recovery).
    H,
}

impl QrLevel {
    /// Encode bytes as a QR Code Model 2 symbol at the requested level.
    ///
    /// ```
    /// let grid = laravel_rust_barcode_core::QrLevel::M.encode(b"0123456789")?;
    /// assert_eq!(grid.dimensions(), (21, 21));
    /// # Ok::<(), laravel_rust_barcode_core::EncodeError>(())
    /// ```
    pub fn encode(self, data: impl AsRef<[u8]>) -> Result<Grid, EncodeError> {
        let data = data.as_ref();
        if data.is_empty() || data == b"\\0" {
            return Err(EncodeError::InvalidPayload);
        }
        // Version 40-L fits 7,089 numeric digits. No QR payload can be longer.
        if data.len() > 7089 {
            return Err(EncodeError::PayloadTooLong);
        }
        let level = match self {
            Self::L => EcLevel::L,
            Self::M => EcLevel::M,
            Self::Q => EcLevel::Q,
            Self::H => EcLevel::H,
        };
        let code =
            QrCode::with_error_correction_level(data, level).map_err(|_| EncodeError::InvalidPayload)?;
        let width = code.width() as u16;
        Grid::from_modules(width, width, |x, y| {
            code[(usize::from(x), usize::from(y))] == Color::Dark
        })
        .map_err(|_| EncodeError::InvalidPayload)
    }
}

impl std::str::FromStr for QrLevel {
    type Err = EncodeError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name.as_bytes() {
            [b'L' | b'l'] => Ok(Self::L),
            [b'M' | b'm'] => Ok(Self::M),
            [b'Q' | b'q'] => Ok(Self::Q),
            [b'H' | b'h'] => Ok(Self::H),
            _ => Err(EncodeError::UnsupportedType),
        }
    }
}
