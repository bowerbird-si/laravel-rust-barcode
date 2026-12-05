use laravel::view::minijinja::{Environment, Error, ErrorKind, Value};

use crate::{
    BarcodeError,
    core::{GridStyle, LinearRenderOptions},
    services::{encode_linear, encode_matrix},
};

pub(crate) fn register(env: &mut Environment<'static>) {
    env.add_function("barcode_svg", |code: String, kind: String| {
        let markup = encode_linear(code.as_bytes(), &kind)
            .and_then(|bars| Ok(bars.svg(Some(&code), true, LinearRenderOptions::default())?));
        safe(markup)
    });
    env.add_function("barcode_html", |code: String, kind: String| {
        let markup = encode_linear(code.as_bytes(), &kind)
            .and_then(|bars| Ok(bars.html(None, LinearRenderOptions::default())?));
        safe(markup)
    });
    env.add_function("barcode_2d_svg", |code: String, kind: String| {
        let markup =
            encode_matrix(code.as_bytes(), &kind).and_then(|grid| Ok(grid.svg_inline(GridStyle::default())?));
        safe(markup)
    });
}

fn safe(result: Result<String, BarcodeError>) -> Result<Value, Error> {
    result
        .map(Value::from_safe_string)
        .map_err(|error| Error::new(ErrorKind::InvalidOperation, error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::view::minijinja::AutoEscape;

    #[test]
    fn inline_svg_is_safe_and_escapes_payload_text() {
        let mut env = Environment::new();
        env.set_auto_escape_callback(|_| AutoEscape::Html);
        register(&mut env);
        let svg = env
            .render_str(
                "{{ barcode_svg(payload, 'C39E') }}",
                laravel::view::minijinja::context! { payload => "<script>" },
            )
            .unwrap();
        assert!(svg.starts_with("<svg "));
        assert!(svg.contains("&lt;script&gt;"));
        assert!(!svg.contains("<script>"));
    }
    #[test]
    fn matrix_svg_is_an_inline_fragment() {
        let mut env = Environment::new();
        env.set_auto_escape_callback(|_| AutoEscape::Html);
        register(&mut env);
        let svg = env
            .render_str("{{ barcode_2d_svg('demo', 'QRCODE') }}", ())
            .unwrap();
        assert!(svg.starts_with("<svg "));
        assert!(!svg.contains("<!DOCTYPE"));
    }
}
