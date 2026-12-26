//! Port of `InMemoryRepository` and of `InMemoryRepositoryTrait`
//! ([`InMemoryItems`]).
//!
//! Upstream: zenstruck/foundry src/InMemory/InMemoryRepository.php src/InMemory/InMemoryRepositoryTrait.php

use std::sync::Mutex;

use php2rs_compatibility_tools::value::value::same_object;
use php2rs_compatibility_tools::value::{Object, Thrown};

use crate::poison::ignore_poison;

/// `Zenstruck\Foundry\InMemory\InMemoryRepository`.
pub trait InMemoryRepository: Send + Sync {
    /// `_class()`: the class of the objects.
    fn class(&self) -> &str;

    /// `_save($item)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for an object of another class.
    fn save(&self, item: &Object) -> Result<(), Thrown>;

    /// `_all()`.
    fn all(&self) -> Vec<Object>;
}

/// `InMemoryRepositoryTrait`: the objects of `class`, each one once.
#[derive(Debug)]
pub struct InMemoryItems {
    class: String,
    items: Mutex<Vec<Object>>,
}

impl InMemoryItems {
    /// `InMemoryRepository::class`.
    pub const INTERFACE: &'static str = "Zenstruck\\Foundry\\InMemory\\InMemoryRepository";

    /// No objects of `class` yet.
    #[must_use]
    pub fn new(class: impl Into<String>) -> Self {
        Self {
            class: class.into(),
            items: Mutex::default(),
        }
    }
}

impl InMemoryRepository for InMemoryItems {
    fn class(&self) -> &str {
        &self.class
    }

    fn save(&self, item: &Object) -> Result<(), Thrown> {
        if !item.instance_of(&self.class) {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!(
                    "Given object of class \"{}\" is not an instance of expected \"{}\"",
                    item.class(),
                    self.class
                ),
                0,
            ));
        }

        let mut items = self.items.lock().unwrap_or_else(ignore_poison);
        if !items.iter().any(|known| same_object(known, item)) {
            items.push(item.clone());
        }
        drop(items);
        Ok(())
    }

    fn all(&self) -> Vec<Object> {
        self.items.lock().unwrap_or_else(ignore_poison).clone()
    }
}
