//! The `Zenstruck\Foundry\InMemory` namespace: the repositories that hold
//! the objects of a test marked `#[AsInMemoryTest]`, instead of a database.
//!
//! An application's own repository implements [`InMemoryRepository`] over
//! [`InMemoryItems`] (the `InMemoryRepositoryTrait`), and is a container
//! service: a [`ServiceObject`](crate::services::ServiceObject) of
//! `dyn InMemoryRepository`.
//!
//! Upstream: zenstruck/foundry src/InMemory/InMemoryRepository.php src/InMemory/InMemoryRepositoryTrait.php src/InMemory/CannotEnableInMemory.php

pub mod generic_in_memory_repository;
pub mod in_memory_doctrine_object_repository_adapter;
pub mod in_memory_factory_registry;
pub mod in_memory_repository_registry;

use std::sync::RwLock;

use php_value::{Object, Thrown, Value};

use crate::poison::ignore_poison;

/// `InMemoryRepository::class`.
pub const IN_MEMORY_REPOSITORY: &str = "Zenstruck\\Foundry\\InMemory\\InMemoryRepository";

/// `CannotEnableInMemory::class`.
const CANNOT_ENABLE_IN_MEMORY: &str = "Zenstruck\\Foundry\\InMemory\\CannotEnableInMemory";

/// `Zenstruck\Foundry\InMemory\InMemoryRepository`.
pub trait InMemoryRepository: Send + Sync {
    /// `_class()`: the class of the repository's objects.
    ///
    /// # Errors
    ///
    /// A `BadMethodCallException` for the generic repository.
    fn class(&self) -> Result<String, Thrown>;

    /// `_save($item)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for an object of another class.
    fn save(&self, item: &Object) -> Result<(), Thrown>;

    /// `_all()`.
    fn all(&self) -> Vec<Object>;
}

/// `InMemoryRepositoryTrait`: the objects of a repository, each once.
#[derive(Debug, Default)]
pub struct InMemoryItems {
    items: RwLock<Vec<Object>>,
}

impl InMemoryItems {
    /// `_save($item)` of a repository of `class`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for an object of another class.
    pub fn save(&self, class: &str, item: &Object) -> Result<(), Thrown> {
        if !item.class().eq_ignore_ascii_case(class) && !item.instance_of(class) {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!(
                    "Given object of class \"{}\" is not an instance of expected \"{class}\"",
                    item.class()
                ),
                0,
            ));
        }

        let value = Value::Object(item.clone());
        let mut items = self.items.write().unwrap_or_else(ignore_poison);
        if !items
            .iter()
            .any(|known| Value::Object(known.clone()).identical(&value))
        {
            items.push(item.clone());
        }
        drop(items);
        Ok(())
    }

    /// `_all()`.
    #[must_use]
    pub fn all(&self) -> Vec<Object> {
        self.items.read().unwrap_or_else(ignore_poison).clone()
    }
}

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
