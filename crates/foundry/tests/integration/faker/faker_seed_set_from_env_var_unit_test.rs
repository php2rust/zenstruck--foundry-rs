//! Upstream: zenstruck/foundry tests/Integration/Faker/FakerSeedSetFromEnvVarUnitTest.php

use std::env;

use php2rs_zenstruck_foundry::faker_adapter::FakerAdapter;

use super::word;
use crate::fixture::factories;
use crate::kernel::own_process::in_own_process;

/// Both tests of the class: without Foundry's PHPUnit extension, no test
/// id is available, so the run's seed is used as-is.
fn assert_seed() {
    let _foundry = factories();
    assert_eq!(
        Ok("1234"),
        env::var("FOUNDRY_FAKER_SEED").as_deref(),
        "Default seed should be 1234"
    );
    assert_eq!("architecto", word());
    assert_eq!(Some(1234), FakerAdapter::faker_seed());
}

#[test]
fn faker_seed_is_set_from_env_var() {
    in_own_process(
        module_path!(),
        "faker_seed_is_set_from_env_var",
        Some("1234"),
        assert_seed,
    );
}

#[test]
fn faker_seed_does_not_change() {
    in_own_process(
        module_path!(),
        "faker_seed_does_not_change",
        Some("1234"),
        || {
            assert_seed();

            assert_seed();
        },
    );
}
