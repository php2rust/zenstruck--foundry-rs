//! Port of the `ResetDatabase` trait: resets the database before the
//! first test of the process and before each test.
//!
//! A Rust test calls [`reset_database_before_first_test`] and then
//! [`reset_database_before_each_test`] where PHPUnit runs the
//! `#[BeforeClass]` and `#[Before]` hooks. Each gets the test's way to
//! boot the kernel (it gives the `.zenstruck_foundry.configuration`
//! service, `None` when there is none) and to shut it down.
//!
//! The database and the trait's statics are one for the process: tests
//! that reset the database must not run at the same time.
//!
//! Upstream: zenstruck/foundry src/Test/ResetDatabase.php

use php2rs_compatibility_tools::value::{Thrown, Value};

use crate::configuration::{Configuration, Instance};
use crate::exception::logic;
use crate::persistence::reset_database::reset_database_manager::ResetDatabaseManager;
use crate::services::configuration_of;

/// `_boot()`: boots the kernel and Foundry.
fn boot(boot_kernel: impl FnOnce() -> Result<Option<Value>, Thrown>) -> Result<(), Thrown> {
    let Some(service) = boot_kernel()? else {
        return Err(logic(
            "ZenstruckFoundryBundle is not enabled. Ensure it is added to your config/bundles.php.",
        ));
    };
    Configuration::boot(Instance::Configuration(configuration_of(&service)?));
    Ok(())
}

/// `_shutdown()`.
fn shutdown(shutdown_kernel: impl FnOnce()) {
    Configuration::shutdown();
    shutdown_kernel();
}

/// `_resetDatabaseBeforeFirstTest()`.
///
/// # Errors
///
/// What booting or the reset throws.
pub fn reset_database_before_first_test(
    boot_kernel: impl FnOnce() -> Result<Option<Value>, Thrown>,
    shutdown_kernel: impl FnOnce(),
) -> Result<(), Thrown> {
    boot(boot_kernel)?;

    let result = ResetDatabaseManager::reset_before_first_test();

    shutdown(shutdown_kernel);
    result
}

/// `_resetDatabaseBeforeEachTest()`.
///
/// # Errors
///
/// What booting or the reset throws.
pub fn reset_database_before_each_test(
    boot_kernel: impl FnOnce() -> Result<Option<Value>, Thrown>,
    shutdown_kernel: impl FnOnce(),
) -> Result<(), Thrown> {
    if ResetDatabaseManager::can_skip_schema_reset() {
        // can fully skip booting the kernel
        return Ok(());
    }

    boot(boot_kernel)?;

    let result = ResetDatabaseManager::reset_before_each_test();

    shutdown(shutdown_kernel);
    result
}
