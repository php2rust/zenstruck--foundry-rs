//! Port of the functions of `Zenstruck\Foundry\Persistence` that make
//! objects: `persistent_factory()`, `persist()`, `refresh()` and
//! `delete()`, with the anonymous factory class that
//! `AnonymousFactoryGenerator` makes for them.
//!
//! Upstream: zenstruck/foundry src/Persistence/functions.php src/AnonymousFactoryGenerator.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by the factory's clones (Arc)"
)]

use std::sync::Arc;

use php_value::{Object, PhpArray, Thrown};

use super::persistent_object_factory::{Attributes, FactoryDefinition, PersistentObjectFactory};
use crate::configuration::Configuration;

/// The anonymous factory class that `AnonymousFactoryGenerator::create()`
/// makes: its `class()` is the given class and its `defaults()` are
/// empty.
#[derive(Debug)]
struct AnonymousFactory {
    factory_class: String,
    class: String,
}

impl AnonymousFactory {
    /// `AnonymousFactoryGenerator::create($class, PersistentObjectFactory::class)`.
    fn new(class: &str) -> Self {
        let name = format!(
            "FoundryAnonymousPersistentObjectFactory_{}",
            class.replace('\\', "")
        );
        // sanitize for anonymous classes
        let factory_class = name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        Self {
            factory_class,
            class: class.to_owned(),
        }
    }
}

impl FactoryDefinition for AnonymousFactory {
    fn factory_class(&self) -> &str {
        &self.factory_class
    }

    fn class(&self) -> &str {
        &self.class
    }

    fn defaults(&self) -> Result<Attributes, Thrown> {
        Ok(Attributes::Array(PhpArray::new()))
    }
}

/// `persistent_factory($class, $attributes)`.
///
/// # Errors
///
/// What the factory's initialization throws.
pub fn persistent_factory(
    class: &str,
    attributes: Attributes,
) -> Result<PersistentObjectFactory, Thrown> {
    PersistentObjectFactory::new(Arc::new(AnonymousFactory::new(class)), attributes)
}

/// `persist($class, $attributes)`.
///
/// # Errors
///
/// What the creation or Doctrine throws.
pub fn persist(class: &str, attributes: Attributes) -> Result<Object, Thrown> {
    persistent_factory(class, attributes)?
        .and_persist()
        .create(Attributes::default())
}

/// `refresh($object)`: the refreshed object (PHP assigns it to `$object`,
/// which is passed by reference).
///
/// # Errors
///
/// `RefreshObjectFailed`, or what Doctrine throws.
pub fn refresh(object: &Object) -> Result<Object, Thrown> {
    Configuration::instance()?
        .persistence()?
        .refresh(object, true)
}

/// `delete($object)`.
///
/// # Errors
///
/// `NoPersistenceStrategy`, or what Doctrine throws.
pub fn delete(object: &Object) -> Result<Object, Thrown> {
    Configuration::instance()?.persistence()?.delete(object)
}
