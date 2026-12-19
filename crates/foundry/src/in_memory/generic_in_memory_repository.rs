//! Port of `GenericInMemoryRepository`: the repository of a class that has
//! no in-memory repository of its own.
//!
//! Upstream: zenstruck/foundry src/InMemory/GenericInMemoryRepository.php

use php_value::{Object, Thrown};

use super::{InMemoryItems, InMemoryRepository};

/// `Zenstruck\Foundry\InMemory\GenericInMemoryRepository`.
#[derive(Debug)]
pub struct GenericInMemoryRepository {
    class: String,
    elements: InMemoryItems,
}

impl GenericInMemoryRepository {
    /// `new GenericInMemoryRepository($class)`.
    #[must_use]
    pub fn new(class: impl Into<String>) -> Self {
        Self {
            class: class.into(),
            elements: InMemoryItems::default(),
        }
    }
}

impl InMemoryRepository for GenericInMemoryRepository {
    fn class(&self) -> Result<String, Thrown> {
        Err(Thrown::new(
            "BadMethodCallException",
            "This method should not be called on a GenericInMemoryRepository.",
            0,
        ))
    }

    fn save(&self, item: &Object) -> Result<(), Thrown> {
        self.elements.save(&self.class, item)
    }

    fn all(&self) -> Vec<Object> {
        self.elements.all()
    }
}
