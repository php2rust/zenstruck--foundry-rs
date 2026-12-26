//! Upstream: zenstruck/foundry tests/Integration/Faker/FakerSeedShouldNotChangeIfSeedIsNotManagedByFoundryTest.php

use php2rs_zenstruck_foundry::faker_adapter::FakerAdapter;

use super::{save_and_reset_faker_seed, set_faker_seed, word};
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};

/// `FakerSeedShouldNotChangeIfSeedIsNotManagedByFoundryTest` (`use
/// Factories, ResetDatabase, ResetFakerTestTrait;`), on the environment
/// `faker_seed_not_managed`.
fn class() -> TestClass {
    TestClass {
        globals: save_and_reset_faker_seed(),
        environment: Some("faker_seed_not_managed"),
        ..TestClass::new(
            "Zenstruck\\Foundry\\Tests\\Integration\\Faker\\FakerSeedShouldNotChangeIfSeedIsNotManagedByFoundryTest",
            Traits::FactoriesAndResetDatabase,
        )
    }
}

fn assert_seed_is_null(class: &TestClass) {
    let _test = KernelTest::start(class);
    // usually triggers seeding
    word();

    assert_eq!(None, FakerAdapter::faker_seed());
}

#[test]
fn faker_seed_is_null_if_not_forced() {
    assert_seed_is_null(&class());
}

#[test]
fn faker_seed_still_null() {
    let class = class();
    assert_seed_is_null(&class);

    assert_seed_is_null(&class);
}

/// Without Foundry's PHPUnit extension, no test id is available, so the
/// run's seed is used as-is.
fn assert_seed_is_forced(class: &TestClass) {
    let _test = KernelTest::start(class);
    assert_eq!("quia", word());
    assert_eq!(Some(4321), FakerAdapter::faker_seed());
}

/// `#[WithEnvironmentVariable('FOUNDRY_FAKER_SEED', '4321')]`.
fn force_by_env_var(class: &TestClass) {
    set_faker_seed(&class.globals, Some("4321"));
    assert_seed_is_forced(class);
    set_faker_seed(&class.globals, None);
}

#[test]
fn faker_seed_can_still_be_forced_by_env_var() {
    force_by_env_var(&class());
}

#[test]
fn faker_seed_can_still_be_forced_by_env_var_2() {
    let class = class();
    force_by_env_var(&class);

    // the seed forced earlier in the run is still in effect
    assert_seed_is_forced(&class);
}
