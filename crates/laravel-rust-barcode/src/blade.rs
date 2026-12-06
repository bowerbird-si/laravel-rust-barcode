//! Blade helpers and a component for inline barcode markup (the `oxblade` feature).

use std::sync::Arc;

use oxblade::{
    engine::EnvironmentBuilder,
    error::{Error, ErrorKind, Result},
    extend::{ComponentContext, Output},
    loader::Loader,
    value::Value,
};

use crate::{
    BarcodeError,
    core::{GridStyle, LinearRenderOptions},
    services::{encode_linear, encode_matrix},
};

/// Register `barcode_svg`, `barcode_html`, `barcode_2d_svg`, and `<x-barcode />`.
/// The helpers correspond to milon/barcode's `getBarcodeSVG` and `getBarcodeHTML` methods.
///
/// ```
/// use laravel_rust_barcode::blade;
/// use oxblade::{engine::Environment, loader::MemoryLoader};
///
/// let env = blade::register(Environment::builder(MemoryLoader::new())).build();
/// let svg = env.render_str(r#"<x-barcode code="ITEM-7" />"#, Default::default())?;
/// assert!(svg.starts_with("<svg "));
/// # Ok::<(), oxblade::error::Error>(())
/// ```
pub fn register<L: Loader>(builder: EnvironmentBuilder<L>) -> EnvironmentBuilder<L> {
    builder
        .helper(
            "barcode_svg",
            Arc::new(|args| {
                helper("barcode_svg", args, |code, kind| {
                    Markup::Svg.linear(code, kind, LinearRenderOptions::default())
                })
            }),
        )
        .helper(
            "barcode_html",
            Arc::new(|args| {
                helper("barcode_html", args, |code, kind| {
                    Markup::Html.linear(code, kind, LinearRenderOptions::default())
                })
            }),
        )
        .helper(
            "barcode_2d_svg",
            Arc::new(|args| {
                helper("barcode_2d_svg", args, |code, kind| {
                    Markup::Svg.matrix(code, kind, GridStyle::default())
                })
            }),
        )
        .component(Barcode::OXBLADE_COMPONENT)
}

fn helper<'a>(
    name: &str,
    args: &[Value<'a>],
    render: impl FnOnce(&str, &str) -> std::result::Result<String, BarcodeError>,
) -> Result<Value<'a>> {
    let [code, kind] = args else {
        return Err(render_error(format!(
            "{name} expects two arguments: code and kind"
        )));
    };
    // Like MiniJinja, accept printable arguments. Convert even values marked as HTML
    // to input text, and mark only the renderer's output as safe.
    let code = code.display()?;
    let kind = kind.display()?;
    render(&code, &kind).map(Value::html).map_err(render_error)
}

fn render_error(error: impl std::fmt::Display) -> Error {
    Error::new(ErrorKind::Render, error.to_string(), None)
}

#[derive(Clone, Copy)]
enum Markup {
    Svg,
    Html,
}

impl Markup {
    fn linear(
        self,
        code: &str,
        kind: &str,
        options: LinearRenderOptions<'_>,
    ) -> std::result::Result<String, BarcodeError> {
        let bars = encode_linear(code.as_bytes(), kind)?;
        Ok(match self {
            Self::Svg => bars.svg(Some(code), true, options)?,
            Self::Html => bars.html(None, options)?,
        })
    }

    fn matrix(
        self,
        code: &str,
        kind: &str,
        style: GridStyle<'_>,
    ) -> std::result::Result<String, BarcodeError> {
        let grid = encode_matrix(code.as_bytes(), kind)?;
        Ok(match self {
            Self::Svg => grid.svg_inline(style)?,
            Self::Html => grid.html(style)?,
        })
    }
}

#[derive(serde::Deserialize, oxblade::Shape)]
struct Barcode {
    code: String,
    kind: Option<String>,
    format: Option<String>,
    width: Option<f64>,
    height: Option<f64>,
    color: Option<String>,
}

#[oxblade::component("barcode")]
impl Barcode {
    fn render(&self, _: &ComponentContext<'_, '_>, out: &mut Output) -> Result<()> {
        let format = match self.format.as_deref() {
            None | Some("svg") => Markup::Svg,
            Some("html") => Markup::Html,
            Some(_) => return Err(render_error("barcode format must be svg or html")),
        };
        let kind = self.kind.as_deref().unwrap_or("C128");
        let color = self.color.as_deref().unwrap_or("black");
        let name = kind.split_once(',').map_or(kind, |(name, _)| name);
        let markup = if ["QRCODE", "DATAMATRIX", "PDF417"]
            .iter()
            .any(|matrix| name.eq_ignore_ascii_case(matrix))
        {
            let default = match format {
                Markup::Svg => 3,
                Markup::Html => 10,
            };
            let width = matrix_dimension(self.width, default)?;
            let height = matrix_dimension(self.height, default)?;
            format.matrix(
                &self.code,
                kind,
                GridStyle::new().module(width, height).color(color),
            )
        } else {
            let options = LinearRenderOptions::new()
                .module_width(self.width.unwrap_or(2.0))
                .height(self.height.unwrap_or(30.0))
                .color(color);
            format.linear(&self.code, kind, options)
        };
        // Only the validated renderer's output is raw. Extra attributes are not forwarded.
        out.raw(&markup.map_err(render_error)?)
    }
}

fn matrix_dimension(value: Option<f64>, default: u16) -> Result<u16> {
    match value {
        None => Ok(default),
        Some(value) if (1.0..=100.0).contains(&value) && value.fract() == 0.0 => Ok(value as u16),
        Some(_) => Err(render_error(
            "matrix barcode dimensions must be whole numbers from 1 to 100",
        )),
    }
}
