//! The in-memory repositories of `tests/Fixture/InMemory/`.
//!
//! Upstream: zenstruck/foundry tests/Fixture/InMemory/InMemoryAddressRepository.php tests/Fixture/InMemory/InMemoryContactRepository.php

use foundry::in_memory::{InMemoryItems, InMemoryRepository};
use php_value::{Object, Thrown};

use super::classes::{ADDRESS, CONTACT};

/// `InMemoryAddressRepository::class`.
pub const IN_MEMORY_ADDRESS_REPOSITORY: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\InMemory\\InMemoryAddressRepository";

/// `InMemoryContactRepository::class`.
pub const IN_MEMORY_CONTACT_REPOSITORY: &str =
    "Zenstruck\\Foundry\\Tests\\Fixture\\InMemory\\InMemoryContactRepository";

/// The repositories, with what their `_class()` returns.
pub const IN_MEMORY_REPOSITORIES: [(&str, &str); 2] = [
    (IN_MEMORY_ADDRESS_REPOSITORY, ADDRESS),
    (IN_MEMORY_CONTACT_REPOSITORY, CONTACT),
];

/// A repository that `use InMemoryRepositoryTrait;`.
#[derive(Debug)]
pub struct InMemoryEntityRepository {
    class: &'static str,
    items: InMemoryItems,
}

impl InMemoryEntityRepository {
    /// The repository whose `_class()` returns `class`.
    pub fn new(class: &'static str) -> Self {
        Self {
            class,
            items: InMemoryItems::default(),
        }
    }
}

impl InMemoryRepository for InMemoryEntityRepository {
    fn class(&self) -> Result<String, Thrown> {
        Ok(self.class.to_owned())
    }

    fn save(&self, item: &Object) -> Result<(), Thrown> {
        self.items.save(self.class, item)
    }

    fn all(&self) -> Vec<Object> {
        self.items.all()
    }
}
