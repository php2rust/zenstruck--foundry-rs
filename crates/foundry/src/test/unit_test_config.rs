//! Port of `UnitTestConfig`: the configuration that the `Factories` trait
//! boots in a unit test (a test that is not a `KernelTestCase`).
//!
//! The static state of the PHP class is per thread here: each Rust test
//! runs on its own thread, as each PHP test run is its own process.
//! `$faker->unique(true)` is not ported (Faker's `unique()` is not).
//!
//! Upstream: zenstruck/foundry src/Test/UnitTestConfig.php

#![expect(
    clippy::disallowed_types,
    reason = "the generator is shared by the configuration and its users (Arc), as PHP shares objects"
)]

use std::cell::RefCell;
use std::env;
use std::sync::Arc;

use faker::Generator;

use crate::configuration::{AutoRefresh, Configuration};
use crate::factory_registry::FactoryRegistry;
use crate::faker_adapter::FakerAdapter;
use crate::object::instantiator::{Instantiator, InstantiatorCallable};
use crate::story::StoryRegistry;

/// The static properties of `UnitTestConfig`.
struct Statics {
    instantiator: Option<InstantiatorCallable>,
    faker: Option<Arc<Generator>>,
    manage_faker_seed: bool,
}

thread_local! {
    static STATICS: RefCell<Statics> = const {
        RefCell::new(Statics {
            instantiator: None,
            faker: None,
            manage_faker_seed: true,
        })
    };
}

/// `Zenstruck\Foundry\Test\UnitTestConfig`.
#[derive(Debug, Clone, Copy)]
pub struct UnitTestConfig;

impl UnitTestConfig {
    /// `UnitTestConfig::configure($instantiator, $faker,
    /// $manageFakerSeed)`.
    pub fn configure(
        instantiator: Option<InstantiatorCallable>,
        faker: Option<Arc<Generator>>,
        manage_faker_seed: bool,
    ) {
        STATICS.with_borrow_mut(|statics| {
            statics.instantiator = instantiator;
            statics.faker = faker;
            statics.manage_faker_seed = manage_faker_seed;
        });
    }

    /// `UnitTestConfig::build()`.
    #[must_use]
    pub fn build() -> Configuration {
        let (instantiator, faker, manage_faker_seed) = STATICS.with_borrow(|statics| {
            (
                statics.instantiator.clone(),
                statics.faker.clone(),
                statics.manage_faker_seed,
            )
        });
        let faker = faker.unwrap_or_else(|| Arc::new(faker::Factory::create()));
        let seed_from_env = env::var("FOUNDRY_FAKER_SEED")
            .ok()
            .and_then(|seed| seed.trim().parse::<i64>().ok());

        Configuration::new(
            Arc::new(FactoryRegistry::default()),
            Arc::new(FakerAdapter::new(
                faker,
                None,
                seed_from_env,
                manage_faker_seed,
            )),
            instantiator.unwrap_or_else(|| Instantiator::with_constructor().into()),
            Arc::new(StoryRegistry::without_services(false)),
            None,
            false,
            None,
            AutoRefresh::default(),
            None,
        )
    }
}
