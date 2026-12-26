//! Port of the functions of `Zenstruck\Foundry\Persistence`:
//! `persistent_factory()`, `persist()`, `refresh()`, `delete()`, `save()`,
//! `flush_after()`, `repository()`, `disable_persisting()` and
//! `enable_persisting()`.
//!
//! Upstream: zenstruck/foundry src/Persistence/functions.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by the factory's clones (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, Thrown};

use super::repository_decorator::RepositoryDecorator;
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

/// `save($object)`.
///
/// # Errors
///
/// `NoPersistenceStrategy`, or what Doctrine throws.
pub fn save(object: &Object) -> Result<Object, Thrown> {
    Configuration::instance()?.persistence()?.save(object)?;
    Ok(object.clone())
}

/// `flush_after($callback)`.
///
/// # Errors
///
/// What the callback, the persistence manager or Doctrine throws.
pub fn flush_after<T>(callback: impl FnOnce() -> Result<T, Thrown>) -> Result<T, Thrown> {
    Configuration::instance()?
        .persistence()?
        .flush_after(callback)
}

/// `repository($class)`.
///
/// # Errors
///
/// `FoundryNotBooted`.
pub fn repository(class: &str) -> Result<RepositoryDecorator, Thrown> {
    Ok(RepositoryDecorator::new(
        class,
        Configuration::instance()?.is_in_memory_enabled(),
    ))
}

/// `refresh_all()`: refreshes the persistent objects that Foundry created
/// or found and that are in use.
///
/// # Errors
///
/// A `BadMethodCallException` when auto-refresh is not enabled, or
/// `FoundryNotBooted`.
pub fn refresh_all() -> Result<(), Thrown> {
    Configuration::instance()?
        .persisted_objects_tracker()
        .ok_or_else(|| {
            Thrown::new(
                "BadMethodCallException",
                "Cannot use refresh_all() if auto refresh with lazy objects is not enabled.",
                0,
            )
        })?
        .refresh()
}

/// `disable_persisting()`.
///
/// # Errors
///
/// `FoundryNotBooted` or `PersistenceNotAvailable`.
pub fn disable_persisting() -> Result<(), Thrown> {
    Configuration::instance()?
        .persistence()?
        .disable_persisting();
    Ok(())
}

/// `enable_persisting()`.
///
/// # Errors
///
/// `FoundryNotBooted` or `PersistenceNotAvailable`.
pub fn enable_persisting() -> Result<(), Thrown> {
    Configuration::instance()?
        .persistence()?
        .enable_persisting();
    Ok(())
}
