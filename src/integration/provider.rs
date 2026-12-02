use ::laravel::config::{Config, Env};
use ::laravel::container::Registrar;
use ::laravel::foundation::ServiceProvider;

use crate::client::TwilioClient;
use crate::integration::config::TwilioConfig;

/// Registers the `twilio` config section, the [`TwilioClient`] singleton and `twilio:test`.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_twilio::TwilioServiceProvider);
/// })
/// ```
///
/// Resolve the client anywhere with `laravel::resolve::<TwilioClient>().await?` or
/// `Inject<TwilioClient>`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TwilioServiceProvider;

impl ServiceProvider for TwilioServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            let settings = app.config().section::<TwilioConfig>();

            Ok(TwilioClient::new(settings.client_config())?)
        });

        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
