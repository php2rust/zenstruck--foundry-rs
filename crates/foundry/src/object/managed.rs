//! The objects that a mapper manages: the entity objects of the ORM port
//! and, with the feature `mongodb`, the document objects of the ODM port.
//!
//! PHP has one kind of object. The two ports have one type each, with the
//! same operations, and one registry of method bodies each. The functions
//! here take an object or a class of either kind.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};
use php2rs_doctrine_orm::collection_object as collection;
use php2rs_doctrine_orm::object::{self as orm, EntityObject};
use php2rs_doctrine_orm::run_now::run_now;

#[cfg(feature = "mongodb")]
mod documents {
    use php2rs_compatibility_tools::value::Object;
    pub use php2rs_doctrine_mongodb_odm::object::{Call, DocumentObject, find_method, invoke};
    pub use php2rs_doctrine_mongodb_odm::persistent_collection::PersistentCollection;
    use php2rs_doctrine_persistence::php_reflection::ReflectionClass;

    /// The document object an object is.
    pub fn of(object: &Object) -> Option<&DocumentObject> {
        DocumentObject::of(&**object)
    }

    /// Whether the objects of a class are document objects.
    pub fn is_document_class(class: &str) -> bool {
        ReflectionClass::new(class)
            .and_then(|class| class.new_instance_without_constructor())
            .is_ok_and(|object| of(&object).is_some())
    }
}

/// Whether a class (or a parent) has the method `$class::$method()`.
pub fn has_method(class: &str, method: &str) -> bool {
    #[cfg(feature = "mongodb")]
    if documents::find_method(class, method).is_some() {
        return true;
    }
    orm::find_method(class, method).is_some()
}

/// `$object->$method(...$arguments)`.
///
/// # Errors
///
/// What the method throws, or PHP's `Error` for an undefined method.
pub fn invoke(object: &Object, method: &str, arguments: &[Value]) -> Result<Value, Thrown> {
    #[cfg(feature = "mongodb")]
    if documents::find_method(object.class(), method).is_some()
        && (documents::of(object).is_some() || orm::find_method(object.class(), method).is_none())
    {
        return documents::invoke(object, method, documents::Call::with(arguments));
    }
    orm::invoke(object, method, orm::Call::with(arguments))
}

/// `new $class(...$arguments)`.
///
/// # Errors
///
/// PHP's `Error` for a class that is not declared, or what the constructor
/// throws.
pub fn construct(class: &str, arguments: &[Value]) -> Result<Object, Thrown> {
    #[cfg(feature = "mongodb")]
    if documents::is_document_class(class)
        && let Some(object) = documents::DocumentObject::object(class)
    {
        if let Some(body) = documents::find_method(class, "__construct") {
            body(&object, documents::Call::with(arguments))?;
        }
        return Ok(object);
    }
    orm::construct(class, arguments)
}

/// `$object->$property = $value` on a public property: `None` for an object
/// of another kind, else whether the object has the property.
///
/// # Errors
///
/// PHP's error for the write.
pub fn assign(object: &Object, property: &str, value: Value) -> Option<Result<bool, Thrown>> {
    #[cfg(feature = "mongodb")]
    if let Some(document) = documents::of(object) {
        return Some(document.assign(property, value));
    }
    object
        .downcast_ref::<EntityObject>()
        .map(|entity| entity.assign(property, value))
}

/// `(new ReflectionClass($class))->newLazyGhost($initializer)`: `None` when
/// the class is not declared.
pub fn new_lazy_ghost(
    class: &str,
    initializer: impl Fn(&Object) -> Result<(), Thrown> + Send + Sync + 'static,
) -> Option<Object> {
    #[cfg(feature = "mongodb")]
    if documents::is_document_class(class) {
        return documents::DocumentObject::new_lazy_ghost(class, initializer);
    }
    EntityObject::new_lazy_ghost(class, initializer)
}

/// `ReflectionClass::isUninitializedLazyObject($object)`: `None` for an
/// object of another kind.
pub fn is_uninitialized_lazy_object(object: &Object) -> Option<bool> {
    #[cfg(feature = "mongodb")]
    if let Some(document) = documents::of(object) {
        return Some(document.is_uninitialized_lazy_object());
    }
    object
        .downcast_ref::<EntityObject>()
        .map(EntityObject::is_uninitialized_lazy_object)
}

/// `ReflectionClass::initializeLazyObject($object)`; nothing for an object
/// that is not lazy.
///
/// # Errors
///
/// What the initializer throws.
pub fn initialize_lazy_object(object: &Object) -> Result<(), Thrown> {
    #[cfg(feature = "mongodb")]
    if let Some(document) = documents::of(object) {
        return document.initialize();
    }
    object.initialize_lazy()
}

/// `ReflectionClass::resetAsLazyGhost($object, $initializer)`; nothing for
/// an object of another kind.
///
/// # Errors
///
/// PHP's error for an object that is lazy or that is being initialized.
pub fn reset_as_lazy_ghost(
    object: &Object,
    initializer: impl Fn(&Object) -> Result<(), Thrown> + Send + Sync + 'static,
) -> Result<(), Thrown> {
    #[cfg(feature = "mongodb")]
    if let Some(document) = documents::of(object) {
        return document.reset_as_lazy_ghost(initializer);
    }
    object
        .downcast_ref::<EntityObject>()
        .map_or(Ok(()), |entity| entity.reset_as_lazy_ghost(initializer))
}

/// `$collection->toArray()`.
///
/// # Errors
///
/// What the collection throws when it loads.
pub fn collection_to_array(collection: &Value) -> Result<PhpArray, Thrown> {
    #[cfg(feature = "mongodb")]
    if let Some(collection) = documents::PersistentCollection::of(collection) {
        return collection.to_array();
    }
    run_now(collection::to_array(collection))
}

/// `$collection->contains($element)`.
///
/// # Errors
///
/// What the collection throws when it loads.
pub fn collection_contains(collection: &Value, element: &Value) -> Result<bool, Thrown> {
    #[cfg(feature = "mongodb")]
    if let Some(collection) = documents::PersistentCollection::of(collection) {
        return collection.contains(element);
    }
    run_now(collection::contains(collection, element))
}

/// `$collection->add($element)`, or `$collection->set($key, $element)` with
/// a key.
///
/// # Errors
///
/// What the collection throws.
pub fn collection_add(collection: &Value, key: Option<Key>, element: Value) -> Result<(), Thrown> {
    #[cfg(feature = "mongodb")]
    if let Some(collection) = documents::PersistentCollection::of(collection) {
        return match key {
            None => collection.add(element),
            Some(key) => collection.set(&key, element),
        };
    }
    match key {
        None => collection::add(collection, element),
        Some(key) => run_now(collection::set(collection, key, element)),
    }
}
