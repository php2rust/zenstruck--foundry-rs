//! The fixtures of the upstream unit tests: their classes, declared in
//! the class registries ([`classes`]), and their factories
//! ([`factories`]), with what PHP gives the tests for free (method calls,
//! property reads, the `Factories` trait's hooks).
//!
//! Upstream: none

pub mod app;
pub mod classes;
pub mod doctrine_events;
pub mod documents;
pub mod edge_cases;
pub mod events;
pub mod factories;
pub mod in_memory;
pub mod reset_database;
pub mod stories;

use std::fmt::Debug;
use std::sync::{Arc, Once};

use php2rs_compatibility_tools::value::{Object, PhpArray, Thrown, Value};
use php2rs_doctrine_mongodb_odm::object::{self as odm, DocumentObject};
use php2rs_doctrine_orm::object::{Call, EntityObject, invoke};
use php2rs_zenstruck_foundry::configuration::Configuration;
use php2rs_zenstruck_foundry::factory::{Attributes, Factory, FactoryDefinition};
use php2rs_zenstruck_foundry::test::factories::{boot_foundry_for_unit_test, shutdown_foundry};

/// Declares the fixture classes, once per process (PHP's autoloader).
pub fn register() {
    static ONCE: Once = Once::new();
    ONCE.call_once(classes::register);
}

/// A test that `use Factories`: Foundry booted for a unit test, and shut
/// down when the guard drops (`#[Before]` / `#[After]`).
#[must_use]
pub fn factories() -> Booted {
    register();
    boot_foundry_for_unit_test();
    Booted
}

/// Shuts Foundry down when dropped.
#[derive(Debug)]
pub struct Booted;

impl Drop for Booted {
    fn drop(&mut self) {
        if Configuration::is_booted() {
            shutdown_foundry();
        }
    }
}

/// `Factory::new()` of a factory class.
pub fn new<D: FactoryDefinition + Default>() -> Factory {
    new_with::<D>(Attributes::default())
}

/// `Factory::new($attributes)` of a factory class.
pub fn new_with<D: FactoryDefinition + Default>(attributes: impl Into<Attributes>) -> Factory {
    Factory::new(Arc::new(D::default()), attributes.into()).expect("new()")
}

/// `Factory::createOne($attributes)` of a factory class, as an object.
pub fn create_one<D: FactoryDefinition + Default>(attributes: impl Into<Attributes>) -> Object {
    object(&Factory::create_one(Arc::new(D::default()), attributes.into()).expect("createOne()"))
}

/// The object a value is.
pub fn object(value: &Value) -> Object {
    value.as_object().cloned().expect("an object")
}

/// `$object->$method(...$arguments)`.
pub fn call(object: &Object, method: &str, arguments: &[Value]) -> Value {
    try_call(object, method, arguments).expect(method)
}

/// `$object->$method(...$arguments)`, or what it throws.
pub fn try_call(object: &Object, method: &str, arguments: &[Value]) -> Result<Value, Thrown> {
    if DocumentObject::of(&**object).is_some() {
        return odm::invoke(object, method, odm::Call::with(arguments));
    }
    invoke(object, method, Call::with(arguments))
}

/// `$object->$property`, which loads a lazy object.
pub fn prop(object: &Object, property: &str) -> Value {
    try_prop(object, property)
        .unwrap_or_else(|e| panic!("{}: {}", e.class, e.message.to_string_lossy()))
        .unwrap_or_default()
}

/// `$object->$property`, or what loading the lazy object throws; `None`
/// when the object has no such property.
pub fn try_prop(object: &Object, property: &str) -> Result<Option<Value>, Thrown> {
    DocumentObject::of(&**object).map_or_else(
        || entity(object).read(property),
        |document| document.read(property),
    )
}

/// `$object->$property = $value`, whatever the property's visibility.
pub fn set_property(object: &Object, property: &str, value: Value) {
    match DocumentObject::of(&**object) {
        Some(document) => document.set(property, value),
        None => entity(object).set(property, value),
    };
}

/// The entity object of the class registry an object is.
pub fn entity(object: &Object) -> &EntityObject {
    object
        .downcast_ref::<EntityObject>()
        .expect("an entity object")
}

/// A string value.
pub fn s(string: &str) -> Value {
    Value::from(string)
}

/// The text of a string value.
pub fn text(value: &Value) -> String {
    value
        .to_php_string()
        .map_or_else(String::new, |string| string.to_string_lossy().into_owned())
}

/// `$this->expectException($class)` and `expectExceptionMessage($message)`
/// (a substring).
#[track_caller]
pub fn assert_throws<T: Debug>(result: Result<T, Thrown>, class: &str, message: &str) {
    let e = result.expect_err("an exception");
    assert_eq!(e.class, class, "{}", e.message.to_string_lossy());
    assert!(
        e.message.to_string_lossy().contains(message),
        "\"{}\" does not contain \"{message}\"",
        e.message.to_string_lossy()
    );
}

/// The objects a list of values is.
pub fn objects(values: &[Value]) -> Vec<Object> {
    values.iter().map(object).collect()
}

/// An array of attributes.
pub const fn attributes(array: PhpArray) -> Attributes {
    Attributes::Array(array)
}
