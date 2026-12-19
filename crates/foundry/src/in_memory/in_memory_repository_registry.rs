//! Port of `InMemoryRepositoryRegistry`: the in-memory repository of each
//! class, the application's service or a generic one.
//!
//! Upstream: zenstruck/foundry src/InMemory/InMemoryRepositoryRegistry.php

#![expect(
    clippy::disallowed_types,
    reason = "a repository is shared by the registry and its users (Arc), as PHP shares objects"
)]

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use php_value::{Thrown, Value};
use symfony_dependency_injection::service_locator::ServiceLocator;

use super::InMemoryRepository;
use super::generic_in_memory_repository::GenericInMemoryRepository;
use crate::poison::ignore_poison;
use crate::services::{ServiceObject, thrown};

/// `Zenstruck\Foundry\InMemory\InMemoryRepositoryRegistry`.
pub struct InMemoryRepositoryRegistry {
    /// `ServiceLocator $inMemoryRepositories`, by target class.
    in_memory_repositories: Value,
    generic_in_memory_repositories: Mutex<HashMap<String, Arc<GenericInMemoryRepository>>>,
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
    pub fn new(in_memory_repositories: Value) -> Self {
        Self {
            in_memory_repositories,
            generic_in_memory_repositories: Mutex::default(),
        }
    }

    /// `get($class)`.
    ///
    /// # Errors
    ///
    /// What making the repository's service throws, or a `TypeError` for
    /// a service that is not an in-memory repository.
    pub fn get(&self, class: &str) -> Result<Arc<dyn InMemoryRepository>, Thrown> {
        let locator = self
            .in_memory_repositories
            .as_object()
            .and_then(|object| object.downcast_ref::<ServiceLocator>())
            .filter(|locator| locator.has(class));

        let Some(locator) = locator else {
            let mut repositories = self
                .generic_in_memory_repositories
                .lock()
                .unwrap_or_else(ignore_poison);
            let repository = repositories
                .entry(class.to_owned())
                .or_insert_with(|| Arc::new(GenericInMemoryRepository::new(class)));
            return Ok(Arc::clone(repository) as Arc<dyn InMemoryRepository>);
        };

        let repository = locator.get(class).map_err(|e| thrown(&e))?;
        ServiceObject::<dyn InMemoryRepository>::of(&repository).ok_or_else(|| {
            Thrown::new(
                "TypeError",
                format!(
                    "{}::get(): Return value must be of type {}, {} returned",
                    Self::CLASS,
                    super::IN_MEMORY_REPOSITORY,
                    repository.debug_type()
                ),
                0,
            )
        })
    }
}
