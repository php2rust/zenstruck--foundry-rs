//! Upstream: zenstruck/foundry tests/Integration/Faker/FakerSeedAutomaticallySetUnitTest.php

use php2rs_zenstruck_foundry::faker_adapter::FakerAdapter;
use php2rs_zenstruck_foundry::functions::faker;

use crate::fixture::factories;
use crate::integration::persistence::generic_factory_test_case::ok;
use crate::kernel::own_process::in_own_process;

/// `faker_seed_does_not_change()`: `self::$currentSeed`.
fn seed_does_not_change() -> Option<i64> {
    let _foundry = factories();
    ok(faker()); // triggers seeding

    let current_seed = FakerAdapter::faker_seed();
    assert!(current_seed.is_some());

    assert_eq!(current_seed, FakerAdapter::faker_seed());
    current_seed
}

#[test]
fn faker_seed_does_not_change() {
    in_own_process(module_path!(), "faker_seed_does_not_change", None, || {
        seed_does_not_change();
    });
}

#[test]
fn faker_seed_does_not_change_between_tests() {
    in_own_process(
        module_path!(),
        "faker_seed_does_not_change_between_tests",
        None,
        || {
            let current_seed = seed_does_not_change();

            let _foundry = factories();
            assert_eq!(current_seed, FakerAdapter::faker_seed());
        },
    );
}
