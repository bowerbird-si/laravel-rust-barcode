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
    /// A logo has an unsupported format or could not be decoded.
    Logo,
    /// A raster image could not be encoded.
    Raster,
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Bounds => "barcode rendering limits exceeded",
            Self::Color => "invalid barcode colour",
            Self::GridLength => "invalid packed barcode grid",
            Self::NegativePadding => "barcode padding cannot be negative",
            Self::Logo => "invalid barcode logo",
            Self::Raster => "barcode raster encoding failed",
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
        let margin = self.label_margin(label.is_some(), options.module_width);
        let mut output = String::new();
        if !inline {
            output.push_str(SVG_HEADER);
        }
        let _ = writeln!(
            output,
            "<svg width=\"{}\" height=\"{}\" version=\"1.1\" xmlns=\"http://www.w3.org/2000/svg\" shape-rendering=\"crispEdges\">",
            rounded(width + 2.0 * (padding + margin)),
            rounded(height + 2.0 * padding),
        );
        let _ = writeln!(output, "\t<g id=\"bars\" fill=\"{color}\" stroke=\"none\">");
        let label_cutout = if label.is_some() { 12.0 } else { 0.0 };
        for (x, bar_width, index) in self.scaled_bars(options) {
            let x = rounded(x + margin);
            let (top, bar_height) = self.vertical_bar(index, height, label_cutout);
            if bar_height <= 0.0 {
                return Err(RenderError::Bounds);
            }
            let y = padding + top;
            let _ = writeln!(
                output,
                "\t\t<rect x=\"{x}\" y=\"{y}\" width=\"{bar_width}\" height=\"{bar_height}\" />",
            );
        }
        if let Some(groups) = self.label_groups(margin, options) {
            let y = height + padding - 2.0;
            for group in groups {
                let x = match group.anchor {
                    "end" => group.left + group.width,
                    "start" => group.left,
                    _ => group.left + group.width / 2.0,
                };
                let _ = writeln!(
                    output,
                    "\t<text x=\"{x}\" y=\"{y}\" text-anchor=\"{}\" fill=\"{color}\" font-size=\"12px\">{}</text>",
                    group.anchor, group.text,
                );
            }
        } else if let Some(text) = label {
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
        let margin = self.label_margin(label.is_some(), options.module_width);
        let label_cutout = label.map_or(0.0, |(_, font)| f64::from(font) + 12.0);
        let mut output = String::new();
        let _ = writeln!(
            output,
            "<div style=\"font-size:0;position:relative;width:{}px;height:{}px;\">",
            rounded(width + 2.0 * (padding + margin)),
            rounded(height + 2.0 * padding),
        );
        for (x, bar_width, index) in self.scaled_bars(options) {
            let x = rounded(x + margin);
            let (top, content_height) = self.vertical_bar(index, height, label_cutout);
            if content_height <= 0.0 {
                return Err(RenderError::Bounds);
            }
            let y = padding + top;
            let _ = writeln!(
                output,
                "<div style=\"background-color:{color};width:{bar_width}px;height:{content_height}px;position:absolute;left:{x}px;top:{y}px;\">&nbsp;</div>",
            );
        }
        if let Some((_, font)) = label
            && let Some(groups) = self.label_groups(margin, options)
        {
            for group in groups {
                let style = match group.anchor {
                    "end" => format!("left:{};width:{}px;text-align:right;", group.left, group.width),
                    "start" => format!("left:{}px;text-align:left;", group.left),
                    _ => format!("left:{}px;width:{}px;text-align:center;", group.left, group.width),
                };
                let _ = writeln!(
                    output,
                    "<div style=\"position:absolute;bottom:{padding}px;color:{color};font-size:{font}px;line-height:1;{style}\">{}</div>",
                    group.text,
                );
            }
        } else if let Some((text, font)) = label {
            let _ = write!(
                output,
                "<div style=\"position:absolute;bottom:{padding}px;left:{padding}px; text-align:center;color:{color}; width:{width}px;  font-size: {font}px;\">{}</div>",
                escaped(text),
            );
        }
        output.push_str("</div>\n");
        Ok(output)
    }

    pub(crate) fn vertical_bar(&self, index: usize, height: f64, label_cutout: f64) -> (f64, f64) {
        if let Some(&units) = self.bar_heights.get(index) {
            return (0.0, rounded(height * f64::from(units) / 11.0));
        }
        let (top, units) = self.tracks.get(index).copied().unwrap_or((0, self.extent));
        let scale = height / f64::from(self.extent);
        (
            rounded(f64::from(top) * scale),
            rounded((f64::from(units) * scale - label_cutout).max(0.0)),
        )
    }

    pub(crate) fn label_margin(&self, shown: bool, module_width: f64) -> f64 {
        if shown && self.retail.is_some() {
            (6.0 * module_width).max(10.0)
        } else {
            0.0
        }
    }

    pub(crate) fn label_groups(
        &self,
        margin: f64,
        options: LinearRenderOptions<'_>,
    ) -> Option<Vec<LabelGroup>> {
        let (kind, digits) = self.retail.as_ref()?;
        if margin == 0.0 {
            return None;
        }
        let base = options.padding + margin;
        let width = self.content_width(options);
        let mut groups = Vec::with_capacity(4);
        let mut group = |digits: &[u8], left, width, anchor| {
            groups.push(LabelGroup {
                text: digits.iter().map(|digit| char::from(b'0' + digit)).collect(),
                left,
                width,
                anchor,
            });
        };
        if *kind != crate::Linear::Ean8 {
            group(&digits[..1], options.padding, margin - 4.0, "end");
        }
        if matches!(kind, crate::Linear::UpcA | crate::Linear::UpcE) {
            group(&digits[digits.len() - 1..], base + width + 4.0, 0.0, "start");
        }
        let mut inner = |digits, start, count| {
            group(
                digits,
                base + f64::from(start) * options.module_width,
                f64::from(count) * options.module_width,
                "middle",
            )
        };
        match kind {
            crate::Linear::Ean8 => {
                inner(&digits[..4], 3, 28);
                inner(&digits[4..], 36, 28);
            }
            crate::Linear::Ean13 => {
                inner(&digits[1..7], 3, 42);
                inner(&digits[7..], 50, 42);
            }
            crate::Linear::UpcA => {
                inner(&digits[1..6], 3, 42);
                inner(&digits[6..11], 50, 42);
            }
            crate::Linear::UpcE => inner(&digits[1..7], 0, 51),
            _ => {}
        }
        Some(groups)
    }

    pub(crate) fn content_width(&self, options: LinearRenderOptions<'_>) -> f64 {
        rounded(f64::from(self.width) * options.module_width)
    }

    pub(crate) fn scaled_bars(
        &self,
        options: LinearRenderOptions<'_>,
    ) -> impl Iterator<Item = (f64, f64, usize)> {
        let mut x = milli(options.padding);
        self.widths.iter().enumerate().filter_map(move |(index, &run)| {
            let width = milli(f64::from(run) * options.module_width);
            let start = x;
            x += width;
            (index % 2 == 0).then_some((start as f64 / 1000.0, width as f64 / 1000.0, index / 2))
        })
    }
}

pub(crate) struct LabelGroup {
    pub(crate) text: String,
    pub(crate) left: f64,
    pub(crate) width: f64,
    pub(crate) anchor: &'static str,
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
            other if other.is_control() || matches!(other, '\u{fffe}' | '\u{ffff}') => {
                output.push('\u{fffd}')
            }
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
