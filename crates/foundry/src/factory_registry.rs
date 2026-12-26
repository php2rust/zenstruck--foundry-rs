//! Port of `FactoryRegistry`: the factories that are container services
//! (tagged `foundry.factory`), which `Factory::new()` takes instead of
//! creating one.
//!
//! A factory service is the [`FactoryDefinition`] its constructor made
//! (with its dependencies). `get()` returns `None` where PHP runs
//! `new $class()`: the caller then uses the definition it has, which
//! is the factory class without dependencies.
//!
//! Upstream: zenstruck/foundry src/FactoryRegistry.php src/FactoryRegistryInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "factory services are shared by the container and the registry (Arc), as PHP shares objects"
)]

use std::fmt;
use std::sync::Arc;

use php2rs_compatibility_tools::value::Thrown;

use crate::factory::{Factory, FactoryDefinition};

/// The factory services, read when the registry is used (a tagged
/// iterator).
pub type FactoryServices =
    Box<dyn Fn() -> Result<Vec<Arc<dyn FactoryDefinition>>, Thrown> + Send + Sync>;

/// `Zenstruck\Foundry\FactoryRegistryInterface`.
pub trait FactoryRegistryInterface: Send + Sync {
    /// `get($class)`: the factory service of the class, `None` when the
    /// class is not a service (PHP: `new $class()`).
    ///
    /// # Errors
    ///
    /// What making the factory services throws.
    fn get(&self, class: &str) -> Result<Option<Arc<dyn FactoryDefinition>>, Thrown>;

    /// What `get($class)` does to the factory it returns, which here is
    /// made after `get()`.
    ///
    /// # Errors
    ///
    /// What booting Foundry throws.
    fn prepare(&self, factory: Factory) -> Result<Factory, Thrown> {
        Ok(factory)
    }
}

/// `Zenstruck\Foundry\FactoryRegistry`.
pub struct FactoryRegistry {
    factories: FactoryServices,
}

impl fmt::Debug for FactoryRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FactoryRegistry").finish_non_exhaustive()
    }
}

impl Default for FactoryRegistry {
    fn default() -> Self {
        Self::new(Box::new(|| Ok(Vec::new())))
    }
}

impl FactoryRegistry {
    /// `FactoryRegistry::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\FactoryRegistry";

    /// `FactoryRegistryInterface::class`.
    pub const INTERFACE: &'static str = "Zenstruck\\Foundry\\FactoryRegistryInterface";

    /// `new FactoryRegistry($factories)`.
    #[must_use]
    pub fn new(factories: FactoryServices) -> Self {
        Self { factories }
    }
}

impl FactoryRegistryInterface for FactoryRegistry {
    fn get(&self, class: &str) -> Result<Option<Arc<dyn FactoryDefinition>>, Thrown> {
        Ok((self.factories)()?
            .into_iter()
            .find(|factory| factory.factory_class() == class))
    }
}
