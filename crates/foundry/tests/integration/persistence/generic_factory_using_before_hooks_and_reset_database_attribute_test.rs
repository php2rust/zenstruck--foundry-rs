//! Upstream: zenstruck/foundry tests/Integration/Persistence/GenericFactoryUsingBeforeHooksAndResetDatabaseAttributeTest.php

use foundry::phpunit::Attribute;

use super::generic_factory_using_before_hooks_test_case as case;
use crate::kernel::foundry_test::{KernelTest, TestClass};

/// The test of `#[ResetDatabase]
/// GenericFactoryUsingBeforeHooksAndResetDatabaseAttributeTest`.
fn test() -> KernelTest {
    let test = KernelTest::set_up(
        &TestClass::with_extension(
            "Zenstruck\\Foundry\\Tests\\Integration\\Persistence\\GenericFactoryUsingBeforeHooksAndResetDatabaseAttributeTest",
            vec![Attribute::ResetDatabase],
        ),
        "assert_objects_created",
        &[],
    );
    case::set_up();
    test.prepared();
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
