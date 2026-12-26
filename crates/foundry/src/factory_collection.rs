//! Port of `FactoryCollection`: several objects of one factory.
//!
//! PHP's `$items` is a closure that gives the attributes or factories of
//! the collection's objects; here it is an [`Items`] closure. A sequence
//! is an iterable of attributes or a callable that gives one
//! ([`Sequence`]); a generator ([`Iterable::Generator`]) can be
//! traversed once, as in PHP.
//!
//! `range()` draws its count with `mt_rand()`: here a generator of the
//! collection's own, which Faker's seed does not reach (PHP has one
//! global `mt_rand()` state).
//!
//! Not ported: `asDataProvider()` and `getIterator()` (data providers).
//!
//! Upstream: zenstruck/foundry src/FactoryCollection.php

#![expect(
    clippy::disallowed_types,
    reason = "the items closure is shared by the collection's clones (Arc), as PHP clones share it"
)]

use std::cell::RefCell;
use std::fmt;
use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, Thrown, Value, php_array};
use php2rs_fakerphp_faker::mt_rand::MtRand;

use crate::configuration::Configuration;
use crate::exception::not_ported;
use crate::factory::{Attributes, FACTORY, Factory, FactoryKind, ReflectedMethod};
use crate::lazy_value::LazyValue;
use crate::object::instantiator::Parameter;
use crate::persistence::persist_mode::PersistMode;
use crate::poison::ignore_poison;

/// `Zenstruck\Foundry\FactoryCollection`.
pub const FACTORY_COLLECTION: &str = "Zenstruck\\Foundry\\FactoryCollection";

/// A PHP generator: traversed once.
#[derive(Clone)]
pub struct Generator(Arc<Mutex<Option<GeneratorIterator>>>);

/// What a generator yields.
type GeneratorIterator = Box<dyn Iterator<Item = Result<Value, Thrown>> + Send>;

impl fmt::Debug for Generator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Generator")
    }
}

impl Generator {
    /// A generator that yields what the iterator gives.
    pub fn new(iterator: impl Iterator<Item = Result<Value, Thrown>> + Send + 'static) -> Self {
        Self(Arc::new(Mutex::new(Some(Box::new(iterator)))))
    }

    /// `foreach ($generator as $value)`.
    fn traverse(&self) -> Result<Vec<Value>, Thrown> {
        let iterator = self.0.lock().unwrap_or_else(ignore_poison).take();
        let Some(iterator) = iterator else {
            return Err(Thrown::new(
                "Exception",
                "Cannot traverse an already closed generator",
                0,
            ));
        };
        iterator.collect()
    }
}

/// An `iterable`: an array or a generator.
#[derive(Debug, Clone)]
pub enum Iterable {
    /// An array.
    Array(PhpArray),
    /// A generator.
    Generator(Generator),
}

impl Iterable {
    /// `foreach ($iterable as $value)`.
    fn values(&self) -> Result<Vec<Value>, Thrown> {
        match self {
            Self::Array(array) => Ok(array.values().cloned().collect()),
            Self::Generator(generator) => generator.traverse(),
        }
    }
}

/// `iterable|callable $sequence`: the attributes (or factories) of each
/// object, or a callable that gives them.
#[derive(Clone)]
pub enum Sequence {
    /// An iterable.
    Iterable(Iterable),
    /// `callable(): iterable`.
    Callable(Arc<dyn Fn() -> Result<Iterable, Thrown> + Send + Sync>),
}

impl fmt::Debug for Sequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Iterable(iterable) => f.debug_tuple("Iterable").field(iterable).finish(),
            Self::Callable(_) => f.write_str("Callable"),
        }
    }
}

impl Sequence {
    /// An array sequence.
    #[must_use]
    pub const fn array(array: PhpArray) -> Self {
        Self::Iterable(Iterable::Array(array))
    }

    /// A callable sequence.
    pub fn callable(
        callable: impl Fn() -> Result<Iterable, Thrown> + Send + Sync + 'static,
    ) -> Self {
        Self::Callable(Arc::new(callable))
    }

    /// `if (\is_callable($sequence)) $sequence = $sequence();`.
    pub(crate) fn into_iterable(self) -> Result<Iterable, Thrown> {
        match self {
            Self::Iterable(iterable) => Ok(iterable),
            Self::Callable(callable) => callable(),
        }
    }
}

/// An element of `$items`: attributes, or a factory.
#[derive(Debug, Clone)]
pub enum Item {
    /// The attributes of an object.
    Attributes(Attributes),
    /// A factory.
    Factory(Box<Factory>),
}

impl Item {
    /// The item a PHP value is: a factory, or attributes.
    fn of(value: &Value) -> Result<Self, Thrown> {
        if let Some(factory) = Factory::of(value) {
            return Ok(Self::Factory(Box::new(factory.clone())));
        }
        Attributes::from_value(value, &format!("{FACTORY}::with")).map(Self::Attributes)
    }
}

/// `\Closure $items`.
pub type Items = Arc<dyn Fn() -> Result<Vec<Item>, Thrown> + Send + Sync>;

/// A state's attributes callable: `callable(int): array`.
pub type StateAttributes = Arc<dyn Fn(i64) -> Result<PhpArray, Thrown> + Send + Sync>;

thread_local! {
    /// PHP's `mt_rand()` state, for `range()`.
    static MT_RAND: RefCell<MtRand> = RefCell::new(MtRand::default());
}

/// `Zenstruck\Foundry\FactoryCollection`.
#[derive(Clone)]
pub struct FactoryCollection {
    /// `$factory`.
    pub factory: Factory,
    items: Items,
    persist_mode: PersistMode,
    is_root_factory: bool,
}

impl fmt::Debug for FactoryCollection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FactoryCollection")
            .field("factory", &self.factory)
            .field("persist_mode", &self.persist_mode)
            .field("is_root_factory", &self.is_root_factory)
            .finish_non_exhaustive()
    }
}

impl FactoryCollection {
    /// `new FactoryCollection($factory, $items)`.
    fn new(factory: Factory, items: Items) -> Result<Self, Thrown> {
        let persist_mode = if factory.kind() == FactoryKind::PersistentObject {
            factory.persist_mode()?
        } else {
            PersistMode::WithoutPersisting
        };
        Ok(Self {
            factory,
            items,
            persist_mode,
            is_root_factory: true,
        })
    }

    /// The collection as a PHP value.
    #[must_use]
    pub fn value(&self) -> Value {
        Value::new_object(FactoryCollectionObject(self.clone()))
    }

    /// The collection a value is.
    #[must_use]
    pub fn of(value: &Value) -> Option<&Self> {
        value
            .as_object()?
            .downcast_ref::<FactoryCollectionObject>()
            .map(|object| &object.0)
    }

    /// `withPersistMode($persistMode)`.
    #[must_use]
    pub fn with_persist_mode(&self, persist_mode: PersistMode) -> Self {
        let mut clone = self.clone();
        clone.persist_mode = persist_mode;
        clone
    }

    /// `notRootFactory()`.
    #[must_use]
    pub fn not_root_factory(&self) -> Self {
        let mut clone = self.clone();
        clone.is_root_factory = false;
        clone
    }

    /// `FactoryCollection::accepts($potentialFactories)`: a non-empty list
    /// of object factories of one class.
    #[must_use]
    pub fn accepts(potential_factories: &PhpArray) -> bool {
        if potential_factories.is_empty() || !potential_factories.is_list() {
            return false;
        }

        let Some(first) = potential_factories
            .values()
            .next()
            .and_then(Factory::of)
            .filter(|factory| factory.kind().is_object())
        else {
            return false;
        };

        potential_factories.values().all(|potential_factory| {
            Factory::of(potential_factory).is_some_and(|factory| {
                factory.kind().is_object() && factory.class() == first.class()
            })
        })
    }

    /// `FactoryCollection::fromFactoriesList($factories)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for factories of several classes.
    pub fn from_factories_list(factories: &PhpArray) -> Result<Self, Thrown> {
        if !Self::accepts(factories) {
            return Err(Thrown::new(
                "InvalidArgumentException",
                "All factories must be of the same type.",
                0,
            ));
        }

        let factories: Vec<Factory> = factories
            .values()
            .filter_map(Factory::of)
            .cloned()
            .collect();
        let first = factories[0].clone();
        Self::new(
            first,
            Arc::new(move || {
                Ok(factories
                    .iter()
                    .map(|factory| Item::Factory(Box::new(factory.clone())))
                    .collect())
            }),
        )
    }

    /// `FactoryCollection::many($factory, $count)`.
    ///
    /// # Errors
    ///
    /// What booting Foundry throws (from the persist mode).
    pub fn many(factory: Factory, count: usize) -> Result<Self, Thrown> {
        Self::new(
            factory,
            Arc::new(move || Ok(vec![Item::Attributes(Attributes::default()); count])),
        )
    }

    /// `FactoryCollection::range($factory, $min, $max)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` when `min > max`.
    pub fn range(factory: Factory, min: i64, max: i64) -> Result<Self, Thrown> {
        if min > max {
            return Err(Thrown::new(
                "InvalidArgumentException",
                "Min must be less than max.",
                0,
            ));
        }

        Self::new(
            factory,
            Arc::new(move || {
                let count = MT_RAND.with_borrow_mut(|mt| mt.range(min, max));
                let count = usize::try_from(count).map_err(|_| {
                    Thrown::new(
                        "ValueError",
                        "array_fill(): Argument #2 ($count) must be greater than or equal to 0",
                        0,
                    )
                })?;
                Ok(vec![Item::Attributes(Attributes::default()); count])
            }),
        )
    }

    /// `FactoryCollection::sequence($factory, $items)`.
    ///
    /// # Errors
    ///
    /// What booting Foundry throws (from the persist mode).
    pub fn sequence(factory: Factory, items: Iterable) -> Result<Self, Thrown> {
        Self::new(
            factory,
            Arc::new(move || items.values()?.iter().map(Item::of).collect()),
        )
    }

    /// `memoize()`.
    #[must_use]
    pub fn memoize(&self) -> Value {
        let collection = self.clone();
        LazyValue::memoize_from_factory(Arc::new(move || {
            Ok(Value::Array(PhpArray::list(
                collection.create(Attributes::default())?,
            )))
        }))
    }

    /// `create($attributes)`.
    ///
    /// # Errors
    ///
    /// What a creation throws.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "upstream's create($attributes)"
    )]
    pub fn create(&self, attributes: Attributes) -> Result<Vec<Value>, Thrown> {
        let mut factories = self.all()?;

        if Configuration::instance()?.flush_once
            && self.is_root_factory
            && self.factory.kind() == FactoryKind::PersistentObject
            && self.factory.is_persisting()?
        {
            let last_factory = factories.pop();
            factories = factories.iter().map(Factory::not_root_factory).collect();
            if let Some(last_factory) = last_factory {
                factories.push(last_factory);
            }
        }

        factories
            .iter()
            .map(|factory| factory.create(attributes.clone()))
            .collect()
    }

    /// `all()`.
    ///
    /// # Errors
    ///
    /// What the items closure throws.
    pub fn all(&self) -> Result<Vec<Factory>, Thrown> {
        let mut factories = Vec::new();
        let mut i = 1;
        for attributes_or_factory in (self.items)()? {
            match attributes_or_factory {
                Item::Factory(factory) => factories.push(*factory),
                Item::Attributes(attributes) => {
                    factories.push(
                        self.factory
                            .with(attributes)
                            .with(Attributes::Array(php_array!["__index" => i])),
                    );
                    i += 1;
                }
            }
        }

        Ok(factories
            .into_iter()
            .map(|factory| {
                if factory.kind() != FactoryKind::PersistentObject {
                    return factory;
                }
                let factory = if self.is_root_factory {
                    factory
                } else {
                    factory.not_root_factory()
                };
                factory.with_persist_mode(self.persist_mode)
            })
            .collect())
    }

    /// `distribute($field, $values)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` when there are not as many values as
    /// factories, or what the items closure throws.
    pub fn distribute(&self, field: &str, values: &[Value]) -> Result<Self, Thrown> {
        let factories = self.all()?;

        if factories.len() != values.len() {
            return Err(Thrown::new(
                "InvalidArgumentException",
                "Number of values must match number of factories.",
                0,
            ));
        }

        let field = field.to_owned();
        let values = values.to_vec();
        Self::new(
            self.factory.clone(),
            Arc::new(move || {
                Ok(factories
                    .iter()
                    .zip(&values)
                    .map(|(factory, value)| {
                        let mut attributes = PhpArray::new();
                        attributes.insert(field.as_str(), value.clone());
                        Item::Factory(Box::new(factory.with(Attributes::Array(attributes))))
                    })
                    .collect())
            }),
        )
    }

    /// `map($callback)`.
    ///
    /// # Errors
    ///
    /// What the items closure throws.
    pub fn map(
        &self,
        callback: impl Fn(&Factory) -> Result<Factory, Thrown> + Send + Sync + 'static,
    ) -> Result<Self, Thrown> {
        let factories = self.all()?;

        if factories.is_empty() {
            return Ok(self.clone());
        }

        Self::new(
            self.factory.clone(),
            Arc::new(move || {
                factories
                    .iter()
                    .map(|factory| {
                        callback(factory).map(|factory| Item::Factory(Box::new(factory)))
                    })
                    .collect()
            }),
        )
    }

    /// `reuse(...$objects)`.
    ///
    /// # Errors
    ///
    /// What the items closure or `ObjectFactory::reuse()` throws.
    pub fn reuse(&self, objects: &[Value]) -> Result<Self, Thrown> {
        if objects.is_empty() {
            return Ok(self.clone());
        }

        let objects = objects.to_vec();
        self.map(move |factory| {
            if factory.kind().is_object() {
                factory.reuse(&objects)
            } else {
                Ok(factory.clone())
            }
        })
    }

    /// `applyStateMethod($stateMethodName, $attributes)`.
    ///
    /// # Errors
    ///
    /// An `InvalidArgumentException` for a method that does not exist or
    /// is static; when the collection is used, for parameters that do not
    /// match the method or a method that does not return a factory of the
    /// same class.
    pub fn apply_state_method(
        &self,
        state_method_name: &str,
        attributes: Option<StateAttributes>,
    ) -> Result<Self, Thrown> {
        let attributes: StateAttributes =
            attributes.unwrap_or_else(|| Arc::new(|_index| Ok(PhpArray::new())));

        let Some(reflection_method) = self.factory.reflection_method(state_method_name) else {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!(
                    "State method \"{state_method_name}\" does not exist on factory \"{}\".",
                    self.factory.factory_class()
                ),
                0,
            ));
        };

        if reflection_method.is_static() {
            return Err(Thrown::new(
                "InvalidArgumentException",
                format!(
                    "Method \"{}::{state_method_name}()\" is static and cannot be used as a state method.",
                    self.factory.factory_class()
                ),
                0,
            ));
        }

        let factories = self.all()?;

        let state_method_name = state_method_name.to_owned();
        Self::new(
            self.factory.clone(),
            Arc::new(move || {
                factories
                    .iter()
                    .zip(1_i64..)
                    .map(|(factory, index)| {
                        apply_state(
                            factory,
                            &reflection_method,
                            &state_method_name,
                            &attributes(index)?,
                        )
                        .map(|factory| Item::Factory(Box::new(factory)))
                    })
                    .collect()
            }),
        )
    }
}

/// The callback of `applyStateMethod()` for one factory.
fn apply_state(
    factory: &Factory,
    method: &ReflectedMethod,
    state_method_name: &str,
    parameters: &PhpArray,
) -> Result<Factory, Thrown> {
    let invalid = |message: String| Thrown::new("InvalidArgumentException", message, 0);

    let ReflectedMethod::Declared(method) = method else {
        return Err(not_ported(&format!(
            "Calling \"{}::{state_method_name}()\" as a state method",
            factory.factory_class()
        )));
    };

    if parameters.len() < method.number_of_required_parameters()
        || parameters.len() > method.parameters.len()
    {
        return Err(invalid(format!(
            "Invalid number of parameters for state method \"{}::{state_method_name}()\".",
            factory.factory_class()
        )));
    }

    if !parameters.is_list() {
        let extra_parameters: Vec<String> = parameters
            .keys()
            .map(|key| String::from_utf8_lossy(&key.bytes()).into_owned())
            .filter(|key| {
                !method
                    .parameters
                    .iter()
                    .any(|parameter| parameter.name == *key)
            })
            .collect();
        if !extra_parameters.is_empty() {
            return Err(invalid(format!(
                "Parameter(s) \"{}\" don't exist for state method \"{}::{state_method_name}()\".",
                extra_parameters.join(","),
                factory.factory_class()
            )));
        }
    }

    let arguments = bind_arguments(factory, &method.name, &method.parameters, parameters)?;
    let new_factory = (method.body)(factory, &arguments)?;

    match Factory::of(&new_factory) {
        Some(new_factory) if new_factory.factory_class() == factory.factory_class() => {
            Ok(new_factory.clone())
        }
        _ => Err(invalid(format!(
            "State method \"{}::{state_method_name}()\" does not return a \"{}\".",
            factory.factory_class(),
            factory.factory_class()
        ))),
    }
}

/// `$f->{$method}(...$parameters)`: the arguments of each parameter, from
/// the positional parameters (integer keys) then the named ones.
fn bind_arguments(
    factory: &Factory,
    method: &str,
    declared: &[Parameter],
    parameters: &PhpArray,
) -> Result<Vec<Value>, Thrown> {
    let positional: Vec<&Value> = parameters
        .iter()
        .filter(|(key, _)| matches!(key, Key::Int(_)))
        .map(|(_, value)| value)
        .collect();

    let mut arguments = Vec::with_capacity(declared.len());
    for (position, parameter) in declared.iter().enumerate() {
        if let Some(value) = positional.get(position) {
            arguments.push((*value).clone());
        } else if let Some(value) = parameters.get(&Key::from(parameter.name.as_str())) {
            arguments.push(value.clone());
        } else if let Some(default) = &parameter.default {
            arguments.push(default.clone());
        } else if !parameter.variadic {
            return Err(Thrown::new(
                "ArgumentCountError",
                format!(
                    "{}::{method}(): Argument #{} (${}) not passed",
                    factory.factory_class(),
                    position + 1,
                    parameter.name
                ),
                0,
            ));
        }
    }
    Ok(arguments)
}

/// A collection as a PHP object.
#[derive(Debug)]
struct FactoryCollectionObject(FactoryCollection);

impl PhpObject for FactoryCollectionObject {
    fn class(&self) -> &str {
        FACTORY_COLLECTION
    }

    fn properties(&self) -> PhpArray {
        let mut properties = PhpArray::new();
        properties.insert("factory", self.0.factory.value());
        properties
    }

    fn instance_of(&self, class: &str) -> bool {
        [FACTORY_COLLECTION, "IteratorAggregate", "Traversable"]
            .iter()
            .any(|known| known.eq_ignore_ascii_case(class.trim_start_matches('\\')))
    }
}
