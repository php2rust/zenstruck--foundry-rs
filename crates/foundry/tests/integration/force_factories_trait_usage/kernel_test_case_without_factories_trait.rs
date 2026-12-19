//! `KernelTestCaseWithoutFactoriesTrait`: a test that does not use the
//! `Factories` trait but boots and shuts down Foundry.
//!
//! Upstream: zenstruck/foundry tests/Integration/ForceFactoriesTraitUsage/KernelTestCaseWithoutFactoriesTrait.php

use crate::kernel::foundry_test::{KernelTest, Traits};

/// `.zenstruck_foundry.configuration`.
pub const CONFIGURATION: &str = ".zenstruck_foundry.configuration";

/// `not_using_foundry_should_not_throw()`.
pub fn not_using_foundry(class: &'static str, traits: Traits) {
    KernelTest::new(class, traits).boot_foundry();
}

/// `not_using_foundry_should_not_throw_even_when_container_is_used()`.
pub fn not_using_foundry_when_container_is_used(class: &'static str, traits: Traits) {
    let test = KernelTest::new(class, traits);
    test.boot_foundry();

    assert!(!test.get(CONFIGURATION).is_null());
    drop(test);
}
