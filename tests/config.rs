use laravel::Application;
use laravel_config_validation::{ValidateConfig, ValidateConfigProvider, Validator};

struct InventoryConfig {
    endpoint: Option<&'static str>,
    batch_size: u16,
}

impl ValidateConfig for InventoryConfig {
    fn validate(&self, validator: &mut Validator) {
        validator.require_non_blank("INVENTORY_ENDPOINT", self.endpoint);
        validator.require_range("INVENTORY_BATCH_SIZE", self.batch_size, 1..=20);
    }
}

#[test]
fn aggregates_in_order_without_disclosing_values() {
    let mut validator = Validator::default();
    validator.require_non_blank("ENDPOINT", Some("    "));
    validator.require_range("BATCH_SIZE", 9999, 1..=20);
    let errors = validator.finish().unwrap_err();
    assert_eq!(errors.violations()[0].field, "ENDPOINT");
    assert_eq!(errors.violations()[1].field, "BATCH_SIZE");
    assert!(!errors.to_string().contains("9999"));
}

fn application(settings: Option<InventoryConfig>) -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_config(|config, _| {
            if let Some(settings) = settings {
                config.set(settings);
            }
        })
        .with_providers(|providers| {
            providers.add(ValidateConfigProvider::<InventoryConfig>::new());
        })
        .create()
}

#[tokio::test]
async fn invalid_application_configuration_fails_boot() {
    let app = application(Some(InventoryConfig {
        endpoint: None,
        batch_size: 0,
    }));
    let error = app.boot().await.unwrap_err();
    let diagnostic = format!("{error:?}");
    assert!(diagnostic.contains("INVENTORY_ENDPOINT"), "{diagnostic}");
    assert!(diagnostic.contains("INVENTORY_BATCH_SIZE"), "{diagnostic}");
}

#[tokio::test]
async fn missing_section_yields_a_diagnostic() {
    let error = application(None).boot().await.unwrap_err();
    let diagnostic = format!("{error:?}");
    assert!(
        diagnostic.contains("must be registered with Laravel"),
        "{diagnostic}"
    );
}

#[tokio::test]
async fn valid_application_configuration_can_boot() {
    application(Some(InventoryConfig {
        endpoint: Some("https://example.com/inventory"),
        batch_size: 1,
    }))
    .boot()
    .await
    .unwrap();
}
