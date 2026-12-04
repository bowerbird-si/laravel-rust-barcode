use datamatrix::{DataMatrix, SymbolList};

use crate::{EncodeError, Grid};

/// Encode bytes as Data Matrix ECC 200, corresponding to PHP's `DATAMATRIX` type.
///
/// The encoder uses square symbols and automatically selects a compaction mode.
///
/// ```
/// use laravel_rust_barcode_core::encode_data_matrix;
/// let grid = encode_data_matrix(b"HELLO")?;
/// let (cols, rows) = grid.dimensions();
/// assert_eq!(cols, rows);
/// # Ok::<(), laravel_rust_barcode_core::EncodeError>(())
/// ```
pub fn encode_data_matrix(data: impl AsRef<[u8]>) -> Result<Grid, EncodeError> {
    let data = data.as_ref();
    if data.is_empty() || data == b"\\0" {
        return Err(EncodeError::InvalidPayload);
    }
    // The largest square holds 1558 data codewords, each holding at most two digits.
    if data.len() > 3116 {
        return Err(EncodeError::PayloadTooLong);
    }
    let code = DataMatrix::encode(data, SymbolList::default().enforce_square())
        .map_err(|_| EncodeError::InvalidPayload)?;
    let bitmap = code.bitmap();
    let cols = bitmap.width() as u16;
    let rows = bitmap.height() as u16;
    Grid::from_modules(cols, rows, |x, y| {
        bitmap.bits()[usize::from(y) * bitmap.width() + usize::from(x)]
    })
    .map_err(|_| EncodeError::InvalidPayload)
}
