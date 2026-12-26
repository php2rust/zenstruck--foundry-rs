//! "In memory" repositories: a test that enables them
//! ([`Configuration::enable_in_memory()`]) keeps the objects its factories
//! create in repositories of its own and persists nothing.
//!
//! PHP enables them for a test with the attribute `#[AsInMemoryTest]` and
//! Foundry's PHPUnit extension. Rust has no attributes to read at run
//! time: a test calls [`enable_in_memory()`] after it booted Foundry.
//!
//! [`Configuration::enable_in_memory()`]: crate::configuration::Configuration::enable_in_memory
//!
//! Upstream: zenstruck/foundry src/InMemory/AsInMemoryTest.php src/InMemory/CannotEnableInMemory.php src/PHPUnit/EnableInMemoryOnPreparationStarted.php

pub mod generic_in_memory_repository;
pub mod in_memory_doctrine_object_repository_adapter;
pub mod in_memory_factory_registry;
pub mod in_memory_repository;
pub mod in_memory_repository_registry;

use php2rs_compatibility_tools::value::Thrown;

pub use self::generic_in_memory_repository::GenericInMemoryRepository;
pub use self::in_memory_doctrine_object_repository_adapter::InMemoryDoctrineObjectRepositoryAdapter;
pub use self::in_memory_factory_registry::InMemoryFactoryRegistry;
pub use self::in_memory_repository::{InMemoryItems, InMemoryRepository};
pub use self::in_memory_repository_registry::InMemoryRepositoryRegistry;
use crate::configuration::Configuration;

/// `CannotEnableInMemory::class`.
pub const CANNOT_ENABLE_IN_MEMORY: &str = "Zenstruck\\Foundry\\InMemory\\CannotEnableInMemory";

/// `CannotEnableInMemory::testIsNotAKernelTestCase($testName)`.
#[must_use]
pub fn test_is_not_a_kernel_test_case(test_name: &str) -> Thrown {
    Thrown::new(
        CANNOT_ENABLE_IN_MEMORY,
        format!(
            "{test_name}: Cannot use the #[AsInMemoryTest] attribute without extending KernelTestCase."
        ),
        0,
    )
}

/// `CannotEnableInMemory::noInMemoryRepositoryRegistry()`.
#[must_use]
pub fn no_in_memory_repository_registry() -> Thrown {
    Thrown::new(
        CANNOT_ENABLE_IN_MEMORY,
        "Cannot enable \"in memory\": maybe not in a KernelTestCase?",
        0,
    )
}

/// `EnableInMemoryOnPreparationStarted::notify()` for a test with the
/// attribute `#[AsInMemoryTest]`: `test_name` is `Class::method`, and
/// `is_kernel_test_case` says whether the class extends `KernelTestCase`.
///
/// # Errors
///
/// `CannotEnableInMemory`, or what booting Foundry throws.
pub fn enable_in_memory(test_name: &str, is_kernel_test_case: bool) -> Result<(), Thrown> {
    if !is_kernel_test_case {
        return Err(test_is_not_a_kernel_test_case(test_name));
    }

    Configuration::instance()?.enable_in_memory()
}
