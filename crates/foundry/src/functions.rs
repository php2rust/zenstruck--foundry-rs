//! Port of the functions of the `Zenstruck\Foundry` namespace: `faker()`,
//! `factory()`, `object()`, `set()` and `get()` (`lazy()`, `memoize()`
//! and `force()` are in [`crate::lazy_value`]).
//!
//! Upstream: zenstruck/foundry src/functions.php

#![expect(
    clippy::disallowed_types,
    reason = "a factory definition is shared by the factory's clones (Arc)"
)]

use std::sync::Arc;

use php2rs_compatibility_tools::value::{Object, Thrown, Value};
use php2rs_fakerphp_faker::Generator;

use crate::anonymous_factory_generator::AnonymousFactory;
use crate::configuration::Configuration;
use crate::factory::{Attributes, Factory, FactoryKind};
use crate::object::hydrator;

/// `faker()`.
///
/// # Errors
///
/// `FoundryNotBooted`.
pub fn faker() -> Result<Arc<Generator>, Thrown> {
    Ok(Configuration::instance()?.faker())
}

/// `factory($class, $attributes)`: an anonymous `ObjectFactory`.
///
/// # Errors
///
/// What the factory's initialization throws.
pub fn factory(class: &str, attributes: Attributes) -> Result<Factory, Thrown> {
    Factory::new(
        Arc::new(AnonymousFactory::new(class, FactoryKind::Object)),
        attributes,
    )
}

/// `object($class, $attributes)`.
///
/// # Errors
///
/// What the creation throws.
pub fn object(class: &str, attributes: Attributes) -> Result<Object, Thrown> {
    factory(class, attributes)?.create_object(Attributes::default())
}

/// `set($object, $property, $value)`.
///
/// # Errors
///
/// What `Hydrator::forceSet()` throws.
pub fn set(object: &Object, property: &str, value: &Value) -> Result<Object, Thrown> {
    hydrator::force_set(object, property, value)?;
    Ok(object.clone())
}

/// `get($object, $property)`.
///
/// # Errors
///
/// What `Hydrator::get()` throws.
pub fn get(object: &Object, property: &str) -> Result<Value, Thrown> {
    hydrator::get(object, property)
}
