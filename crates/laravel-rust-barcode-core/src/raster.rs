use std::io::Cursor;

use base64::{Engine, engine::general_purpose::STANDARD};
use font8x8::legacy::BASIC_LEGACY;
use image::{
    ColorType, ImageEncoder, ImageFormat, ImageReader, Limits, RgbImage, Rgba, RgbaImage,
    codecs::{jpeg::JpegEncoder, png::PngEncoder},
    imageops,
};

use crate::{Grid, LinearRenderOptions, LinearSymbol, RenderError};

const MAX_SIDE: u32 = 4096;
const MAX_PIXELS: u32 = 16_777_216;
const MAX_LOGO_BYTES: usize = 2 * 1024 * 1024;
const FONT_HEIGHT: i32 = 13;
const FONT_WIDTH: i32 = 7;

#[derive(Clone, Copy, Debug, Default)]
/// Pixel dimensions and colours for the PHP PNG and JPEG renderers.
pub struct RasterOptions {
    dimensions: Option<(f64, f64)>,
    padding: f64,
    color: [u8; 3],
    background: Option<[u8; 3]>,
}

impl RasterOptions {
    /// Set module width and height in pixels for a grid, or module width and total height for a linear symbol.
    pub fn dimensions(mut self, width: f64, height: f64) -> Self {
        self.dimensions = Some((width, height));
        self
    }

    /// Set the margin in pixels.
    pub fn padding(mut self, padding: f64) -> Self {
        self.padding = padding;
        self
    }

    /// Set the bar or cell RGB colour.
    pub fn color(mut self, rgb: [u8; 3]) -> Self {
        self.color = rgb;
        self
    }

    /// Fill the PNG background. JPEG always uses white.
    pub fn background(mut self, rgb: [u8; 3]) -> Self {
        self.background = Some(rgb);
        self
    }
}

/// A PNG or JPEG with dimensions and the encoded bytes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RasterImage {
    bytes: Vec<u8>,
    format: ImageFormat,
    dimensions: (u32, u32),
}

impl RasterImage {
    /// Get the encoded image bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// Get PHP's base64 representation without a data URI prefix.
    pub fn base64(&self) -> String {
        STANDARD.encode(&self.bytes)
    }

    /// Get the image dimensions in pixels.
    pub const fn dimensions(&self) -> (u32, u32) {
        self.dimensions
    }

    /// Get `image/png` or `image/jpeg`.
    pub fn mime_type(&self) -> &'static str {
        self.format.to_mime_type()
    }
}

/// Bounded PNG, JPEG or GIF logo data for a 2D PNG.
#[derive(Clone, Debug)]
pub struct Logo {
    pixels: RgbaImage,
    ratio: f64,
}

impl Logo {
    /// Decode a nonempty logo within 2 MiB, 1024 pixels per side, and an 8 MiB decoder budget.
    pub fn decode(bytes: &[u8]) -> Result<Self, RenderError> {
        if bytes.len() > MAX_LOGO_BYTES {
            return Err(RenderError::Bounds);
        }
        let format = image::guess_format(bytes).map_err(|_| RenderError::Logo)?;
        if !matches!(format, ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Gif) {
            return Err(RenderError::Logo);
        }
        let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
        let mut limits = Limits::default();
        limits.max_image_width = Some(1024);
        limits.max_image_height = Some(1024);
        limits.max_alloc = Some(8 * 1024 * 1024);
        reader.limits(limits);
        let pixels = reader.decode().map_err(|_| RenderError::Logo)?.into_rgba8();
        if pixels.width() == 0 || pixels.height() == 0 {
            return Err(RenderError::Logo);
        }
        Ok(Self { pixels, ratio: 0.20 })
    }

    /// Set the centre overlay width fraction, clamped to 5–35%.
    pub fn ratio(mut self, ratio: f64) -> Result<Self, RenderError> {
        if !ratio.is_finite() {
            return Err(RenderError::Bounds);
        }
        self.ratio = ratio.clamp(0.05, 0.35);
        Ok(self)
    }
}

impl Grid {
    /// Render this grid as a PNG, corresponding to PHP's 2D `getBarcodePNG`.
    pub fn png(&self, options: RasterOptions, logo: Option<&Logo>) -> Result<RasterImage, RenderError> {
        let (w, h) = options.dimensions.unwrap_or((3.0, 3.0));
        validate_dimensions(w, h, options.padding)?;
        if w.fract() != 0.0 || h.fract() != 0.0 || options.padding.fract() != 0.0 {
            return Err(RenderError::Bounds);
        }
        let pad = options.padding as u32;
        let (w, h) = (w as u32, h as u32);
        let (columns, rows) = self.dimensions();
        let mut image = canvas(
            u32::from(columns) * w + 2 * pad,
            u32::from(rows) * h + 2 * pad,
            background(options.background),
        )?;
        let color = opaque(options.color);
        for y in 0..rows {
            for x in 0..columns {
                if self.module(x, y) == Some(true) {
                    let left = pad + u32::from(x) * w;
                    let top = pad + u32::from(y) * h;
                    fill(&mut image, (left, top, left + w, top + h), color);
                }
            }
        }
        if let Some(logo) = logo {
            overlay(&mut image, logo)?;
        }
        encode_image(image, ImageFormat::Png)
    }
}

impl LinearSymbol {
    /// Render as PNG, corresponding to PHP's 1D `getBarcodePNG`.
    pub fn png(&self, options: RasterOptions, label: Option<&str>) -> Result<RasterImage, RenderError> {
        self.raster(options, label, ImageFormat::Png)
    }

    /// Render as JPEG, corresponding to PHP's 1D `getBarcodeJPG`.
    pub fn jpeg(&self, options: RasterOptions, label: Option<&str>) -> Result<RasterImage, RenderError> {
        self.raster(options, label, ImageFormat::Jpeg)
    }

    fn raster(
        &self,
        options: RasterOptions,
        label: Option<&str>,
        format: ImageFormat,
    ) -> Result<RasterImage, RenderError> {
        let (w, h) = options.dimensions.unwrap_or((2.0, 30.0));
        let padding = options.padding;
        validate_dimensions(w, h, padding)?;
        if w < 1.0 || h < 1.0 {
            return Err(RenderError::Bounds);
        }
        if label.is_some_and(|text| text.len() > 4096) {
            return Err(RenderError::Bounds);
        }
        let retail = format == ImageFormat::Png && self.retail.is_some() && label.is_some();
        let margin = (self.label_margin(retail, w) as u32) as f64;
        let style = LinearRenderOptions::new()
            .module_width(w)
            .height(h)
            .padding(padding);
        let width = self.content_width(style);
        let bg = if format == ImageFormat::Jpeg {
            opaque([255; 3])
        } else {
            background(options.background)
        };
        let mut image = canvas(
            (width + 2.0 * (padding + margin)) as u32,
            (h + 2.0 * padding) as u32,
            bg,
        )?;
        let color = opaque(options.color);
        let cutout = if label.is_some() {
            f64::from(FONT_HEIGHT)
        } else {
            0.0
        };
        for (x, bar_width, index) in self.scaled_bars(style) {
            if bar_width == 0.0 {
                continue;
            }
            let (top, bar_height) = self.vertical_bar(index, h, cutout);
            let bar_height = if format == ImageFormat::Jpeg && self.retail.is_some() {
                (bar_height - cutout).max(0.0)
            } else {
                bar_height
            };
            if bar_height < 1.0 {
                return Err(RenderError::Bounds);
            }
            let left = x + margin;
            let y = top + padding;
            let right = left + bar_width - 1.0;
            if right >= left {
                fill(
                    &mut image,
                    (
                        left as u32,
                        y as u32,
                        right as u32 + 1,
                        (y + bar_height) as u32 + 1,
                    ),
                    color,
                );
            }
        }
        if let Some(text) = label {
            let y = (h + padding) as i32 - FONT_HEIGHT;
            if let Some(groups) = self.label_groups(margin, style) {
                for group in groups {
                    let font_width = text_width(&group.text);
                    let x = match group.anchor {
                        "end" => (group.left + group.width) as i32 - font_width,
                        "start" => group.left as i32,
                        _ => (group.left + (group.width - f64::from(font_width)) / 2.0) as i32,
                    };
                    draw_text(&mut image, &group.text, x, y, color);
                }
            } else {
                let x = (padding + (width - f64::from(text_width(text))) / 2.0) as i32;
                draw_text(&mut image, text, x, y, color);
            }
        }
        encode_image(image, format)
    }
}

fn validate_dimensions(w: f64, h: f64, pad: f64) -> Result<(), RenderError> {
    if pad < 0.0 {
        return Err(RenderError::NegativePadding);
    }
    if !(0.001..=100.0).contains(&w)
        || !(0.001..=f64::from(MAX_SIDE)).contains(&h)
        || !(0.0..=f64::from(MAX_SIDE)).contains(&pad)
    {
        return Err(RenderError::Bounds);
    }
    Ok(())
}

fn canvas(width: u32, height: u32, bg: Rgba<u8>) -> Result<RgbaImage, RenderError> {
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE || width * height > MAX_PIXELS {
        return Err(RenderError::Bounds);
    }
    Ok(RgbaImage::from_pixel(width, height, bg))
}

fn fill(image: &mut RgbaImage, (left, top, right, bottom): (u32, u32, u32, u32), color: Rgba<u8>) {
    for y in top..bottom.min(image.height()) {
        for x in left..right.min(image.width()) {
            image.put_pixel(x, y, color);
        }
    }
}

fn opaque([r, g, b]: [u8; 3]) -> Rgba<u8> {
    Rgba([r, g, b, 255])
}

fn background(color: Option<[u8; 3]>) -> Rgba<u8> {
    color.map_or(Rgba([255, 255, 255, 0]), opaque)
}

fn encode_image(image: RgbaImage, format: ImageFormat) -> Result<RasterImage, RenderError> {
    let dimensions = image.dimensions();
    let (width, height) = dimensions;
    let mut bytes = Vec::new();
    if format == ImageFormat::Jpeg {
        let rgb: RgbImage = image::DynamicImage::ImageRgba8(image).into_rgb8();
        JpegEncoder::new_with_quality(&mut bytes, 75).encode(
            rgb.as_raw(),
            width,
            height,
            ColorType::Rgb8.into(),
        )
    } else {
        PngEncoder::new(&mut bytes).write_image(image.as_raw(), width, height, ColorType::Rgba8.into())
    }
    .map_err(|_| RenderError::Raster)?;
    Ok(RasterImage {
        bytes,
        format,
        dimensions,
    })
}

fn text_width(text: &str) -> i32 {
    text.chars().count() as i32 * FONT_WIDTH
}

fn draw_text(image: &mut RgbaImage, text: &str, x: i32, y: i32, color: Rgba<u8>) {
    for (index, ch) in text.chars().enumerate() {
        let ch = if ch.is_ascii_graphic() || ch == ' ' {
            ch as usize
        } else {
            usize::from(b'?')
        };
        for dy in 0..FONT_HEIGHT {
            let py = y + dy;
            if py < 0 || py >= image.height() as i32 {
                continue;
            }
            let row = BASIC_LEGACY[ch][(dy * 8 / FONT_HEIGHT) as usize];
            for dx in 0..FONT_WIDTH {
                let px = x + index as i32 * FONT_WIDTH + dx;
                if px >= 0 && px < image.width() as i32 && row & (1 << dx) != 0 {
                    image.put_pixel(px as u32, py as u32, color);
                }
            }
        }
    }
}

fn overlay(image: &mut RgbaImage, logo: &Logo) -> Result<(), RenderError> {
    let width = ((f64::from(image.width()) * logo.ratio).round() as u32).max(1);
    let height = (u64::from(width) * u64::from(logo.pixels.height()))
        .checked_div(u64::from(logo.pixels.width()))
        .filter(|_| logo.pixels.height() != 0)
        .ok_or(RenderError::Logo)?
        .max(1);
    if height > u64::from(image.height()) {
        return Err(RenderError::Bounds);
    }
    let height = height as u32;
    let x = (image.width() - width) / 2;
    let y = (image.height() - height) / 2;
    let pad = ((f64::from(width) * 0.12).round() as u32).max(2);
    fill(
        image,
        (
            x.saturating_sub(pad),
            y.saturating_sub(pad),
            x + width + pad,
            y + height + pad,
        ),
        opaque([255; 3]),
    );
    let resized = imageops::resize(&logo.pixels, width, height, imageops::FilterType::Triangle);
    imageops::overlay(image, &resized, i64::from(x), i64::from(y));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_rejects_empty_logo_dimensions() {
        let mut canvas = RgbaImage::new(10, 10);
        for (w, h) in [(0, 4), (4, 0)] {
            let empty = Logo {
                pixels: RgbaImage::new(w, h),
                ratio: 0.2,
            };
            assert_eq!(overlay(&mut canvas, &empty), Err(RenderError::Logo));
        }
    }
}
