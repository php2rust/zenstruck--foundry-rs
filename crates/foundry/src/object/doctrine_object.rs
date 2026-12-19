//! The objects the factories make: the ORM port's entities
//! ([`EntityObject`]) and the MongoDB ODM port's documents
//! ([`DocumentObject`]).
//!
//! Each port registers the bodies of the methods of its classes, and has
//! its own lazy ghosts; PHP needs nothing of this. The class registry
//! (persistence's `php_reflection`) says which of the two a class makes.
//!
//! Upstream: none

use php_value::{Object, Thrown, Value};
use php2rust_doctrine_mongodb_odm::object::{self as document, DocumentObject};
use php2rust_doctrine_orm::object::{self as entity, EntityObject};
use php2rust_doctrine_persistence::php_reflection::ReflectionClass;

use crate::exception::not_ported;

/// `method_exists($class, $method)`, for a method whose body one of the
/// ports has.
pub(crate) fn has_method(class: &str, method: &str) -> bool {
    entity::find_method(class, method).is_some() || document::find_method(class, method).is_some()
}

/// `$object->$method(...$arguments)`.
///
/// # Errors
///
/// What the method throws, or PHP's `Error` for an undefined method.
pub(crate) fn call(object: &Object, method: &str, arguments: &[Value]) -> Result<Value, Thrown> {
    if entity::find_method(object.class(), method).is_none()
        && let Some(body) = document::find_method(object.class(), method)
    {
        return body(object, document::Call::with(arguments));
    }
    entity::invoke(object, method, entity::Call::with(arguments))
}

/// `new $class(...$arguments)`.
///
/// # Errors
///
/// What the constructor throws.
pub(crate) fn construct(class: &ReflectionClass, arguments: &[Value]) -> Result<Object, Thrown> {
    if let Ok(object) = class.new_instance_without_constructor()
        && DocumentObject::of(&*object).is_some()
    {
        if has_method(class.get_name(), "__construct") {
            call(&object, "__construct", arguments)?;
        }
        return Ok(object);
    }
    entity::construct(class.get_name(), arguments)
}

/// `$object->$property = $value`: `None` for an object of neither port,
/// `false` when its class declares no such property.
///
/// # Errors
///
/// PHP's `Error` for a `readonly` property, or what the initializer of a
/// lazy ghost throws.
pub(crate) fn assign(
    object: &Object,
    property: &str,
    value: &Value,
) -> Option<Result<bool, Thrown>> {
    if let Some(entity) = object.downcast_ref::<EntityObject>() {
        return Some(entity.assign(property, value.clone()));
    }
    DocumentObject::of(&**object).map(|document| document.assign(property, value.clone()))
}

/// `ReflectionClass::isUninitializedLazyObject($object)`.
pub(crate) fn is_uninitialized_lazy_object(object: &Object) -> bool {
    object
        .downcast_ref::<EntityObject>()
        .is_some_and(EntityObject::is_uninitialized_lazy_object)
        || DocumentObject::of(&**object).is_some_and(DocumentObject::is_uninitialized_lazy_object)
}

/// `ReflectionClass::initializeLazyObject($object)`: nothing for an
/// object that is not lazy.
///
/// # Errors
///
/// What the initializer throws.
pub(crate) fn initialize_lazy_object(object: &Object) -> Result<(), Thrown> {
    if let Some(entity) = object.downcast_ref::<EntityObject>() {
        return entity.initialize();
    }
    DocumentObject::of(&**object).map_or(Ok(()), DocumentObject::initialize)
}

/// `ReflectionClass::resetAsLazyGhost($object, $initializer)`.
///
/// # Errors
///
/// A `LogicException` for an entity: the ORM port's objects cannot become
/// lazy again. PHP's error for an object that is lazy already.
pub(crate) fn reset_as_lazy_ghost(
    object: &Object,
    initializer: impl Fn(&Object) -> Result<(), Thrown> + Send + Sync + 'static,
) -> Result<(), Thrown> {
    DocumentObject::of(&**object).map_or_else(
        || {
            Err(not_ported(&format!(
                "Auto-refresh of \"{}\" (ReflectionClass::resetAsLazyGhost() of an entity)",
                object.class()
            )))
        },
        |document| document.reset_as_lazy_ghost(initializer),
    )
}
