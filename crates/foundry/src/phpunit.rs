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
//!    `#[WithStory]`;
//! 4. after the test: [`shutdown_foundry()`].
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
//! Upstream: zenstruck/foundry src/PHPUnit/BuildStoryOnTestPrepared.php src/PHPUnit/BootFoundryOnPreparationStarted.php src/PHPUnit/ShutdownFoundryOnTestFinished.php src/PHPUnit/ResetDatabase/ResetDatabaseOnPreparationStarted.php src/PHPUnit/ResetDatabase/ResetDatabaseOnTestSuiteStarted.php

use php2rs_compatibility_tools::value::Thrown;

use crate::story::StoryClass;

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
