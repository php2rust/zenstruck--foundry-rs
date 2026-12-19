//! Port of the `ResetDatabase` trait: resets the database before the
//! first test of the process and before each test.
//!
//! A Rust test calls [`reset_database_before_first_test`] and then
//! [`reset_database_before_each_test`] where PHPUnit runs the
//! `#[BeforeClass]` and `#[Before]` hooks. Each gets the test's way to
//! boot the kernel (it gives the kernel and the
//! `.zenstruck_foundry.configuration` service, `None` when there is none)
//! and to shut it down.
//!
//! The database and the trait's statics are one for the process: tests
//! that reset the database must not run at the same time.
//!
//! Upstream: zenstruck/foundry src/Test/ResetDatabase.php

#![expect(
    clippy::disallowed_types,
    reason = "the kernel is a shared object (Arc), as PHP shares objects"
)]

use std::sync::Arc;

use php_value::{Thrown, Value};
use symfony_http_kernel::kernel::KernelInterface;

use crate::configuration::{Configuration, Instance};
use crate::exception::logic;
use crate::persistence::reset_database::reset_database_manager::ResetDatabaseManager;
use crate::services::configuration_of;

/// A booted kernel and its `.zenstruck_foundry.configuration` service,
/// `None` when its container has none.
pub type BootedKernel = (Arc<dyn KernelInterface>, Option<Value>);

/// `_boot()`: boots the kernel and Foundry.
fn boot(
    boot_kernel: impl FnOnce() -> Result<BootedKernel, Thrown>,
) -> Result<Arc<dyn KernelInterface>, Thrown> {
    let (kernel, Some(service)) = boot_kernel()? else {
        return Err(logic(
            "ZenstruckFoundryBundle is not enabled. Ensure it is added to your config/bundles.php.",
        ));
    };
    Configuration::boot(Instance::Configuration(configuration_of(&service)?));
    Ok(kernel)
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
    boot_kernel: impl FnOnce() -> Result<BootedKernel, Thrown>,
    shutdown_kernel: impl FnOnce(),
) -> Result<(), Thrown> {
    let kernel = boot(boot_kernel)?;

    let result = ResetDatabaseManager::reset_before_first_test(&kernel);

    drop(kernel);
    shutdown(shutdown_kernel);
    result
}

/// `_resetDatabaseBeforeEachTest()`.
///
/// # Errors
///
/// What booting or the reset throws.
pub fn reset_database_before_each_test(
    boot_kernel: impl FnOnce() -> Result<BootedKernel, Thrown>,
    shutdown_kernel: impl FnOnce(),
) -> Result<(), Thrown> {
    if ResetDatabaseManager::can_skip_schema_reset() {
        // can fully skip booting the kernel
        return Ok(());
    }

    let kernel = boot(boot_kernel)?;

    let result = ResetDatabaseManager::reset_before_each_test(&kernel);

    drop(kernel);
    shutdown(shutdown_kernel);
    result
}
