use std::fmt::Write;

use crate::{
    RenderError,
    markup::{SVG_HEADER, valid_color},
};

const MAX_MODULES: u32 = 250_000;
const MAX_AXIS: u16 = 600;

/// A two-dimensional barcode's dark and light modules.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Grid {
    cols: u16,
    rows: u16,
    packed: Vec<u8>,
}

impl Grid {
    /// Build a grid from row-major bits. Each row begins at a byte boundary and packs
    /// its leftmost module into the most significant bit. Unused bits must be zero.
    ///
    /// ```
    /// let grid = laravel_rust_barcode_core::Grid::from_packed(2, 1, &[0b1000_0000])?;
    /// assert_eq!(grid.module(0, 0), Some(true));
    /// # Ok::<(), laravel_rust_barcode_core::RenderError>(())
    /// ```
    pub fn from_packed(cols: u16, rows: u16, packed: &[u8]) -> Result<Self, RenderError> {
        validate_dimensions(cols, rows)?;
        let stride = usize::from(cols.div_ceil(8));
        if packed.len() != stride * usize::from(rows) {
            return Err(RenderError::GridLength);
        }
        let remainder = cols % 8;
        if remainder != 0 {
            let padding = (1 << (8 - remainder)) - 1;
            if packed
                .chunks_exact(stride)
                .any(|row| row[stride - 1] & padding != 0)
            {
                return Err(RenderError::GridLength);
            }
        }
        Ok(Self {
            cols,
            rows,
            packed: packed.to_vec(),
        })
    }

    pub(crate) fn from_modules(
        cols: u16,
        rows: u16,
        mut dark: impl FnMut(u16, u16) -> bool,
    ) -> Result<Self, RenderError> {
        validate_dimensions(cols, rows)?;
        let stride = usize::from(cols.div_ceil(8));
        let mut packed = vec![0; usize::from(rows) * stride];
        for y in 0..rows {
            let start = usize::from(y) * stride;
            for x in 0..cols {
                if dark(x, y) {
                    packed[start + usize::from(x / 8)] |= 0x80 >> (x % 8);
                }
            }
        }
        Ok(Self { cols, rows, packed })
    }

    /// The number of columns and rows, in modules.
    pub const fn dimensions(&self) -> (u16, u16) {
        (self.cols, self.rows)
    }

    /// Read a module by column and row. Coordinates outside the grid return `None`.
    pub fn module(&self, x: u16, y: u16) -> Option<bool> {
        if x >= self.cols || y >= self.rows {
            return None;
        }
        let stride = usize::from(self.cols.div_ceil(8));
        let byte = self.packed[usize::from(y) * stride + usize::from(x / 8)];
        Some(byte & (0x80 >> (x % 8)) != 0)
    }

    /// Render SVG, corresponding to PHP's 2D `getBarcodeSVG`.
    pub fn svg(&self, style: GridStyle<'_>) -> Result<String, RenderError> {
        self.svg_markup(style, false)
    }

    /// Render an SVG fragment without an XML declaration or doctype.
    pub fn svg_inline(&self, style: GridStyle<'_>) -> Result<String, RenderError> {
        self.svg_markup(style, true)
    }

    fn svg_markup(&self, style: GridStyle<'_>, inline: bool) -> Result<String, RenderError> {
        let Layout {
            width,
            height,
            module_w,
            module_h,
            pad,
            color,
        } = self.layout(style, 3)?;
        let mut output = String::from(if inline { "" } else { SVG_HEADER });
        let _ = writeln!(
            output,
            "<svg width=\"{width}\" height=\"{height}\" version=\"1.1\" xmlns=\"http://www.w3.org/2000/svg\" shape-rendering=\"crispEdges\">",
        );
        let _ = writeln!(output, "\t<g id=\"elements\" fill=\"{color}\" stroke=\"none\">");
        for (x, y) in self.dark_modules() {
            let x = u32::from(x) * module_w + pad;
            let y = u32::from(y) * module_h + pad;
            let _ = writeln!(
                output,
                "\t\t<rect x=\"{x}\" y=\"{y}\" width=\"{module_w}\" height=\"{module_h}\" />",
            );
        }
        output.push_str("\t</g>\n</svg>\n");
        Ok(output)
    }

    /// Render HTML, corresponding to PHP's 2D `getBarcodeHTML`.
    pub fn html(&self, style: GridStyle<'_>) -> Result<String, RenderError> {
        let Layout {
            width,
            height,
            module_w,
            module_h,
            pad,
            color,
        } = self.layout(style, 10)?;
        let mut output = String::new();
        let _ = writeln!(
            output,
            "<div style=\"font-size:0;position:relative;width:{width}px;height:{height}px;\">",
        );
        for (x, y) in self.dark_modules() {
            let x = u32::from(x) * module_w + pad;
            let y = u32::from(y) * module_h + pad;
            let _ = writeln!(
                output,
                "<div style=\"background-color:{color};width:{module_w}px;height:{module_h}px;position:absolute;left:{x}px;top:{y}px;\">&nbsp;</div>",
            );
        }
        output.push_str("</div>\n");
        Ok(output)
    }

    fn dark_modules(&self) -> impl Iterator<Item = (u16, u16)> {
        (0..self.rows).flat_map(move |y| {
            (0..self.cols).filter_map(move |x| (self.module(x, y) == Some(true)).then_some((x, y)))
        })
    }

    fn layout<'a>(&self, style: GridStyle<'a>, default: u16) -> Result<Layout<'a>, RenderError> {
        let (w, h) = style.module.unwrap_or((default, default));
        if !(1..=100).contains(&w) || !(1..=100).contains(&h) || style.padding > 4096 {
            return Err(RenderError::Bounds);
        }
        if !valid_color(style.color) {
            return Err(RenderError::Color);
        }
        let module_w = u32::from(w);
        let module_h = u32::from(h);
        let pad = u32::try_from(style.padding).map_err(|_| RenderError::NegativePadding)?;
        Ok(Layout {
            module_w,
            module_h,
            pad,
            width: u32::from(self.cols) * module_w + 2 * pad,
            height: u32::from(self.rows) * module_h + 2 * pad,
            color: style.color,
        })
    }
}

/// Styling for a two-dimensional symbol. SVG defaults to 3 px cells and HTML to 10 px cells.
#[derive(Clone, Copy, Debug)]
pub struct GridStyle<'a> {
    module: Option<(u16, u16)>,
    padding: i32,
    color: &'a str,
}

impl Default for GridStyle<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> GridStyle<'a> {
    /// Create a style using each format's PHP defaults.
    pub const fn new() -> Self {
        Self {
            module: None,
            padding: 0,
            color: "black",
        }
    }

    /// Set PHP's `w` and `h`, in pixels per module.
    pub fn module(mut self, width: u16, height: u16) -> Self {
        self.module = Some((width, height));
        self
    }

    /// Set PHP's `setPadding` margin in pixels. Negative margins are rejected when rendering.
    pub fn padding(mut self, padding: i32) -> Self {
        self.padding = padding;
        self
    }

    /// Set PHP's `color`. Markup accepts alphabetic colour names or hexadecimal RGB.
    pub fn color(mut self, color: &'a str) -> Self {
        self.color = color;
        self
    }
}

struct Layout<'a> {
    width: u32,
    height: u32,
    module_w: u32,
    module_h: u32,
    pad: u32,
    color: &'a str,
}

fn validate_dimensions(cols: u16, rows: u16) -> Result<(), RenderError> {
    if cols == 0
        || rows == 0
        || cols > MAX_AXIS
        || rows > MAX_AXIS
        || u32::from(cols) * u32::from(rows) > MAX_MODULES
    {
        return Err(RenderError::Bounds);
    }
    Ok(())
}
