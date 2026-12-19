//! Port of the functions of `Zenstruck\Foundry\Persistence`:
//! `persistent_factory()`, `persist()`, `refresh()`, `delete()`, `save()`,
//! `refresh_all()`, `flush_after()`, `repository()`,
//! `disable_persisting()`, `enable_persisting()`, `assert_persisted()` and
//! `assert_not_persisted()`.
//!
//! Upstream: zenstruck/foundry src/Persistence/functions.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by the factory's clones (Arc)"
)]

use std::sync::Arc;

use php_value::{Object, Thrown};

use super::persisted_objects_tracker::PersistedObjectsTracker;
use super::repository_assertions::ASSERTION_FAILED;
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
///
/// Where PHP throws `FoundryNotBooted` here, the first use of the
/// repository does.
#[must_use]
pub fn repository(class: &str) -> RepositoryDecorator {
    let in_memory = Configuration::instance()
        .is_ok_and(|configuration| configuration.is_in_memory_enabled());
    RepositoryDecorator::new(class).with_in_memory(in_memory)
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

/// `assert_persisted($object, $message)`: `message` defaults to
/// `{entity} is not persisted.`.
///
/// # Errors
///
/// `AssertionFailed`, `PersistenceDisabled`, or what Doctrine throws.
#[expect(
    clippy::literal_string_with_formatting_args,
    reason = "zenstruck/assert's placeholder, not a format argument"
)]
pub fn assert_persisted(object: &Object, message: Option<&str>) -> Result<Object, Thrown> {
    assert_is_persisted(object, true, message.unwrap_or("{entity} is not persisted."))
}

/// `assert_not_persisted($object, $message)`: `message` defaults to
/// `{entity} is persisted.`.
///
/// # Errors
///
/// `AssertionFailed`, `PersistenceDisabled`, or what Doctrine throws.
#[expect(
    clippy::literal_string_with_formatting_args,
    reason = "zenstruck/assert's placeholder, not a format argument"
)]
pub fn assert_not_persisted(object: &Object, message: Option<&str>) -> Result<Object, Thrown> {
    assert_is_persisted(object, false, message.unwrap_or("{entity} is persisted."))
}

/// `Assert::that($persistence->isPersisted($object))`, true or false as
/// `expected`.
#[expect(
    clippy::literal_string_with_formatting_args,
    reason = "zenstruck/assert's placeholder, not a format argument"
)]
fn assert_is_persisted(object: &Object, expected: bool, message: &str) -> Result<Object, Thrown> {
    let configuration = Configuration::instance()?;
    configuration.assert_persistence_enabled()?;

    if configuration.persistence()?.is_persisted(object)? != expected {
        return Err(Thrown::new(
            ASSERTION_FAILED,
            message.replace("{entity}", object.class()),
            0,
        ));
    }
    Ok(object.clone())
}
