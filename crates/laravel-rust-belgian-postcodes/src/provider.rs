//! The Laravel for Rust service provider for Belgian postcodes.

use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;

use crate::service::BelgianPostcodes;

/// Registers the [`BelgianPostcodes`] singleton service in the Laravel for Rust container.
///
/// Add it to your application's providers:
///
/// ```
/// use laravel::Application;
/// use laravel_rust_belgian_postcodes::BelgianPostcodesServiceProvider;
///
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(BelgianPostcodesServiceProvider::new());
/// });
/// ```
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub struct BelgianPostcodesServiceProvider;

impl BelgianPostcodesServiceProvider {
    /// Creates a new [`BelgianPostcodesServiceProvider`].
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl ServiceProvider for BelgianPostcodesServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.singleton(|_app: Container| async move { Ok(BelgianPostcodes::new()) });
    }
}
