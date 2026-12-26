//! Upstream: zenstruck/foundry tests/Integration/Faker/FakerSeedSetFromEnvVarKernelTest.php

use php2rs_zenstruck_foundry::faker_adapter::FakerAdapter;

use super::{save_and_reset_faker_seed, word};
use crate::kernel::foundry_test::{KernelTest, TestClass, Traits};

/// `FakerSeedSetFromEnvVarKernelTest` (`use Factories, ResetDatabase,
/// ResetFakerTestTrait;`), on the environment `faker_seed_env_var`.
fn class() -> TestClass {
    TestClass {
        globals: save_and_reset_faker_seed(),
        environment: Some("faker_seed_env_var"),
        ..TestClass::new(
            "Zenstruck\\Foundry\\Tests\\Integration\\Faker\\FakerSeedSetFromEnvVarKernelTest",
            Traits::FactoriesAndResetDatabase,
        )
    }
}

/// Both tests of the class: without Foundry's PHPUnit extension, no test
/// id is available, so the run's seed is used as-is.
fn assert_seed(class: &TestClass) {
    let _test = KernelTest::start(class);
    assert_eq!("quia", word());
    assert_eq!(Some(4321), FakerAdapter::faker_seed());
}

#[test]
fn faker_seed_can_be_set_by_environment_variable() {
    assert_seed(&class());
}

#[test]
fn faker_seed_is_already_set() {
    let class = class();
    assert_seed(&class);

    assert_seed(&class);
}
