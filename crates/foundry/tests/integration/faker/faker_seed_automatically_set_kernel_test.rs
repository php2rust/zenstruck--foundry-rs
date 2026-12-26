//! Upstream: zenstruck/foundry tests/Integration/Faker/FakerSeedAutomaticallySetKernelTest.php

use php2rs_zenstruck_foundry::faker_adapter::FakerAdapter;
use php2rs_zenstruck_foundry::functions::faker;

use super::save_and_reset_faker_seed;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};

/// `FakerSeedAutomaticallySetKernelTest` (`use Factories, ResetDatabase,
/// ResetFakerTestTrait;`).
fn class() -> TestClass {
    TestClass {
        globals: save_and_reset_faker_seed(),
        ..TestClass::new(
            "Zenstruck\\Foundry\\Tests\\Integration\\Faker\\FakerSeedAutomaticallySetKernelTest",
            Traits::FactoriesAndResetDatabase,
        )
    }
}

/// `faker_seed_does_not_change()`: `self::$currentSeed`.
fn seed_does_not_change(class: &TestClass) -> Option<i64> {
    let _test = KernelTest::start(class);
    ok(faker()); // triggers seeding

    let current_seed = FakerAdapter::faker_seed();
    assert!(current_seed.is_some());

    assert_eq!(current_seed, FakerAdapter::faker_seed());
    current_seed
}

#[test]
fn faker_seed_does_not_change() {
    seed_does_not_change(&class());
}

#[test]
fn faker_seed_does_not_change_between_tests() {
    let class = class();
    let current_seed = seed_does_not_change(&class);

    let _test = KernelTest::start(&class);
    assert_eq!(current_seed, FakerAdapter::faker_seed());
}
