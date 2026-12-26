//! `GenericFactoryUsingBeforeHooksAndResetDatabaseAttributeTest`: the same
//! tests with `#[ResetDatabase]` and Foundry's PHPUnit extension.
//!
//! Upstream: zenstruck/foundry tests/Integration/Persistence/GenericFactoryUsingBeforeHooksAndResetDatabaseAttributeTest.php

use super::generic_factory_using_before_hooks_and_reset_database_trait_test::assert_objects;
use crate::kernel::foundry_test::Traits;

/// `GenericFactoryUsingBeforeHooksAndResetDatabaseAttributeTest::class`.
const CLASS: &str = "Zenstruck\\Foundry\\Tests\\Integration\\Persistence\\GenericFactoryUsingBeforeHooksAndResetDatabaseAttributeTest";

#[test]
fn assert_objects_created() {
    assert_objects(CLASS, Traits::ExtensionAndResetDatabase);
}

#[test]
fn assert_objects_created_2() {
    assert_objects(CLASS, Traits::ExtensionAndResetDatabase);
}
