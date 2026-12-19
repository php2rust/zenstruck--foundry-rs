//! Upstream: zenstruck/foundry tests/Integration/Persistence/GenericFactoryUsingBeforeHooksAndResetDatabaseTraitTest.php

use super::generic_factory_using_before_hooks_test_case as case;
use crate::kernel::foundry_test::{KernelTest, Traits};

/// The test: `#[Before(10)]` `ResetDatabase`, `#[Before(5)]` `Factories`,
/// then the hooks of `GenericFactoryUsingBeforeHooksTrait`.
fn test() -> KernelTest {
    let test = KernelTest::new(
        "Zenstruck\\Foundry\\Tests\\Integration\\Persistence\\GenericFactoryUsingBeforeHooksAndResetDatabaseTraitTest",
        Traits::FactoriesAndResetDatabase,
    );
    case::set_up();
    test
}

#[test]
fn assert_objects_created() {
    let _test = test();

    case::assert_objects_created();
}

#[test]
fn assert_objects_created_2() {
    let _test = test();

    case::assert_objects_created();
}
