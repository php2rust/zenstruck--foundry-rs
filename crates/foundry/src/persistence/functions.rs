//! Port of the functions of `Zenstruck\Foundry\Persistence`:
//! `persistent_factory()`, `persist()`, `refresh()` and `delete()`.
//!
//! Upstream: zenstruck/foundry src/Persistence/functions.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by the factory's clones (Arc)"
)]

use std::sync::Arc;

use php_value::{Object, Thrown};

use crate::anonymous_factory_generator::AnonymousFactory;
use crate::configuration::Configuration;
use crate::factory::{Attributes, Factory, FactoryKind};

/// `persistent_factory($class, $attributes)`.
///
/// # Errors
///
/// What the factory's initialization throws.
pub fn persistent_factory(class: &str, attributes: Attributes) -> Result<Factory, Thrown> {
    Factory::new(
        Arc::new(AnonymousFactory::new(class, FactoryKind::PersistentObject)),
        attributes,
    )
}

/// `persist($class, $attributes)`.
///
/// # Errors
///
/// What the creation or Doctrine throws.
pub fn persist(class: &str, attributes: Attributes) -> Result<Object, Thrown> {
    persistent_factory(class, attributes)?
        .and_persist()
        .create_object(Attributes::default())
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
