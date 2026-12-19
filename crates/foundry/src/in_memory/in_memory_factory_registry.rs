//! Port of `InMemoryFactoryRegistry`: decorates the factory registry, so
//! that in an in-memory test a factory saves its objects to the in-memory
//! repository of their class and does not persist them.
//!
//! Upstream: zenstruck/foundry src/InMemory/InMemoryFactoryRegistry.php

#![expect(
    clippy::disallowed_types,
    reason = "the decorated registry and the hooks are shared (Arc), as PHP shares objects"
)]

use std::fmt;
use std::sync::Arc;

use php_value::Thrown;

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
    pub const fn new(decorated: Arc<dyn FactoryRegistryInterface>) -> Self {
        Self { decorated }
    }
}

impl FactoryRegistryInterface for InMemoryFactoryRegistry {
    fn get(&self, class: &str) -> Result<Option<Arc<dyn FactoryDefinition>>, Thrown> {
        self.decorated.get(class)
    }

    fn prepare(&self, factory: Factory) -> Result<Factory, Thrown> {
        let mut factory = self.decorated.prepare(factory)?;

        if !factory.kind().is_object() || !Configuration::instance()?.is_in_memory_enabled() {
            return Ok(factory);
        }

        if factory.kind() == FactoryKind::PersistentObject {
            factory = factory.without_persisting();
        }

        let class = factory.class().to_owned();
        Ok(factory.after_instantiate(
            Arc::new(move |object, _parameters, _factory| {
                if let Some(registry) = Configuration::instance()?.in_memory_repository_registry() {
                    registry.get(&class)?.save(object)?;
                }
                Ok(())
            }),
            0,
        ))
    }
}
