//! Upstream: zenstruck/foundry tests/Integration/ForceFactoriesTraitUsage/KernelTestCaseWithBothTraitsTest.php

use php2rs_compatibility_tools::value::PhpArray;

use super::kernel_test_case_without_factories_trait::CONFIGURATION;
use crate::fixture::create_one;
use crate::fixture::factories::Object1Factory;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// `KernelTestCaseWithBothTraitsTest` (`use Factories, ResetDatabase;`).
fn test() -> KernelTest {
    KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\ForceFactoriesTraitUsage\\KernelTestCaseWithBothTraitsTest",
        Traits::FactoriesAndResetDatabase,
    )
}

#[test]
fn should_not_throw() {
    let _test = test();

    create_one::<Object1Factory>(PhpArray::new());
}

#[test]
fn should_not_throw_even_when_kernel_is_booted() {
    let test = test();
    test.get(CONFIGURATION);

    create_one::<Object1Factory>(PhpArray::new());
    drop(test);
}
