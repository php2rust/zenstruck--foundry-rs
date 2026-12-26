//! Port of `InMemoryRepositoryRegistry`: the "in memory" repository of a
//! class.
//!
//! Upstream: zenstruck/foundry src/InMemory/InMemoryRepositoryRegistry.php

#![expect(
    clippy::disallowed_types,
    reason = "a repository is shared by the container and the registry (Arc), as PHP shares objects"
)]

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use php_value::Thrown;

use super::generic_in_memory_repository::GenericInMemoryRepository;
use super::in_memory_repository::InMemoryRepository;
use crate::poison::ignore_poison;

/// `$inMemoryRepositories`: the service locator of the application's
/// repositories, by class; `None` for a class it does not have.
pub type InMemoryRepositories =
    Box<dyn Fn(&str) -> Result<Option<Arc<dyn InMemoryRepository>>, Thrown> + Send + Sync>;

/// `Zenstruck\Foundry\InMemory\InMemoryRepositoryRegistry`.
pub struct InMemoryRepositoryRegistry {
    in_memory_repositories: InMemoryRepositories,
    generic_in_memory_repositories: Mutex<BTreeMap<String, Arc<dyn InMemoryRepository>>>,
}

impl fmt::Debug for InMemoryRepositoryRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InMemoryRepositoryRegistry")
            .finish_non_exhaustive()
    }
}

impl InMemoryRepositoryRegistry {
    /// `InMemoryRepositoryRegistry::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\InMemory\\InMemoryRepositoryRegistry";

    /// `new InMemoryRepositoryRegistry($inMemoryRepositories)`.
    #[must_use]
    pub fn new(in_memory_repositories: InMemoryRepositories) -> Self {
        Self {
            in_memory_repositories,
            generic_in_memory_repositories: Mutex::default(),
        }
    }

    /// `get($class)`.
    ///
    /// # Errors
    ///
    /// What making the repository service throws.
    pub fn get(&self, class: &str) -> Result<Arc<dyn InMemoryRepository>, Thrown> {
        if let Some(repository) = (self.in_memory_repositories)(class)? {
            return Ok(repository);
        }

        let mut generic = self
            .generic_in_memory_repositories
            .lock()
            .unwrap_or_else(ignore_poison);
        let repository = generic
            .entry(class.to_owned())
            .or_insert_with(|| Arc::new(GenericInMemoryRepository::new(class)));
        Ok(Arc::clone(repository))
    }
}
