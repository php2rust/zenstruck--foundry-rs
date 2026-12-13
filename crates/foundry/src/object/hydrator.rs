//! Port of `Hydrator`: sets the parameters that the constructor did not
//! take on the new object.
//!
//! PHP sets a value with symfony/property-access's `PropertyAccessor`.
//! The objects of a factory are entities of the port's class registry,
//! which `PropertyAccessor`'s port cannot read, so [`set_value`] does
//! what `PropertyAccessor::setValue()` does for them: it calls the
//! public setter (`set` and the camelized name) or writes the public
//! property. Not ported: adders and removers, `__set()` and `__call()`.
//!
//! Not ported either: `add()`, `addAll()`, `hydrateFromOtherObject()`
//! and `hydrateFromSnapshot()` (relationship wiring and auto-refresh).
//!
//! Upstream: zenstruck/foundry src/Object/Hydrator.php

use php_value::{Key, Object, PhpArray, Thrown, Value};
use php2rust_doctrine_orm::collection_object::ArrayCollectionObject;
use php2rust_doctrine_orm::object::{Call, EntityObject, find_method, invoke};
use php2rust_doctrine_persistence::php_reflection::ReflectionProperty;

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
                && extra.iter().any(|name| *name == parameter)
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

/// `isDoctrineCollection($object, $property)`.
fn is_doctrine_collection(class: &str, property: &str) -> bool {
    property_locator::find(class, property)
        .and_then(|property| property.get_type().map(|ty| ty.get_name() == COLLECTION))
        .unwrap_or(false)
}

/// `PropertyAccessor::setValue($object, $property, $value)` for an
/// object of the class registry: `false` where PHP throws
/// `NoSuchPropertyException`.
///
/// # Errors
///
/// What the setter throws, or PHP's error for the write.
pub fn set_value(object: &Object, property: &str, value: Value) -> Result<bool, Thrown> {
    let setter = format!("set{}", camelize(property));
    if find_method(object.class(), &setter).is_some() {
        invoke(object, &setter, Call::with(&[value]))?;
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
