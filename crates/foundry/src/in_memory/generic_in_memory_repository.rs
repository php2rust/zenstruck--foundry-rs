//! Port of `GenericInMemoryRepository`: the repository of a class that has
//! no "in memory" repository of its own.
//!
//! PHP's static `_class()` throws a `BadMethodCallException`, because the
//! class is a property of the object. Here `class()` is a method of the
//! object and returns it.
//!
//! Upstream: zenstruck/foundry src/InMemory/GenericInMemoryRepository.php

use php2rs_compatibility_tools::value::{Object, Thrown};

use super::in_memory_repository::{InMemoryItems, InMemoryRepository};

/// `Zenstruck\Foundry\InMemory\GenericInMemoryRepository`.
#[derive(Debug)]
pub struct GenericInMemoryRepository(InMemoryItems);

impl GenericInMemoryRepository {
    /// `new GenericInMemoryRepository($class)`.
    #[must_use]
    pub fn new(class: impl Into<String>) -> Self {
        Self(InMemoryItems::new(class))
    }
}

impl InMemoryRepository for GenericInMemoryRepository {
    fn class(&self) -> &str {
        self.0.class()
    }

    fn save(&self, item: &Object) -> Result<(), Thrown> {
        self.0.save(item)
    }

    fn all(&self) -> Vec<Object> {
        self.0.all()
    }
}
