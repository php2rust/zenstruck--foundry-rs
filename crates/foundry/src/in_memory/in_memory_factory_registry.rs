//! Port of `InMemoryFactoryRegistry`: decorates the factory registry.
//! While "in memory" is enabled, an object factory persists nothing and
//! saves its objects in the repository of their class.
//!
//! Upstream: zenstruck/foundry src/InMemory/InMemoryFactoryRegistry.php

#![expect(
    clippy::disallowed_types,
    reason = "a repository is shared by the container and the registry (Arc), as PHP shares objects"
)]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::configuration::Configuration;
use crate::factory::{Factory, FactoryDefinition, FactoryKind};
use crate::factory_registry::FactoryRegistryInterface;

/// `Zenstruck\Foundry\InMemory\InMemoryFactoryRegistry`.
pub struct InMemoryFactoryRegistry {
    decorated: Arc<dyn FactoryRegistryInterface>,
}

impl fmt::Debug for InMemoryFactoryRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("InMemoryFactoryRegistry")
            .finish_non_exhaustive()
    }
}

impl InMemoryFactoryRegistry {
    /// `InMemoryFactoryRegistry::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\InMemory\\InMemoryFactoryRegistry";

    /// `new InMemoryFactoryRegistry($decorated)`.
    #[must_use]
    pub fn new(decorated: Arc<dyn FactoryRegistryInterface>) -> Self {
        Self { decorated }
    }
}

impl FactoryRegistryInterface for InMemoryFactoryRegistry {
    fn get(&self, class: &str) -> Result<Option<Arc<dyn FactoryDefinition>>, Thrown> {
        self.decorated.get(class)
    }

    fn prepare(&self, factory: Factory) -> Result<Factory, Thrown> {
        let factory = self.decorated.prepare(factory)?;

        if !factory.kind().is_object() || !Configuration::instance()?.is_in_memory_enabled() {
            return Ok(factory);
        }

        let factory = if factory.kind() == FactoryKind::PersistentObject {
            factory.without_persisting()
        } else {
            factory
        };

        let class = factory.class().to_owned();
        Ok(factory.after_instantiate(
            Arc::new(move |object, _parameters, _factory| {
                match Configuration::instance()?.in_memory_repository_registry() {
                    Some(registry) => registry.get(&class)?.save(object),
                    None => Ok(()),
                }
            }),
            0,
        ))
    }
}
