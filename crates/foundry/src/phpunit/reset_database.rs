//! Port of the subscribers of the `ResetDatabase` namespace.
//!
//! The database is reset before the first test of the process and before each test of
//! a class with the attribute `#[ResetDatabase]` (of each kernel test
//! case with `enabled-auto-reset`).
//!
//! Upstream: zenstruck/foundry src/PHPUnit/ResetDatabase/ResetDatabaseOnTestSuiteStarted.php src/PHPUnit/ResetDatabase/ResetDatabaseOnPreparationStarted.php

use php_value::Thrown;

use super::TestMethod;
use crate::exception::logic;
use crate::persistence::reset_database::reset_database_manager::ResetDatabaseManager;

/// `ResetDatabaseOnTestSuiteStarted`.
pub(super) fn reset_database_on_test_suite_started(
    test: &TestMethod,
    auto_reset_enabled: bool,
) -> Result<(), Thrown> {
    if ResetDatabaseManager::database_has_been_reset_before_first_test() {
        return Ok(());
    }

    let Some(kernel_test_case) = test
        .kernel_test_case
        .as_ref()
        .filter(|_| auto_reset_enabled || test.has_reset_database_attribute())
    else {
        return Ok(());
    };

    // booting the bundle boots Foundry
    let kernel = kernel_test_case.boot_kernel()?;
    ResetDatabaseManager::reset_before_first_test(&kernel)?;
    drop(kernel);

    kernel_test_case.ensure_kernel_shutdown()
}

/// `ResetDatabaseOnPreparationStarted`.
pub(super) fn reset_database_on_preparation_started(
    test: &TestMethod,
    auto_reset_enabled: bool,
) -> Result<(), Thrown> {
    let Some(kernel_test_case) = &test.kernel_test_case else {
        if test.has_reset_database_attribute() {
            return Err(logic(format!(
                "Class \"{}\" cannot use attribute #[ResetDatabase] if it does not extend \"Symfony\\Bundle\\FrameworkBundle\\Test\\KernelTestCase\".",
                test.class_name
            )));
        }
        return Ok(());
    };

    let should_reset = !test.should_enable_in_memory()
        && !ResetDatabaseManager::can_skip_schema_reset()
        && (auto_reset_enabled || test.has_reset_database_attribute());
    let result = if should_reset {
        kernel_test_case
            .boot_kernel()
            .and_then(|kernel| ResetDatabaseManager::reset_before_each_test(&kernel))
    } else {
        Ok(())
    };

    let shutdown = kernel_test_case.ensure_kernel_shutdown();
    result.and(shutdown)
}
