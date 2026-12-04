use std::fmt::{self, Write};

use crate::LinearSymbol;

pub(crate) const SVG_HEADER: &str = concat!(
    "<?xml version=\"1.0\" standalone=\"no\"?>\n",
    "<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" ",
    "\"http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd\">\n",
);

/// A barcode could not be rendered with the requested options.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum RenderError {
    /// A dimension or the text exceeds the rendering limits.
    Bounds,
    /// The colour contains characters outside the supported grammar.
    Color,
    /// A packed grid has an incorrect length or nonzero padding bits.
    GridLength,
    /// A quiet-zone margin cannot be negative.
    NegativePadding,
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Bounds => "barcode rendering limits exceeded",
            Self::Color => "invalid barcode colour",
            Self::GridLength => "invalid packed barcode grid",
            Self::NegativePadding => "barcode padding cannot be negative",
        })
    }
}

impl std::error::Error for RenderError {}

/// Dimensions and foreground colour for linear SVG and HTML.
#[derive(Clone, Copy, Debug)]
pub struct LinearRenderOptions<'a> {
    module_width: f64,
    height: f64,
    padding: f64,
    color: &'a str,
}

impl Default for LinearRenderOptions<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> LinearRenderOptions<'a> {
    /// Create options with PHP's default dimensions and colour.
    pub const fn new() -> Self {
        Self {
            module_width: 2.0,
            height: 30.0,
            padding: 0.0,
            color: "black",
        }
    }

    /// Set PHP's `w`, the width of one narrow module in pixels.
    pub fn module_width(mut self, width: f64) -> Self {
        self.module_width = width;
        self
    }

    /// Set PHP's `h`, the height of the symbol in pixels.
    pub fn height(mut self, height: f64) -> Self {
        self.height = height;
        self
    }

    /// Set PHP's `setPadding` margin in pixels. Negative margins are rejected when rendering.
    pub fn padding(mut self, padding: f64) -> Self {
        self.padding = padding;
        self
    }

    /// Set PHP's `color`. Markup accepts alphabetic colour names or hexadecimal RGB.
    pub fn color(mut self, color: &'a str) -> Self {
        self.color = color;
        self
    }

    fn validate(self, label: Option<&str>) -> Result<Self, RenderError> {
        if !(0.001..=100.0).contains(&self.module_width)
            || !(0.001..=4096.0).contains(&self.height)
            || !self.padding.is_finite()
            || self.padding > 4096.0
            || label.is_some_and(|text| text.len() > 4096)
        {
            return Err(RenderError::Bounds);
        }

        if !valid_color(self.color) {
            return Err(RenderError::Color);
        }
        if self.padding < 0.0 {
            return Err(RenderError::NegativePadding);
        }
        Ok(self)
    }
}

impl LinearSymbol {
    /// Render as SVG, corresponding to PHP's `getBarcodeSVG`.
    ///
    /// ```
    /// let symbol = laravel_rust_barcode_core::Linear::Code39.encode(b"A")?;
    /// assert!(symbol.svg(None, true, Default::default())?.starts_with("<svg "));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn svg(
        &self,
        label: Option<&str>,
        inline: bool,
        options: LinearRenderOptions<'_>,
    ) -> Result<String, RenderError> {
        let options = options.validate(label)?;
        let LinearRenderOptions {
            height,
            padding,
            color,
            ..
        } = options;
        let width = self.content_width(options);
        let mut output = String::new();
        if !inline {
            output.push_str(SVG_HEADER);
        }
        let _ = writeln!(
            output,
            "<svg width=\"{}\" height=\"{}\" version=\"1.1\" xmlns=\"http://www.w3.org/2000/svg\" shape-rendering=\"crispEdges\">",
            rounded(width + 2.0 * padding),
            rounded(height + 2.0 * padding),
        );
        let _ = writeln!(output, "\t<g id=\"bars\" fill=\"{color}\" stroke=\"none\">");
        let bar_height = rounded((height - if label.is_some() { 12.0 } else { 0.0 }).max(0.0));
        for (x, bar_width) in self.scaled_bars(options) {
            let _ = writeln!(
                output,
                "\t\t<rect x=\"{x}\" y=\"{padding}\" width=\"{bar_width}\" height=\"{bar_height}\" />",
            );
        }
        if let Some(text) = label {
            let x = width / 2.0 + padding;
            let y = height + padding;
            let _ = writeln!(
                output,
                "\t<text x=\"{x}\" text-anchor=\"middle\"  y=\"{y}\" id=\"code\" fill=\"{color}\" font-size =\"12px\" >{}</text>",
                escaped(text),
            );
        }
        output.push_str("\t</g>\n</svg>\n");
        Ok(output)
    }

    /// Render as HTML, corresponding to PHP's `getBarcodeHTML`.
    ///
    /// ```
    /// let symbol = laravel_rust_barcode_core::Linear::Code39.encode(b"A")?;
    /// assert!(symbol.html(None, Default::default())?.contains("background-color:black"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn html(
        &self,
        label: Option<(&str, u16)>,
        options: LinearRenderOptions<'_>,
    ) -> Result<String, RenderError> {
        let label = label.filter(|&(_, font)| font != 0);
        let options = options.validate(label.map(|(text, _)| text))?;
        let LinearRenderOptions {
            height,
            padding,
            color,
            ..
        } = options;
        let width = self.content_width(options);
        let content_height =
            rounded((height - label.map_or(0.0, |(_, font)| f64::from(font) + 12.0)).max(0.0));
        let mut output = String::new();
        let _ = writeln!(
            output,
            "<div style=\"font-size:0;position:relative;width:{}px;height:{}px;\">",
            rounded(width + 2.0 * padding),
            rounded(height + 2.0 * padding),
        );
        for (x, bar_width) in self.scaled_bars(options) {
            let _ = writeln!(
                output,
                "<div style=\"background-color:{color};width:{bar_width}px;height:{content_height}px;position:absolute;left:{x}px;top:{padding}px;\">&nbsp;</div>",
            );
        }
        if let Some((text, font)) = label {
            let _ = write!(
                output,
                "<div style=\"position:absolute;bottom:{padding}px;left:{padding}px; text-align:center;color:{color}; width:{width}px;  font-size: {font}px;\">{}</div>",
                escaped(text),
            );
        }
        output.push_str("</div>\n");
        Ok(output)
    }

    fn content_width(&self, options: LinearRenderOptions<'_>) -> f64 {
        rounded(f64::from(self.width) * options.module_width)
    }

    fn scaled_bars(&self, options: LinearRenderOptions<'_>) -> impl Iterator<Item = (f64, f64)> {
        let mut x = milli(options.padding);
        self.widths.iter().enumerate().filter_map(move |(index, &run)| {
            let width = milli(f64::from(run) * options.module_width);
            let start = x;
            x += width;
            (index % 2 == 0).then_some((start as f64 / 1000.0, width as f64 / 1000.0))
        })
    }
}

fn milli(value: f64) -> i64 {
    (value * 1000.0).round() as i64
}

fn rounded(value: f64) -> f64 {
    milli(value) as f64 / 1000.0
}

fn escaped(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&#39;"),
            '\t' | '\r' | '\n' => output.push(character),
            other if other.is_control() => output.push('\u{fffd}'),
            other => output.push(other),
        }
    }
    output
}

pub(crate) fn valid_color(color: &str) -> bool {
    if let Some(digits) = color.strip_prefix('#') {
        matches!(digits.len(), 3 | 6) && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    } else {
        (1..=24).contains(&color.len()) && color.bytes().all(|byte| byte.is_ascii_alphabetic())
    }
}
