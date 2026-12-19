//! The fixtures of the upstream unit tests: their classes, declared in
//! the class registries ([`classes`]), and their factories
//! ([`factories`]), with what PHP gives the tests for free (method calls,
//! property reads, the `Factories` trait's hooks).
//!
//! Upstream: none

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

use foundry::configuration::Configuration;
use foundry::factory::{Attributes, Factory, FactoryDefinition};
use foundry::test::factories::{boot_foundry_for_unit_test, shutdown_foundry};
use php_value::{Object, PhpArray, Thrown, Value};
use php2rust_doctrine_mongodb_odm::object::DocumentObject;
use php2rust_doctrine_orm::object::{Call, EntityObject, invoke};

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
    invoke(object, method, Call::with(arguments))
}

/// `$object->$property` of an entity or a document.
pub fn prop(object: &Object, property: &str) -> Value {
    try_prop(object, property).expect(property)
}

/// `$object->$property`, or what the initializer of a lazy object throws.
pub fn try_prop(object: &Object, property: &str) -> Result<Value, Thrown> {
    Ok(DocumentObject::of(&**object)
        .map_or_else(
            || entity(object).read(property),
            |document| document.read(property),
        )?
        .unwrap_or_default())
}

/// `$object->$property = $value` of an entity or a document.
pub fn set_prop(object: &Object, property: &str, value: Value) {
    if let Some(document) = DocumentObject::of(&**object) {
        document.assign(property, value).expect(property);
    } else {
        entity(object).assign(property, value).expect(property);
    }
}

/// `(new \ReflectionClass($object))->isUninitializedLazyObject($object)`.
pub fn is_uninitialized_lazy_object(object: &Object) -> bool {
    DocumentObject::of(&**object).map_or_else(
        || entity(object).is_uninitialized_lazy_object(),
        DocumentObject::is_uninitialized_lazy_object,
    )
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
