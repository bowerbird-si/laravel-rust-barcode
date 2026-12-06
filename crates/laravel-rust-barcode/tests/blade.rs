//! Render barcodes with the published Oxblade engine and Laravel adapter.
#![cfg(feature = "oxblade")]
#![allow(clippy::unwrap_used)]

use laravel_rust_barcode::blade;
use oxblade::{
    engine::Environment,
    loader::MemoryLoader,
    value::{Value, ValueMap},
};

fn environment() -> Environment<MemoryLoader> {
    blade::register(Environment::builder(MemoryLoader::new())).build()
}

#[test]
fn helpers_render_safe_inline_markup() {
    let env = environment();
    let svg = env
        .render_str("{{ barcode_svg('ITEM-7', 'C128') }}", ValueMap::new())
        .unwrap();
    assert!(svg.starts_with("<svg "));
    assert!(svg.contains("<text "));
    assert!(svg.contains(">ITEM-7</text>"));
    let number = env
        .render_str("{{ barcode_svg(123, 'C128') }}", ValueMap::new())
        .unwrap();
    let text = env
        .render_str("{{ barcode_svg('123', 'C128') }}", ValueMap::new())
        .unwrap();
    assert_eq!(number, text);

    let html = env
        .render_str("{{ barcode_html('ITEM-7', 'c39') }}", ValueMap::new())
        .unwrap();
    assert!(html.starts_with("<div "));
    assert!(html.contains("background-color:black"));
    assert!(!html.contains("ITEM-7"));

    for kind in ["QRCODE,M", "DATAMATRIX", "PDF417"] {
        let svg = env
            .render_str(
                &format!("{{{{ barcode_2d_svg('ITEM-7', '{kind}') }}}}"),
                ValueMap::new(),
            )
            .unwrap();
        assert!(svg.starts_with("<svg "), "{kind}");
        assert!(svg.contains("<rect "), "{kind}");
        assert!(!svg.contains("<!DOCTYPE"), "{kind}");
    }
}

#[test]
fn component_renders_defaults_and_custom_dimensions() {
    let env = environment();
    let default = env
        .render_str(r#"<x-barcode code="ITEM-7" />"#, ValueMap::new())
        .unwrap();
    let helper = env
        .render_str("{{ barcode_svg('ITEM-7', 'C128') }}", ValueMap::new())
        .unwrap();
    assert_eq!(default, helper);

    let linear = env
        .render_str(
            r##"<x-barcode code="ITEM-7" kind="C128" width="2.5" :height="48" color="#333" format="html" />"##,
            ValueMap::new(),
        )
        .unwrap();
    assert!(linear.starts_with("<div "));
    assert!(linear.contains("background-color:#333;width:5px;height:48px"));

    let matrix = env
        .render_str(
            r#"<x-barcode code="ITEM-7" kind="qrcode,M" width="4" color="navy" />"#,
            ValueMap::new(),
        )
        .unwrap();
    assert!(matrix.starts_with("<svg "));
    assert!(matrix.contains("fill=\"navy\""));
    assert!(matrix.contains("width=\"4\" height=\"3\""));

    let matrix_html = env
        .render_str(
            r#"<x-barcode code="ITEM-7" kind="DATAMATRIX" height="5" format="html" />"#,
            ValueMap::new(),
        )
        .unwrap();
    assert!(matrix_html.starts_with("<div "));
    assert!(matrix_html.contains("width:10px;height:5px"));
}

#[test]
fn invalid_inputs_return_template_errors() {
    let env = environment();
    for (template, expected) in [
        ("{{ barcode_svg('ITEM-7') }}", "expects two arguments"),
        ("{{ barcode_html([42], 'C128') }}", "cannot be printed"),
        ("{{ barcode_2d_svg('demo', 'QRCODE,Z') }}", "invalid"),
        (r#"<x-barcode />"#, "code"),
        (
            r#"<x-barcode code="ABC" kind="EAN13" />"#,
            "Unable to encode barcode",
        ),
        (
            r#"<x-barcode code="ABC" kind="unknown" />"#,
            "Unsupported barcode type",
        ),
        (
            r#"<x-barcode code="ABC" format="png" />"#,
            "format must be svg or html",
        ),
        (
            r#"<x-barcode code="ABC" width="0" />"#,
            "rendering limits exceeded",
        ),
        (
            r#"<x-barcode code="ABC" kind="QRCODE" width="1.5" />"#,
            "whole numbers",
        ),
    ] {
        let error = env.render_str(template, ValueMap::new()).unwrap_err();
        assert!(error.to_string().contains(expected), "{template}: {error}");
    }
}

#[test]
fn markup_values_remain_data_and_extra_attributes_are_not_forwarded() {
    let env = environment();
    let payload = r#"<script>alert("x")</script>&'"#;
    for value in [Value::string(payload), Value::html(payload)] {
        let data = ValueMap::from([("payload".into(), value)]);
        let helper = env
            .render_str("{{ barcode_svg(payload, 'C39E') }}", data.clone())
            .unwrap();
        let component = env
            .render_str(
                r#"<x-barcode :code="payload" kind="C39E" :onload="payload" :style="payload" />"#,
                data,
            )
            .unwrap();
        assert_eq!(helper, component);
        assert!(component.contains("&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt;&amp;&#39;"));
        assert!(!component.contains("<script>"));
        assert!(!component.contains("onload="));
        assert!(!component.contains("style="));
    }

    for template in [
        r#"<x-barcode code="ITEM-7" :color="payload" />"#,
        r#"<x-barcode code="ITEM-7" kind="QRCODE" :color="payload" format="html" />"#,
        r#"<x-barcode code="ITEM-7" :width="payload" />"#,
        r#"<x-barcode code="ITEM-7" :height="payload" />"#,
        r#"<x-barcode code="ITEM-7" :format="payload" />"#,
        r#"<x-barcode code="ITEM-7" :kind="payload" />"#,
    ] {
        let data = ValueMap::from([("payload".into(), Value::html(r#"red" onload="alert(1)"#))]);
        assert!(env.render_str(template, data).is_err(), "{template}");
    }
}

#[tokio::test]
async fn laravel_provider_registers_helpers_and_component() -> Result<(), Box<dyn std::error::Error>> {
    use laravel::{Application, view::view};
    use laravel_rust_barcode::BarcodeServiceProvider;
    use oxblade_laravel::{BladeEngine, BladeServiceProvider};

    let root = tempfile::tempdir()?;
    let views = root.path().join("resources/views");
    std::fs::create_dir_all(&views)?;
    std::fs::write(
        views.join("page.blade.html"),
        "{{ barcode_svg('ITEM-7', 'C128') }}|{{ barcode_html('ITEM-7', 'C128') }}|\
         {{ barcode_2d_svg('ITEM-7', 'QRCODE,M') }}|<x-barcode code=\"ITEM-7\" />",
    )?;
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
            providers.add(BarcodeServiceProvider);
        })
        .create();
    app.boot().await.map_err(|error| error.to_string())?;
    let html = app
        .scope(async || view("page", ()).render().map(|value| value.into_string()))
        .await
        .map_err(|error| error.to_string())?;
    let parts: Vec<_> = html.split('|').collect();
    assert_eq!(parts.len(), 4);
    assert!(parts[0].starts_with("<svg "));
    assert!(parts[1].starts_with("<div "));
    assert!(parts[2].starts_with("<svg "));
    assert_eq!(parts[0], parts[3]);
    Ok(())
}
