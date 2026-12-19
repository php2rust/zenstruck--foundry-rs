//! Port of the functions of `Zenstruck\Foundry\Persistence`:
//! `persistent_factory()`, `persist()`, `refresh()`, `delete()`, `save()`,
//! `refresh_all()`, `flush_after()`, `repository()`,
//! `disable_persisting()` and `enable_persisting()`.
//!
//! Upstream: zenstruck/foundry src/Persistence/functions.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by the factory's clones (Arc)"
)]

use std::sync::Arc;

use php_value::{Object, Thrown};

use super::persisted_objects_tracker::PersistedObjectsTracker;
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

/// `refresh_all()`: refreshes the objects Foundry persisted that are in
/// use.
///
/// # Errors
///
/// A `BadMethodCallException` when auto-refresh with lazy objects is not
/// enabled, or what resetting an object throws.
pub fn refresh_all() -> Result<(), Thrown> {
    if !Configuration::instance()?.has_persisted_objects_tracker() {
        return Err(Thrown::new(
            "BadMethodCallException",
            "Cannot use refresh_all() if auto refresh with lazy objects is not enabled.",
            0,
        ));
    }

    PersistedObjectsTracker::refresh()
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
#[must_use]
pub fn repository(class: &str) -> RepositoryDecorator {
    RepositoryDecorator::new(class)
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
