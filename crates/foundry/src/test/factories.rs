//! Port of the `Factories` trait: boots Foundry before each test and
//! shuts it down after.
//!
//! A Rust test calls [`boot_foundry`] where PHPUnit runs the `#[Before]`
//! hook and [`shutdown_foundry`] where it runs the `#[After]` one. The
//! PHPUnit extension (`FoundryExtension`) and unit tests
//! (`UnitTestConfig`) are not ported: the test is a `KernelTestCase`.
//!
//! Upstream: zenstruck/foundry src/Test/Factories.php

#![expect(
    clippy::disallowed_types,
    reason = "the boot closure is shared by the configuration's users (Arc)"
)]

use std::sync::Arc;

use php_value::{Thrown, Value};

use crate::configuration::{Configuration, Instance};
use crate::exception::logic;
use crate::services::configuration_of;

/// The `.zenstruck_foundry.configuration` service of the test's
/// container (`static::getContainer()->get(...)`), or `None` when the
/// container has no such service.
pub type ConfigurationService = dyn Fn() -> Result<Option<Value>, Thrown>;

/// `_bootFoundry()` for a `KernelTestCase`.
pub fn boot_foundry(configuration_service: impl Fn() -> Result<Option<Value>, Thrown> + 'static) {
    // integration test
    Configuration::boot(Instance::Closure(Arc::new(move || {
        let Some(service) = configuration_service()? else {
            return Err(logic(
                "ZenstruckFoundryBundle is not enabled. Ensure it is added to your config/bundles.php.",
            ));
        };
        configuration_of(&service)
    })));
}

/// `_shutdownFoundry()`.
pub fn shutdown_foundry() {
    Configuration::shutdown();
}
