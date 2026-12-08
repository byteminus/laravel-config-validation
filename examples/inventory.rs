use std::process::ExitCode;

use laravel::Application;
use laravel::config::Section;
use laravel_config_validation::{ValidateConfig, ValidateConfigProvider, Validator};

#[derive(Clone, Section)]
struct InventoryConfig {
    #[env("INVENTORY_ENDPOINT")]
    endpoint: Option<String>,
    #[env("INVENTORY_BATCH_SIZE", default = 100)]
    batch_size: u16,
}

impl ValidateConfig for InventoryConfig {
    fn validate(&self, validator: &mut Validator) {
        validator.require_non_blank("INVENTORY_ENDPOINT", self.endpoint.as_deref());
        validator.require_range("INVENTORY_BATCH_SIZE", self.batch_size, 1..=1000);
    }
}

fn main() -> ExitCode {
    Application::configure()
        .with_config(|config, env| {
            config.discover(env!("CARGO_CRATE_NAME"), env);
        })
        .with_providers(|providers| {
            providers.add(ValidateConfigProvider::<InventoryConfig>::new());
        })
        .run()
}
