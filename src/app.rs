use laravel::Application;
use laravel::config::ai::Ai;
use laravel::foundation::ApplicationBuilder;
use laravel_rust_copilot::CopilotServiceProvider;

use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_routing(|routing, _| {
            routing.web(routes::web).health("/up");
        })
        // laravel-rust-copilot registration is two steps:
        // 1. add the service provider, 2. add the provider to the Ai config.
        .with_providers(|providers| {
            providers.add(CopilotServiceProvider::default());
        })
        .with_config(|config, env| {
            let mut ai = Ai::from_env(env);

            ai.add_provider("copilot", laravel_rust_copilot::provider_config());

            config.set(ai);
        })
}

pub fn create() -> Application {
    configure().create()
}
