# Laravel Config Validation

Check Laravel Rust configuration at boot and get all validation failures for a section together. Built-in checks cover non-blank values and inclusive ranges. Use custom checks for cross-field dependencies and application rules.

Requires Laravel Rust 0.2 and Rust 1.99 or later.

```sh
cargo add laravel-config-validation --git https://github.com/byteminus/laravel-config-validation --tag v0.1.0
```

Implement validation for a registered configuration section.

```rust
use laravel::config::Section;
use laravel_config_validation::{ValidateConfig, Validator};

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
```

Register the provider in your existing Laravel application builder.

```rust
.with_providers(|providers| {
    providers.add(laravel_config_validation::ValidateConfigProvider::<InventoryConfig>::new());
})
```

A failing section stops Laravel before it serves requests. Built-in diagnostics print the expected conditions while omitting setting values. Pass safe requirement text to custom checks because Laravel can include that text in its startup logs.

If Laravel cannot parse an environment variable into its field type, parsing errors surface before this validator runs. The provider checks the final typed configuration just before serving.

The `examples/inventory.rs` example shows explicit section discovery for a standalone binary. Run `cargo test --all-targets` to verify boot behavior.

MIT
