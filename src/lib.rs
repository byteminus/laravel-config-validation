//! Collect configuration errors and fail Laravel boot with actionable messages.

use std::any::type_name;
use std::error::Error;
use std::fmt;
use std::marker::PhantomData;
use std::ops::RangeInclusive;

use laravel::container::Container;
use laravel::foundation::ServiceProvider;

/// A configuration requirement that was not satisfied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    /// A public field, environment key, or section name.
    pub field: &'static str,
    /// A description of what the configuration requires.
    pub requirement: String,
}

/// One or more configuration violations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigErrors(Vec<Violation>);

impl ConfigErrors {
    /// Returns violations in the order the checks ran.
    pub fn violations(&self) -> &[Violation] {
        &self.0
    }
}

impl fmt::Display for ConfigErrors {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "invalid configuration")?;
        for violation in &self.0 {
            write!(
                formatter,
                "\n- {}: {}",
                violation.field, violation.requirement
            )?;
        }
        Ok(())
    }
}

impl Error for ConfigErrors {}

/// Accumulates failures without including actual setting values in diagnostics.
#[derive(Default)]
pub struct Validator {
    violations: Vec<Violation>,
}

impl Validator {
    /// Records a failure unless the condition is true.
    ///
    /// Pass a diagnostic requirement safe to display in application logs.
    pub fn check(&mut self, field: &'static str, condition: bool, requirement: impl Into<String>) {
        if !condition {
            self.violations.push(Violation {
                field,
                requirement: requirement.into(),
            });
        }
    }

    /// Requires a present string with at least one non-whitespace character.
    pub fn require_non_blank(&mut self, field: &'static str, value: Option<&str>) {
        self.check(
            field,
            value.is_some_and(|text| !text.trim().is_empty()),
            "must be set and non-blank",
        );
    }

    /// Requires an integer in an inclusive range.
    pub fn require_range<T>(&mut self, field: &'static str, value: T, allowed: RangeInclusive<T>)
    where
        T: fmt::Display + PartialOrd,
    {
        if !allowed.contains(&value) {
            self.check(
                field,
                false,
                format!(
                    "must be between {} and {} inclusive",
                    allowed.start(),
                    allowed.end()
                ),
            );
        }
    }

    /// Returns all failures, or succeeds if every check passed.
    pub fn finish(self) -> Result<(), ConfigErrors> {
        if self.violations.is_empty() {
            return Ok(());
        }
        Err(ConfigErrors(self.violations))
    }
}

/// Checks applied to a Laravel application configuration section.
pub trait ValidateConfig: Send + Sync + 'static {
    /// Adds this section's validation checks.
    fn validate(&self, validator: &mut Validator);
}

/// A provider that validates a typed configuration section before serving.
pub struct ValidateConfigProvider<T>(PhantomData<T>);

impl<T> ValidateConfigProvider<T> {
    /// Constructs a provider for section type `T`.
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<T> Default for ValidateConfigProvider<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: ValidateConfig> ServiceProvider for ValidateConfigProvider<T> {
    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let mut validator = Validator::default();
        match app.config().get::<T>() {
            Some(section) => section.validate(&mut validator),
            None => validator.check(type_name::<T>(), false, "must be registered with Laravel"),
        }
        validator.finish()?;
        Ok(())
    }
}
