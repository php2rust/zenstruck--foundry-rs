//! Port of `FactoriesTraitNotUsed`: the deprecation for a `KernelTestCase`
//! that uses Foundry without the `Factories` trait (or Foundry's PHPUnit
//! extension).
//!
//! PHP finds the running test case in `debug_backtrace()`. Rust has no
//! such frames: the test's harness names the running test case
//! ([`set_running_kernel_test_case()`]), per thread.
//!
//! Upstream: zenstruck/foundry src/Exception/FactoriesTraitNotUsed.php

use std::cell::RefCell;

use symfony_deprecation_contracts::trigger_deprecation;

/// `Factories::class`.
const FACTORIES: &str = "Zenstruck\\Foundry\\Test\\Factories";

/// A `KernelTestCase` subclass whose test runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelTestCaseClass {
    /// The class.
    pub class: String,
    /// Whether it uses the `Factories` trait
    /// (`hasMethod('_beforeHook')`).
    pub has_factories_trait: bool,
}

thread_local! {
    static RUNNING: RefCell<Option<KernelTestCaseClass>> = const { RefCell::new(None) };
}

/// Names the kernel test case whose test starts on this thread, `None`
/// when it ended.
pub fn set_running_kernel_test_case(class: Option<KernelTestCaseClass>) {
    RUNNING.with_borrow_mut(|running| *running = class);
}

/// `throwIfComingFromKernelTestCaseWithoutFactoriesTrait()`.
pub(crate) fn throw_if_coming_from_kernel_test_case_without_factories_trait() {
    let class = RUNNING.with_borrow(|running| {
        running
            .as_ref()
            .filter(|running| !running.has_factories_trait)
            .map(|running| running.class.clone())
    });
    // no KernelTestCase found, so nothing to check
    if let Some(class) = class {
        trigger_deprecation(
            b"zenstruck/foundry",
            b"2.4",
            format!(
                "In order to use Foundry correctly, you must use the trait \"{FACTORIES}\" in your \"{class}\" tests. This will throw an exception in 3.0."
            )
            .as_bytes(),
        );
    }
}
