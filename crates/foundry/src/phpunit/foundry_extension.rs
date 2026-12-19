//! Port of `FoundryExtension` and its subscribers to the events of a test.
//!
//! Foundry is booted, the database reset, the in-memory repositories
//! enabled and the stories of `#[WithStory]` loaded before the test, and
//! Foundry is shut down after it.
//!
//! The harness calls, in this order: [`data_provider_method_called()`] and
//! [`data_provider_method_finished()`] around a data provider,
//! [`test_suite_started()`] before the first test of a class,
//! [`preparation_started()`] before `setUp()`, [`prepared()`] after it, and
//! [`finished()`].
//!
//! The statics of PHPUnit's process are per thread here: each Rust test
//! runs on its own thread. `DisplayFakerSeedOnApplicationFinished` is not
//! ported (it writes the seed on PHPUnit's output), nor
//! `exit-on-reset-database-failure`: a failed reset is returned to the
//! harness.
//!
//! [`test_suite_started()`]: FoundryExtension::test_suite_started
//! [`data_provider_method_called()`]: FoundryExtension::data_provider_method_called
//! [`data_provider_method_finished()`]: FoundryExtension::data_provider_method_finished
//! [`preparation_started()`]: FoundryExtension::preparation_started
//! [`prepared()`]: FoundryExtension::prepared
//! [`finished()`]: FoundryExtension::finished
//!
//! Upstream: zenstruck/foundry src/PHPUnit/FoundryExtension.php src/PHPUnit/BootFoundryOnPreparationStarted.php src/PHPUnit/BuildStoryOnTestPrepared.php src/PHPUnit/EnableInMemoryOnPreparationStarted.php src/PHPUnit/ShutdownFoundryOnTestFinished.php

#![expect(
    clippy::disallowed_types,
    reason = "Foundry's configuration and the test case are shared objects (Arc, Rc)"
)]

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;

use php_value::{Thrown, Value};

use super::data_provider::{
    boot_foundry_on_data_provider_method_called, shutdown_foundry_on_data_provider_method_finished,
    trigger_data_provider_persistence_on_test_prepared,
};
use super::reset_database::{
    reset_database_on_preparation_started, reset_database_on_test_suite_started,
};
use super::{TestMethod, container_configuration};
use crate::configuration::{Configuration, Instance};
use crate::faker_adapter::FakerAdapter;
use crate::in_memory::test_is_not_a_kernel_test_case;
use crate::test::unit_test_config::UnitTestConfig;

thread_local! {
    /// `FoundryExtension::$enabled`.
    static ENABLED: Cell<bool> = const { Cell::new(false) };
}

/// `Zenstruck\Foundry\PHPUnit\FoundryExtension`: enabled on this thread
/// until it is dropped, as PHPUnit's extensions are until the process
/// ends.
#[derive(Debug)]
pub struct FoundryExtension {
    /// The parameter `enabled-auto-reset`.
    auto_reset_enabled: bool,
}

#[expect(
    clippy::unused_self,
    reason = "the events go to an extension that is enabled"
)]
impl FoundryExtension {
    /// `bootstrap()`, with the parameter `enabled-auto-reset`.
    #[must_use = "dropping the extension disables it"]
    pub fn bootstrap(auto_reset_enabled: bool) -> Self {
        // shutdown Foundry if for some reason it has been booted before
        if Configuration::is_booted() {
            Configuration::shutdown();
        }

        ENABLED.set(true);

        Self { auto_reset_enabled }
    }

    /// `FoundryExtension::isEnabled()`.
    #[must_use]
    pub fn is_enabled() -> bool {
        ENABLED.get()
    }

    /// `TestSuite\Started` of the class of `test`.
    ///
    /// # Errors
    ///
    /// What booting the kernel or the database reset throws.
    pub fn test_suite_started(&self, test: &TestMethod) -> Result<(), Thrown> {
        reset_database_on_test_suite_started(test, self.auto_reset_enabled)
    }

    /// `Test\DataProviderMethodCalled`: the provider runs after it.
    ///
    /// # Errors
    ///
    /// What booting Foundry throws, or `CannotEnableInMemory`.
    pub fn data_provider_method_called(&self, test: &TestMethod) -> Result<(), Thrown> {
        boot_foundry_on_data_provider_method_called(test)
    }

    /// `Test\DataProviderMethodFinished`.
    ///
    /// # Errors
    ///
    /// What shutting the kernel down throws.
    pub fn data_provider_method_finished(&self, test: &TestMethod) -> Result<(), Thrown> {
        shutdown_foundry_on_data_provider_method_finished(test)
    }

    /// `Test\PreparationStarted`: `setUp()` runs after it.
    ///
    /// # Errors
    ///
    /// What booting the kernel or the database reset throws, or
    /// `CannotEnableInMemory`.
    pub fn preparation_started(&self, test: &TestMethod) -> Result<(), Thrown> {
        boot_foundry_on_preparation_started(test);
        reset_database_on_preparation_started(test, self.auto_reset_enabled)?;
        enable_in_memory_on_preparation_started(test)
    }

    /// `Test\Prepared`: the test runs after it, with the data
    /// `provided_data` of its data provider.
    ///
    /// # Errors
    ///
    /// What loading a story or creating an object of the data provider
    /// throws.
    pub fn prepared(&self, test: &TestMethod, provided_data: &[Value]) -> Result<(), Thrown> {
        build_story_on_test_prepared(test)?;
        trigger_data_provider_persistence_on_test_prepared(provided_data)
    }

    /// `Test\Finished`.
    pub fn finished(&self) {
        // ShutdownFoundryOnTestFinished
        Configuration::shutdown();
    }
}

impl Drop for FoundryExtension {
    fn drop(&mut self) {
        ENABLED.set(false);
    }
}

/// `BootFoundryOnPreparationStarted`.
fn boot_foundry_on_preparation_started(test: &TestMethod) {
    FakerAdapter::set_current_test_id(Some(test.id()));

    Configuration::boot(test.kernel_test_case.as_ref().map_or_else(
        // unit test
        || Instance::Configuration(Arc::new(UnitTestConfig::build())),
        // integration test
        |kernel_test_case| container_configuration(Rc::clone(kernel_test_case)),
    ));
}

/// `EnableInMemoryOnPreparationStarted`.
fn enable_in_memory_on_preparation_started(test: &TestMethod) -> Result<(), Thrown> {
    if !test.should_enable_in_memory() {
        return Ok(());
    }

    if test.kernel_test_case.is_none() {
        return Err(test_is_not_a_kernel_test_case(&test.name()));
    }

    Configuration::instance()?.enable_in_memory()
}

/// `BuildStoryOnTestPrepared`.
fn build_story_on_test_prepared(test: &TestMethod) -> Result<(), Thrown> {
    for story in test.stories() {
        if test.kernel_test_case.is_none() {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!(
                    "The test class \"{}\" must extend \"Symfony\\Bundle\\FrameworkBundle\\Test\\KernelTestCase\" to use the \"Zenstruck\\Foundry\\Attribute\\WithStory\" attribute.",
                    test.class_name
                ),
                0,
            ));
        }
        story.load()?;
    }
    Ok(())
}
