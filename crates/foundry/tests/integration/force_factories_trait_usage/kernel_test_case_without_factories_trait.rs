//! `KernelTestCaseWithoutFactoriesTrait`: a test that does not use the
//! `Factories` trait but boots and shuts down Foundry.
//!
//! Upstream: zenstruck/foundry tests/Integration/ForceFactoriesTraitUsage/KernelTestCaseWithoutFactoriesTrait.php

use php_value::PhpArray;
use symfony_deprecation_contracts::collect;

use crate::fixture::create_one;
use crate::fixture::factories::Object1Factory;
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

/// `Object1Factory::createOne()` after `assertDeprecation()`.
#[track_caller]
fn assert_deprecation() {
    let (_, deprecations) = collect(|| create_one::<Object1Factory>(PhpArray::new()));

    // `expectUserDeprecationMessageMatches()`: one of them matches
    let messages: Vec<_> = deprecations
        .iter()
        .map(|deprecation| String::from_utf8_lossy(&deprecation.message))
        .collect();
    assert!(
        messages.iter().any(|message| message.contains(
            "In order to use Foundry correctly, you must use the trait \"Zenstruck\\Foundry\\Test\\Factories"
        )),
        "{messages:?}"
    );
}

/// `using_foundry_without_trait_should_throw()`.
pub fn using_foundry_without_trait(class: &'static str, traits: Traits) {
    let test = KernelTest::new(class, traits);
    test.boot_foundry();

    assert_deprecation();
    drop(test);
}

/// `using_foundry_without_trait_should_throw_even_when_kernel_is_booted()`.
pub fn using_foundry_without_trait_when_kernel_is_booted(class: &'static str, traits: Traits) {
    let test = KernelTest::new(class, traits);
    test.boot_foundry();
    test.get(CONFIGURATION);

    assert_deprecation();
    drop(test);
}
