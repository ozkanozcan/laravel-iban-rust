use ::laravel::config::{Config, Env};
use ::laravel::container::Registrar;
use ::laravel::foundation::ServiceProvider;

use crate::integration::config::IbanConfig;

/// Registers the `iban` config section, the configured [`IbanPolicy`](crate::IbanPolicy) singleton and, with the
/// `minijinja` feature, the `iban` and `iban_electronic` template filters.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_iban::IbanServiceProvider);
/// })
/// ```
///
/// Resolve the policy anywhere with `laravel::resolve::<IbanPolicy>().await?` or
/// `Inject<IbanPolicy>`.
#[derive(Debug, Clone, Copy, Default)]
pub struct IbanServiceProvider;

impl ServiceProvider for IbanServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        #[cfg(feature = "minijinja")]
        crate::integration::templates::register(app);

        app.singleton(async |app| Ok(app.config().section::<IbanConfig>().policy()));
    }
}
