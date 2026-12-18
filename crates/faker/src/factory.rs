//! Port of `Faker\Factory`: a generator with the providers of a locale.
//!
//! Only parts of the `en_US` providers are ported.
//!
//! Upstream: fakerphp/faker src/Faker/Factory.php

use crate::generator::Generator;

/// `Faker\Factory`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Factory;

impl Factory {
    /// `Factory::DEFAULT_LOCALE`.
    pub const DEFAULT_LOCALE: &'static str = "en_US";

    /// `Factory::create($locale)`: the default locale's generator.
    #[must_use]
    pub fn create() -> Generator {
        Generator::new()
    }
}
