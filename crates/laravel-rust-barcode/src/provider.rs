use std::path::PathBuf;

use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::{Dns1d, Dns2d, core::Store, services::Location};

/// Laravel's barcode configuration, corresponding to PHP's `barcode.store_path`.
#[derive(Clone, Debug, Default)]
pub struct BarcodeConfig {
    /// Directory for rendered images. Defaults to the application's public directory.
    pub store_path: Option<PathBuf>,
    /// Public path prefix for the image directory. Defaults to the site root.
    pub public_path: String,
}

/// Registers the two immutable barcode services and the enabled MiniJinja or Blade extensions.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_barcode::BarcodeServiceProvider;
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(BarcodeServiceProvider);
/// });
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct BarcodeServiceProvider;

impl ServiceProvider for BarcodeServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(BarcodeConfig {
            store_path: env.get::<String>("BARCODE_STORE_PATH").map(PathBuf::from),
            public_path: env.get::<String>("BARCODE_PUBLIC_PATH").unwrap_or_default(),
        });
        #[cfg(feature = "oxblade")]
        oxblade_laravel::try_register_blade_extensions(config, |builder, _| {
            Ok(crate::blade::register(builder))
        });
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(|app: Container| async move { Ok(Dns1d(location(app.config()))) });
        app.singleton(|app: Container| async move { Ok(Dns2d(location(app.config()))) });
        #[cfg(feature = "minijinja")]
        app.views().minijinja(crate::views::register);
    }
}

fn location(config: &Config) -> Location {
    let section = config.get::<BarcodeConfig>().cloned().unwrap_or_default();
    let dir = section.store_path.unwrap_or_else(|| config.app.public_path(""));
    let path = section.public_path.trim_matches('/');
    let public_path = if path.is_empty() {
        String::new()
    } else {
        format!("/{path}")
    };
    let public_url = format!("{}{}", config.app.url.trim_end_matches('/'), public_path);
    Location {
        store: Store::new(dir),
        public_path,
        public_url,
    }
}
