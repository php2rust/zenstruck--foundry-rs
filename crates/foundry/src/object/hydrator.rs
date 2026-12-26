//! Port of `Hydrator`: sets the parameters that the constructor did not
//! take on the new object.
//!
//! PHP sets a value with symfony/property-access's `PropertyAccessor`.
//! The objects of a factory are entities of the port's class registry,
//! which `PropertyAccessor`'s port cannot read, so [`set_value`] does
//! what `PropertyAccessor::setValue()` does for them: it calls the
//! adder and remover of a collection property (`add`/`remove` and a
//! singular of the camelized name, `writeCollection()`), else the public
//! setter (`set` and the camelized name), else the method named as the
//! property (`ReflectionExtractor`'s getter-setter, which
//! `PropertyAccessor` enables), or writes the public property.
//! Not ported: `__set()` and `__call()`.
//!
//! `hydrateFromSnapshot()` writes the properties of a snapshot (an
//! `(array)` cast, with PHP's mangled names) back, as
//! symfony/polyfill-deepclone's `deepclone_hydrate()` does.
//!
//! Upstream: zenstruck/foundry src/Object/Hydrator.php

use std::slice;

use php2rs_compatibility_tools::value::{Key, Object, PhpArray, Thrown, Value};
use php2rs_doctrine_orm::collection_object::{self as collection, ArrayCollectionObject};
use php2rs_doctrine_orm::object::{Call, EntityObject, find_method, invoke};
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_persistence::php_reflection::{ReflectionProperty, class_info};
use symfony_string::inflector::{EnglishInflector, Inflector as _};

use super::property_locator;
use crate::lazy_value::ForceValue;

/// `Doctrine\Common\Collections\Collection`.
const COLLECTION: &str = "Doctrine\\Common\\Collections\\Collection";

/// `array|bool`: a list of names, or `true` for all.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Names {
    /// The names.
    List(Vec<String>),
    /// `true`.
    All,
}

impl Default for Names {
    fn default() -> Self {
        Self::List(Vec::new())
    }
}

impl Names {
    fn of(names: &[&str]) -> Self {
        if names.is_empty() {
            Self::All
        } else {
            Self::List(names.iter().map(|name| (*name).to_owned()).collect())
        }
    }

    fn contains(&self, name: &str) -> bool {
        match self {
            Self::All => true,
            Self::List(names) => names.iter().any(|known| known == name),
        }
    }
}

/// `Zenstruck\Foundry\Object\Hydrator`.
#[derive(Debug, Clone, Default)]
pub struct Hydrator {
    extra_attributes: Names,
    force_properties: Names,
}

impl Hydrator {
    /// `__invoke($object, $parameters)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for a parameter that the object
    /// cannot take, or what a setter throws.
    pub fn invoke(&self, object: &Object, parameters: &PhpArray) -> Result<(), Thrown> {
        for (key, value) in parameters.iter() {
            let parameter = key_name(key);

            if let Names::List(extra) = &self.extra_attributes
                && extra.contains(&parameter)
            {
                continue;
            }

            if self.should_force_property(&parameter) || ForceValue::of(value).is_some() {
                let value = ForceValue::of(value)
                    .map_or_else(|| value.clone(), |force| force.value.clone());

                if let Err(e) = force_set(object, &parameter, &value)
                    && !(e.class == "InvalidArgumentException"
                        && self.extra_attributes == Names::All)
                {
                    return Err(e);
                }

                continue;
            }

            if !set_value(object, &parameter, value.clone())? && self.extra_attributes != Names::All
            {
                return Err(Thrown::new(
                    "InvalidArgumentException",
                    format!(
                        "Cannot set attribute \"{parameter}\" for object \"{}\" (not public and no setter).",
                        object.class()
                    ),
                    0,
                ));
            }
        }

        Ok(())
    }

    /// `allowExtra(...$parameters)`.
    #[must_use]
    pub fn allow_extra(&self, parameters: &[&str]) -> Self {
        let mut clone = self.clone();
        clone.extra_attributes = Names::of(parameters);
        clone
    }

    /// `alwaysForce(...$properties)`.
    #[must_use]
    pub fn always_force(&self, properties: &[&str]) -> Self {
        let mut clone = self.clone();
        clone.force_properties = Names::of(properties);
        clone
    }

    /// `addAll($object, $property, $values)`: adds the values to a
    /// collection property through its adder when one exists (so domain
    /// logic in adders runs), without ever removing already present
    /// items. Forced properties and objects without accessors fall back to
    /// raw reflection.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` when the class has no such property,
    /// or what an adder throws.
    pub fn add_all(&self, object: &Object, property: &str, values: &[Value]) -> Result<(), Thrown> {
        if self.should_force_property(property) {
            // `forceSet(..., catchErrors: true)`
            let _ = force_set(
                object,
                property,
                &Value::Array(PhpArray::list(values.to_vec())),
            );
            return Ok(());
        }

        let current_value = get(object, property)?;
        let current_items: Vec<Value> = elements(&current_value)?
            .map_or_else(Vec::new, |items| items.values().cloned().collect());

        let new_items: Vec<Value> = values
            .iter()
            .filter(|value| !current_items.iter().any(|item| item.identical(value)))
            .cloned()
            .collect();

        if new_items.is_empty() {
            return Ok(());
        }

        let all_items: Vec<Value> = current_items
            .into_iter()
            .chain(new_items.iter().cloned())
            .collect();
        let all_items = PhpArray::list(all_items);
        let written = match set_value(object, property, Value::Array(all_items)) {
            Ok(written) => written,
            Err(e) if e.class == "TypeError" => false,
            Err(e) => return Err(e),
        };

        if !written {
            for new_item in &new_items {
                add(object, property, new_item, None)?;
            }
        }

        Ok(())
    }

    /// `shouldForceProperty($property)`.
    fn should_force_property(&self, property: &str) -> bool {
        self.force_properties.contains(property)
    }
}

/// A key as the property name PHP gives it.
fn key_name(key: &Key) -> String {
    String::from_utf8_lossy(&key.bytes()).into_owned()
}

/// `Hydrator::forceSet($object, $property, $value)`: sets the property
/// itself, whatever its visibility.
///
/// # Errors
///
/// An `InvalidArgumentException` when the class has no such property,
/// or PHP's error for the write (a `readonly` property, ...).
pub fn force_set(object: &Object, property: &str, value: &Value) -> Result<(), Thrown> {
    let mut value = ForceValue::unwrap(value);

    if let Value::Array(elements) = &value
        && is_doctrine_collection(object.class(), property)
    {
        value = ArrayCollectionObject::value(elements.clone());
    }

    accessible_property(object, property)?.set_value(object.as_ref(), value)
}

/// `Hydrator::add($object, $property, $value, $key)`: adds `value` to
/// the collection or array of the property (an inverse side), unless it
/// holds it already.
///
/// # Errors
///
/// An `InvalidArgumentException` when the class has no such property,
/// and what the collection throws.
pub fn add(object: &Object, property: &str, value: &Value, key: Option<Key>) -> Result<(), Thrown> {
    let reflection_property = accessible_property(object, property)?;

    // an inverse collection the constructor leaves uninitialized starts empty
    let inverse_value = if reflection_property.is_initialized(object.as_ref()) {
        reflection_property.get_value(object.as_ref())?
    } else {
        Value::Array(PhpArray::new())
    };

    let is_collection = matches!(&inverse_value, Value::Object(o) if o.instance_of(COLLECTION));
    let should_add = match &inverse_value {
        _ if is_collection => !run_now(collection::contains(&inverse_value, value))?,
        Value::Array(array) => !array.iter().any(|(_, element)| element.identical(value)),
        // `\Traversable` objects other than collections are not ported
        _ => false,
    };

    if !should_add {
        return Ok(());
    }

    let inverse_value = if is_collection {
        match key {
            None => collection::add(&inverse_value, value.clone())?,
            Some(key) => run_now(collection::set(&inverse_value, key, value.clone()))?,
        }
        inverse_value
    } else {
        let Value::Array(mut array) = inverse_value else {
            return Ok(());
        };
        match key {
            None => {
                array.push(value.clone()).map_err(|_| {
                    Thrown::new(
                        "Error",
                        "Cannot add element to the array as the next element is already occupied",
                        0,
                    )
                })?;
            }
            Some(key) => {
                array.insert(key, value.clone());
            }
        }
        Value::Array(array)
    };

    // `forceSet(..., catchErrors: true)`
    let _ = force_set(object, property, &inverse_value);
    Ok(())
}

/// `Hydrator::get($object, $property)`.
///
/// # Errors
///
/// An `InvalidArgumentException` when the class has no such property.
pub fn get(object: &Object, property: &str) -> Result<Value, Thrown> {
    accessible_property(object, property)?.get_value(object.as_ref())
}

/// `accessibleProperty($object, $name)`.
fn accessible_property(object: &Object, name: &str) -> Result<ReflectionProperty, Thrown> {
    property_locator::find(object.class(), name).ok_or_else(|| {
        Thrown::new(
            "InvalidArgumentException",
            format!(
                "Class \"{}\" does not have property \"{name}\".",
                object.class()
            ),
            0,
        )
    })
}

/// `isDoctrineCollection($object, $property)`: a named type, or a union
/// or intersection type (`A|B`, `A&B`) of which a member is, the
/// `Collection` interface.
fn is_doctrine_collection(class: &str, property: &str) -> bool {
    property_locator::find(class, property)
        .and_then(|property| {
            property.get_type().map(|ty| {
                ty.get_name()
                    .split(['|', '&'])
                    .any(|name| name == COLLECTION)
            })
        })
        .unwrap_or(false)
}

/// `Hydrator::hydrateFromOtherObject($object, $other)`: gives `object` the
/// value of each initialized property of `other`.
///
/// # Errors
///
/// An `InvalidArgumentException` when `other` has no such property.
pub fn hydrate_from_other_object(object: &Object, other: &Object) -> Result<(), Thrown> {
    let mut properties: Vec<String> = Vec::new();
    let mut class = class_info(object.class());
    while let Some(info) = class {
        for property in info.properties() {
            if !properties.iter().any(|name| name == property.name()) {
                properties.push(property.name().to_owned());
            }
        }
        class = info.parent().and_then(class_info);
    }

    for property in properties {
        let reflection = accessible_property(other, &property)?;
        if reflection.is_static() || !reflection.is_initialized(other.as_ref()) {
            continue;
        }

        // `forceSet(..., catchErrors: true)`
        let _ = force_set(object, &property, &get(other, &property)?);
    }
    Ok(())
}

/// `Hydrator::hydrateFromSnapshot($object, $snapshot)`: writes each
/// property of the snapshot back.
///
/// A key is a property name as `(array)`
/// gives it: `"\0Class\0name"` for a private property of `Class`,
/// `"\0*\0name"` for a protected one, `"name"` for a public one.
///
/// # Errors
///
/// An `InvalidArgumentException` when the object has no such property,
/// or PHP's error for the write.
pub fn hydrate_from_snapshot(object: &Object, snapshot: &PhpArray) -> Result<(), Thrown> {
    for (key, value) in snapshot.iter() {
        let key = key_name(key);
        // a property name has no NUL: the last one ends the scope (an anonymous class's name has one)
        let property = match key.strip_prefix('\0').and_then(|key| key.rsplit_once('\0')) {
            Some(("*", name)) => accessible_property(object, name)?,
            Some((scope, name)) => ReflectionProperty::new(scope, name)?,
            None => accessible_property(object, &key)?,
        };
        property.set_value(object.as_ref(), value.clone())?;
    }
    Ok(())
}

/// `PropertyAccessor::setValue($object, $property, $value)` for an
/// object of the class registry: `false` where PHP throws
/// `NoSuchPropertyException`.
///
/// # Errors
///
/// What the setter throws, or PHP's error for the write.
pub fn set_value(object: &Object, property: &str, value: Value) -> Result<bool, Thrown> {
    if let Some((adder, remover)) = adder_and_remover(object.class(), property) {
        write_collection(object, property, &value, &adder, &remover)?;
        return Ok(true);
    }

    let setter = format!("set{}", camelize(property));
    if find_method(object.class(), &setter).is_some() {
        invoke(object, &setter, Call::with(&[value]))?;
        return Ok(true);
    }

    // `enable_getter_setter_extraction`: a jQuery style method, `last($item)`
    let getsetter = lcfirst(&camelize(property));
    if find_method(object.class(), &getsetter).is_some() {
        invoke(object, &getsetter, Call::with(&[value]))?;
        return Ok(true);
    }

    match property_locator::find(object.class(), property) {
        Some(reflection) if reflection.is_public() && !reflection.is_static() => {
            if let Some(entity) = object.downcast_ref::<EntityObject>() {
                return entity.assign(property, value);
            }
            reflection.set_value(object.as_ref(), value)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// `ReflectionExtractor::findAdderAndRemover()`: the `add` and `remove`
/// methods of a singular form of the camelized property, when the class
/// has both.
fn adder_and_remover(class: &str, property: &str) -> Option<(String, String)> {
    let singulars = EnglishInflector::new()
        .singularize(camelize(property).as_bytes())
        .ok()?;
    singulars.iter().find_map(|singular| {
        let singular = String::from_utf8_lossy(singular);
        let adder = format!("add{singular}");
        let remover = format!("remove{singular}");
        (find_method(class, &adder).is_some() && find_method(class, &remover).is_some())
            .then_some((adder, remover))
    })
}

/// The elements of an array or a `Traversable` value
/// (`iterator_to_array()`); `None` for another value.
fn elements(value: &Value) -> Result<Option<PhpArray>, Thrown> {
    match value {
        Value::Array(array) => Ok(Some(array.clone())),
        Value::Object(object) if object.instance_of(COLLECTION) => {
            run_now(collection::to_array(value)).map(Some)
        }
        _ => Ok(None),
    }
}

/// `PropertyAccessor::writeCollection()`: removes the elements of the
/// current value (the getter's) that `collection` lacks, then adds those
/// of `collection` that the current value lacks.
fn write_collection(
    object: &Object,
    property: &str,
    collection: &Value,
    adder: &str,
    remover: &str,
) -> Result<(), Thrown> {
    let Some(new_items) = elements(collection)? else {
        return Err(Thrown::new(
            "InvalidArgumentException",
            format!(
                "Cannot set attribute \"{property}\" for object \"{}\" (not public and no setter).",
                object.class()
            ),
            0,
        ));
    };
    let getter = format!("get{}", camelize(property));
    let previous = if find_method(object.class(), &getter).is_some() {
        elements(&invoke(object, &getter, Call::default())?)?
    } else {
        None
    };
    let contains =
        |items: &PhpArray, item: &Value| items.values().any(|known| known.identical(item));

    let previous = previous.filter(|previous| !previous.is_empty());
    if let Some(previous) = &previous {
        for item in previous.values() {
            if !contains(&new_items, item) {
                invoke(object, remover, Call::with(slice::from_ref(item)))?;
            }
        }
    }
    for item in new_items.values() {
        if previous
            .as_ref()
            .is_none_or(|previous| !contains(previous, item))
        {
            invoke(object, adder, Call::with(slice::from_ref(item)))?;
        }
    }
    Ok(())
}

/// `lcfirst($string)`.
fn lcfirst(string: &str) -> String {
    let mut chars = string.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_ascii_lowercase().to_string() + chars.as_str()
    })
}

/// `PropertyAccessor`'s `camelize()`: `first_name` → `FirstName`.
fn camelize(property: &str) -> String {
    property
        .split(['_', ' '])
        .map(|part| {
            let mut chars = part.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_ascii_uppercase().to_string() + chars.as_str()
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::camelize;

    #[rstest]
    #[case::simple("name", "Name")]
    #[case::camel("firstIdPart", "FirstIdPart")]
    #[case::snake("first_id_part", "FirstIdPart")]
    fn camelizes(#[case] property: &str, #[case] expected: &str) {
        assert_eq!(camelize(property), expected);
    }
}
