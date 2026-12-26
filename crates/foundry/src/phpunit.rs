//! Port of the event subscribers of Foundry's PHPUnit extension
//! (`FoundryExtension`) that have work of their own.
//!
//! PHPUnit calls the subscribers, and PHP reads the attributes of a test
//! class at run time. A Rust test does each step itself, in this order:
//!
//! 1. before the first test of a class with `#[ResetDatabase]`:
//!    [`reset_database_before_first_test()`];
//! 2. before `setUp()`: [`boot_foundry()`] (or
//!    [`boot_foundry_for_unit_test()`]), then
//!    [`reset_database_before_each_test()`] (not for a test with
//!    `#[AsInMemoryTest]`), then [`enable_in_memory()`] for a test with
//!    `#[AsInMemoryTest]`;
//! 3. after `setUp()`: [`build_stories()`] for the attributes
//!    `#[WithStory]`, then [`trigger_data_provider_persistence()`] for a
//!    test with a data provider;
//! 4. after the test: [`shutdown_foundry()`].
//!
//! PHPUnit runs the data providers before the first test. A test runs its
//! data provider itself with [`data_provider()`], before step 2.
//!
//! PHP boots Foundry before the reset of step 2. The reset here boots and
//! shuts down a configuration of its own, so it runs first.
//!
//! [`boot_foundry()`]: crate::test::factories::boot_foundry
//! [`boot_foundry_for_unit_test()`]: crate::test::factories::boot_foundry_for_unit_test
//! [`shutdown_foundry()`]: crate::test::factories::shutdown_foundry
//! [`reset_database_before_first_test()`]: crate::test::reset_database::reset_database_before_first_test
//! [`reset_database_before_each_test()`]: crate::test::reset_database::reset_database_before_each_test
//! [`enable_in_memory()`]: crate::in_memory::enable_in_memory
//!
//! Upstream: zenstruck/foundry src/Attribute/ResetDatabase.php src/Attribute/WithStory.php src/PHPUnit/FoundryExtension.php src/PHPUnit/BuildStoryOnTestPrepared.php src/PHPUnit/BootFoundryOnPreparationStarted.php src/PHPUnit/ShutdownFoundryOnTestFinished.php src/PHPUnit/ResetDatabase/ResetDatabaseOnPreparationStarted.php src/PHPUnit/ResetDatabase/ResetDatabaseOnTestSuiteStarted.php src/PHPUnit/DataProvider/BootFoundryOnDataProviderMethodCalled.php src/PHPUnit/DataProvider/DataProviderSubscriberInterface.php src/PHPUnit/DataProvider/ShutdownFoundryOnDataProviderMethodFinished.php src/PHPUnit/DataProvider/TriggerDataProviderPersistenceOnTestPrepared.php

#![expect(
    clippy::disallowed_types,
    reason = "the configuration is shared by its users (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Thrown, Value};

use crate::configuration::{Configuration, Instance};
use crate::faker_adapter::FakerAdapter;
use crate::persistence::proxy_generator;
use crate::story::StoryClass;
use crate::test::factories::kernel_configuration;
use crate::test::unit_test_config::UnitTestConfig;

/// The class of a test with a data provider.
pub enum DataProviderTestCase<'a> {
    /// A class that extends `KernelTestCase`.
    Kernel {
        /// The `.zenstruck_foundry.configuration` service of the test's
        /// container, or `None` when the container has no such service.
        configuration_service: &'a dyn Fn() -> Result<Option<Value>, Thrown>,
        /// `KernelTestCase::ensureKernelShutdown()`.
        ensure_kernel_shutdown: &'a dyn Fn(),
    },
    /// Another test case.
    Unit,
}

impl DataProviderTestCase<'_> {
    /// `BootFoundryOnDataProviderMethodCalled::notify()`.
    fn boot(&self, test_method: &str, in_memory: bool) -> Result<(), Thrown> {
        FakerAdapter::set_current_test_id(Some(format!("{test_method}::dataProvider")));

        let configuration = match self {
            // integration test
            Self::Kernel {
                configuration_service,
                ..
            } => kernel_configuration(configuration_service)?,
            // unit test
            Self::Unit => Arc::new(UnitTestConfig::build()),
        };
        Configuration::boot_for_data_provider(Instance::Configuration(configuration))?;

        if in_memory {
            Configuration::instance()?.enable_in_memory()?;
        }
        Ok(())
    }

    /// `ShutdownFoundryOnDataProviderMethodFinished::notify()`.
    fn shutdown(&self) {
        if let Self::Kernel {
            ensure_kernel_shutdown,
            ..
        } = self
        {
            ensure_kernel_shutdown();
        }

        Configuration::shutdown();
    }
}

/// Runs `provider`, the data provider of the test `test_method`
/// (`Class::method`), with Foundry booted for a data provider.
///
/// A persistent factory gives uninitialized lazy ghosts there: the test
/// creates and persists them with [`trigger_data_provider_persistence()`],
/// or at their first use. `in_memory` says whether the test has the
/// attribute `#[AsInMemoryTest]`.
///
/// # Errors
///
/// `CannotEnableInMemory`, or what booting Foundry or the provider throws.
pub fn data_provider<T>(
    test_method: &str,
    test_case: &DataProviderTestCase<'_>,
    in_memory: bool,
    provider: impl FnOnce() -> Result<T, Thrown>,
) -> Result<T, Thrown> {
    let result = test_case
        .boot(test_method, in_memory)
        .and_then(|()| provider());
    test_case.shutdown();
    result
}

/// `TriggerDataProviderPersistenceOnTestPrepared::notify()`: creates and
/// persists the objects of `provided_data`, the arguments that the data
/// provider gives to the test.
///
/// # Errors
///
/// What the creation throws.
pub fn trigger_data_provider_persistence(provided_data: &Value) -> Result<(), Thrown> {
    proxy_generator::unwrap(provided_data)
}

/// `BuildStoryOnTestPrepared::notify()`: loads the stories of the
/// `#[WithStory]` attributes.
///
/// They are those of the test class, then of its parents, then of the test
/// method. `is_kernel_test_case` says whether the class
/// extends `KernelTestCase`.
///
/// # Errors
///
/// An `InvalidArgumentException` for a class that does not extend
/// `KernelTestCase`, or what a story throws.
pub fn build_stories(
    test_class: &str,
    is_kernel_test_case: bool,
    stories: &[StoryClass],
) -> Result<(), Thrown> {
    if stories.is_empty() {
        return Ok(());
    }

    if !is_kernel_test_case {
        return Err(Thrown::new(
            "InvalidArgumentException",
            format!(
                "The test class \"{test_class}\" must extend \"Symfony\\Bundle\\FrameworkBundle\\Test\\KernelTestCase\" to use the \"Zenstruck\\Foundry\\Attribute\\WithStory\" attribute."
            ),
            0,
        ));
    }

    for story in stories {
        story.load()?;
    }
    Ok(())
}
