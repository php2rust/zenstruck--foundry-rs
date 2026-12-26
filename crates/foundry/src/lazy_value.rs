//! Port of `LazyValue` and `ForceValue`, with the `lazy()`, `memoize()`
//! and `force()` functions.
//!
//! Upstream: zenstruck/foundry src/LazyValue.php src/ForceValue.php src/functions.php

#![expect(
    clippy::disallowed_types,
    reason = "a lazy value is a PHP object, shared as PHP shares objects (Arc)"
)]

use std::fmt;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value};

use crate::factory::Factory;
use crate::factory_collection::FactoryCollection;
use crate::poison::ignore_poison;

/// The callable of a lazy value.
pub type LazyFactory = Arc<dyn Fn() -> Result<Value, Thrown> + Send + Sync>;

/// `Zenstruck\Foundry\LazyValue`.
#[expect(clippy::struct_excessive_bools, reason = "upstream's flags")]
pub struct LazyValue {
    factory: LazyFactory,
    memoize: bool,
    from_factory: bool,
    memoized_value: Mutex<Option<Value>>,
}

impl fmt::Debug for LazyValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LazyValue")
            .field("memoize", &self.memoize)
            .finish_non_exhaustive()
    }
}

impl LazyValue {
    /// `LazyValue::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\LazyValue";

    /// `LazyValue::new($factory)`.
    #[must_use]
    #[expect(
        clippy::new_ret_no_self,
        reason = "PHP's static constructor; the object is a PHP value"
    )]
    pub fn new(factory: LazyFactory) -> Value {
        Value::new_object(Self {
            factory,
            memoize: false,
            from_factory: false,
            memoized_value: Mutex::new(None),
        })
    }

    /// `LazyValue::memoize($factory)`.
    #[must_use]
    pub fn memoize(factory: LazyFactory) -> Value {
        Value::new_object(Self {
            factory,
            memoize: true,
            from_factory: false,
            memoized_value: Mutex::new(None),
        })
    }

    /// `LazyValue::memoizeFromFactory($factory)`: `$factory->create()`
    /// of a factory or a collection, memoized.
    #[must_use]
    pub fn memoize_from_factory(create: LazyFactory) -> Value {
        Value::new_object(Self {
            factory: create,
            memoize: true,
            from_factory: true,
            memoized_value: Mutex::new(None),
        })
    }

    /// The lazy value a value is.
    #[must_use]
    pub fn of(value: &Value) -> Option<&Self> {
        value.as_object()?.downcast_ref::<Self>()
    }

    /// `$lazyValue()`.
    ///
    /// # Errors
    ///
    /// What the factory throws.
    pub fn invoke(&self) -> Result<Value, Thrown> {
        if self.memoize
            && let Some(value) = self
                .memoized_value
                .lock()
                .unwrap_or_else(ignore_poison)
                .as_ref()
                .filter(|value| !value.is_null())
        {
            return Ok(value.clone());
        }

        let mut value = (self.factory)()?;

        if let Some(lazy) = Self::of(&value) {
            value = lazy.invoke()?;
        }

        // memoizeFromFactory() creates the object in its own callback, so what is memoized here is
        // the object; a user callback returning a factory memoizes the factory instead, which
        // creates a new object on each use of the value
        if !self.from_factory
            && self.memoize
            && (Factory::of(&value).is_some() || FactoryCollection::of(&value).is_some())
        {
            symfony_deprecation_contracts::trigger_deprecation(
                b"zenstruck/foundry",
                b"2.13",
                b"Passing a factory to memoize() is deprecated and will throw an error in Foundry 3: it memoizes the factory and not the object it creates, so a new object is created on each use. Use Factory::new()->memoize() instead, or create the object in the callback.",
            );
        }

        if let Value::Array(array) = value {
            value = Value::Array(normalize_array(&array)?);
        }

        if self.memoize {
            *self.memoized_value.lock().unwrap_or_else(ignore_poison) = Some(value.clone());
        }

        Ok(value)
    }
}

/// `normalizeArray($value)`: every lazy value in the (nested) array
/// evaluated.
fn normalize_array(array: &PhpArray) -> Result<PhpArray, Thrown> {
    let mut normalized = PhpArray::new();
    for (key, value) in array.iter() {
        let value = match value {
            Value::Array(inner) => Value::Array(normalize_array(inner)?),
            value => match LazyValue::of(value) {
                Some(lazy) => lazy.invoke()?,
                None => value.clone(),
            },
        };
        normalized.insert(key.clone(), value);
    }
    Ok(normalized)
}

impl PhpObject for LazyValue {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

/// `Zenstruck\Foundry\ForceValue`: a value set on the property itself,
/// without its setter.
#[derive(Debug, Clone)]
pub struct ForceValue {
    /// `$value`.
    pub value: Value,
}

impl ForceValue {
    /// `ForceValue::class`.
    pub const CLASS: &'static str = "Zenstruck\\Foundry\\ForceValue";

    /// The force value a value is.
    #[must_use]
    pub fn of(value: &Value) -> Option<&Self> {
        value.as_object()?.downcast_ref::<Self>()
    }

    /// `ForceValue::unwrap($what)`: the values of force values, in arrays
    /// too.
    #[must_use]
    pub fn unwrap(what: &Value) -> Value {
        if let Value::Array(array) = what {
            let mut unwrapped = PhpArray::new();
            for (key, value) in array.iter() {
                unwrapped.insert(key.clone(), Self::unwrap(value));
            }
            return Value::Array(unwrapped);
        }
        Self::of(what).map_or_else(|| what.clone(), |force| force.value.clone())
    }
}

impl PhpObject for ForceValue {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        let mut properties = PhpArray::new();
        properties.insert("value", self.value.clone());
        properties
    }
}

/// `lazy($factory)`.
#[must_use]
pub fn lazy(factory: impl Fn() -> Result<Value, Thrown> + Send + Sync + 'static) -> Value {
    LazyValue::new(Arc::new(factory))
}

/// `memoize($factory)`.
#[must_use]
pub fn memoize(factory: impl Fn() -> Result<Value, Thrown> + Send + Sync + 'static) -> Value {
    LazyValue::memoize(Arc::new(factory))
}

/// `force($value)`.
#[must_use]
pub fn force(value: Value) -> Value {
    Value::new_object(ForceValue { value })
}
